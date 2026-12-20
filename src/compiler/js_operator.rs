// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-operator.cc, src/compiler/js-operator.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::algorithm;
use crate::lib::math::isnan;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::type_traits::{CallWithAlt, CallWithArgsAndArgs};
use crate::lib::variant::{
    VariantBinaryOperationHint, eq_variant, holds_alternative_2, monostate, visit_monostate,
    visit_monostate_print_embedded_hint_parameter_closure,
};
use crate::lib::vector::vector;
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_1, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_15, BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_28,
    BitField,
};
use crate::src::base::flags::{Eq, Flags};
use crate::src::base::hashing::{
    HashValueWithCreateArrayParameters, HashValueWithId, hash_combine, hash_combine_usize, hash_combine_usize_2,
    hash_combine_with_2_args, hash_combine_with_2_args_3, hash_combine_with_2_args_4, hash_combine_with_2_args_5,
    hash_combine_with_3_args, hash_combine_with_5_args,
};
use crate::src::base::lazy_instance::{Construct_2, LeakyObject};
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::tnode::TNode;
use crate::src::common::globals::{
    CollectionKind, ConvertReceiverMode, CreateArgumentsType, IterationKind, LanguageMode, ScopeType, SpeculationMode,
    TypeofMode, print_collection_kind, print_convert_receiver_mode, print_iteration_kind, print_language_mode,
    print_speculation_mode,
};
use crate::src::compiler::{feedback_source, operator};
use crate::src::compiler::common_operator::FrameState;
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSourceHash, print_feedback_source};
use crate::src::compiler::globals::{CallFeedbackRelation, StackCheckKind, print_call_feedback_relation};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, ArrayBoilerplateDescriptionRef, ArrowOperatorHelper, FeedbackCellRef, HeapObjectRef, MapRef,
    NameRef, ObjectBoilerplateDescriptionRef, OptionalAllocationSiteRef, ScopeInfoRef, SharedFunctionInfoRef,
    StringRef, TemplateObjectDescriptionRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::node::{Control, Effect, Node, NodeWrapper};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{
    OpEqualTo, OpHash, Operator, Operator1, OperatorProperty, PrintVerbosity, bitor, op_parameter,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::hashing;
use crate::src::copies::base::hashing::{
    hash_combine_i32_i32_usize, hash_combine_i32_usize, hash_combine_u32, hash_combine_usize_ptr,
};
use crate::src::copies::base::logging::cmp_eq_impl_usize;
use crate::src::handles::handles::Handle;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_cell::FeedbackCell;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::oddball::Oddball;
use crate::src::objects::scope_info::print_scope_type;
use crate::src::objects::smi::Smi;
use crate::src::objects::type_hints::{BinaryOperationHint, CompareOperationHint};
use crate::src::runtime::runtime::{FunctionId, Runtime, RuntimeFunction, print_function_id};
use crate::src::wasm::value_type::ValueKind;
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_objects::WasmInternalFunction;
use crate::src::zone::zone::{ConstructWithZone, Zone, ZoneObject};
#[cfg(feature = "dchecks")]
use crate::{src::utils::utils::is_int32};

/// Predicates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperator {
    pub _empty: u8,
}

impl JSOperator {
    #[inline]
    pub unsafe fn is_binary_with_feedback(opcode: u16) -> bool {
        match IrOpcodeValue::try_from_raw(opcode as u32) {
            Some(IrOpcodeValue::JSAdd) => true,
            Some(IrOpcodeValue::JSSubtract) => true,
            Some(IrOpcodeValue::JSMultiply) => true,
            Some(IrOpcodeValue::JSDivide) => true,
            Some(IrOpcodeValue::JSModulus) => true,
            Some(IrOpcodeValue::JSExponentiate) => true,
            Some(IrOpcodeValue::JSBitwiseOr) => true,
            Some(IrOpcodeValue::JSBitwiseXor) => true,
            Some(IrOpcodeValue::JSBitwiseAnd) => true,
            Some(IrOpcodeValue::JSShiftLeft) => true,
            Some(IrOpcodeValue::JSShiftRight) => true,
            Some(IrOpcodeValue::JSShiftRightLogical) => true,
            Some(IrOpcodeValue::JSInstanceOf) => true,
            _ => false,
        }
    }
}

/// Defines the frequency a given Call/Construct site was executed. For some
/// call sites the frequency is not known.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrequency {
    pub value: f32,
}

impl CallFrequency {
    #[inline]
    pub unsafe fn new() -> Self { Self { value: f32::NAN } }

    #[inline]
    // DCHECK(!std::isnan(value));
    pub unsafe fn with_value(value: f32) -> Self { Self { value } }

    #[inline]
    pub unsafe fn is_known(self) -> bool { !self.is_unknown() }

    #[inline]
    pub unsafe fn is_unknown(self) -> bool { isnan(self.value) }

    #[inline]
    // DCHECK(is_known());
    pub unsafe fn value(self) -> f32 { self.value }

    #[inline]
    pub unsafe fn eq(this: *const Self, that: *const Self) -> bool {
        bit_cast::<u32, _>(&raw const (*this).value) == bit_cast::<u32, _>(&raw const (*that).value)
    }
}

#[inline]
pub unsafe fn hash_value(f: *const CallFrequency) -> usize { bit_cast::<u32, _>(&raw const (*f).value) as usize }

rt::forward!(*const CallFrequency as HashValueWithCreateArrayParameters: hash_value(f: Self) -> usize = hash_value);

/// Defines the flags for a JavaScript call forwarding parameters. This
/// is used as parameter by JSConstructForwardVarargs operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardVarargsParameters {
    pub bit_field: u32,
}

impl ConstructForwardVarargsParameters {
    #[inline]
    pub unsafe fn new(arity: usize, start_index: u32) -> Self {
        Self {
            bit_field: <BitField<usize, 0, 16>>::encode::<{ <BitField<usize, 0, 16>>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                arity,
            ) | BitField::<u32, 16, 16, u32>::encode::<
                { BitField::<u32, 16, 16, u32>::MAX },
                { BIT_FIELD_SHIFT_16 },
            >(start_index),
        }
    }

    #[inline]
    pub unsafe fn arity(self) -> usize {
        <BitField<usize, 0, 16>>::decode::<{ <BitField<usize, 0, 16>>::MASK_USIZE }, { BIT_FIELD_SHIFT_0 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn start_index(self) -> u32 {
        BitField::<u32, 16, 16, u32>::decode::<{ BitField::<u32, 16, 16, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_16 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn eq(self, that: Self) -> bool { self.bit_field == that.bit_field }
}

#[inline]
pub unsafe fn hash_value_construct_forward_varargs_parameters(p: ConstructForwardVarargsParameters) -> usize {
    p.bit_field as usize
}

rt::forward!(ConstructForwardVarargsParameters as Eq<ConstructForwardVarargsParameters>: eq(this: Self, that: Self) -> bool = Self::eq);
rt::forward!(ConstructForwardVarargsParameters as HashValueWithId: hash_value(p: Self) -> usize = hash_value_construct_forward_varargs_parameters);

/// Defines the arity (parameters plus the target and new target) and the
/// feedback for a JavaScript constructor call. This is used as a parameter by
/// JSConstruct, JSConstructWithArrayLike, and JSConstructWithSpread operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructParameters {
    pub arity: u32,
    pub frequency: CallFrequency,
    pub feedback: FeedbackSource,
}

impl ConstructParameters {
    /// A separate declaration to get around circular declaration dependencies.
    /// Checked to equal JSConstructNode::EXTRA_INPUT_COUNT below.
    pub const EXTRA_CONSTRUCT_INPUT_COUNT: i32 = 3;

    #[inline]
    // DCHECK_GE(arity, EXTRA_CONSTRUCT_INPUT_COUNT);
    // DCHECK(is_int32(arity));
    pub unsafe fn new(arity: u32, frequency: CallFrequency, feedback: FeedbackSource) -> Self {
        Self { arity, frequency, feedback }
    }

    /// TODO(jgruber): Consider removing `arity()` and just storing the arity
    /// without extra args in ConstructParameters. Every spot that creates
    /// ConstructParameters artifically adds the extra args. Every spot that uses
    /// ConstructParameters artificially subtracts the extra args.
    /// We keep them for now for consistency with other spots
    /// that expect `arity()` to include extra args.
    #[inline]
    pub unsafe fn arity(this: *const Self) -> u32 { (*this).arity }

    #[inline]
    pub unsafe fn arity_without_implicit_args(this: *const Self) -> i32 {
        ((*this).arity as i32).wrapping_sub(Self::EXTRA_CONSTRUCT_INPUT_COUNT)
    }

    #[inline]
    pub unsafe fn frequency(this: *const Self) -> *const CallFrequency { &raw const (*this).frequency }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
}

/// Defines the flags for a JavaScript call forwarding parameters. This
/// is used as parameter by JSCallForwardVarargs operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallForwardVarargsParameters {
    pub bit_field: u32,
}

impl CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn new(arity: usize, start_index: u32) -> Self {
        Self {
            bit_field: <BitField<usize, 0, 15>>::encode::<{ <BitField<usize, 0, 15>>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                arity,
            ) | BitField::<u32, 15, 15, u32>::encode::<
                { BitField::<u32, 15, 15, u32>::MAX },
                { BIT_FIELD_SHIFT_15 },
            >(start_index),
        }
    }

    #[inline]
    pub unsafe fn arity(self) -> usize {
        <BitField<usize, 0, 15>>::decode::<{ <BitField<usize, 0, 15>>::MASK_USIZE }, { BIT_FIELD_SHIFT_0 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn start_index(self) -> u32 {
        BitField::<u32, 15, 15, u32>::decode::<{ BitField::<u32, 15, 15, u32>::MASK_U32 }, { BIT_FIELD_SHIFT_15 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn eq(self, that: Self) -> bool { self.bit_field == that.bit_field }
}

#[inline]
pub unsafe fn hash_value_call_forward_varargs_parameters(p: CallForwardVarargsParameters) -> usize {
    p.bit_field as usize
}

rt::forward!(CallForwardVarargsParameters as Eq<CallForwardVarargsParameters>: eq(this: Self, that: Self) -> bool = Self::eq);
rt::forward!(CallForwardVarargsParameters as HashValueWithId: hash_value(p: Self) -> usize = hash_value_call_forward_varargs_parameters);

/// Defines the arity (parameters plus the target and receiver) and the call
/// flags for a JavaScript function call. This is used as a parameter by js_call,
/// JSCallWithArrayLike and JSCallWithSpread operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallParameters {
    pub bit_field: u32,
    pub frequency: CallFrequency,
    pub feedback: FeedbackSource,
}

impl CallParameters {
    /// A separate declaration to get around circular declaration dependencies.
    /// Checked to equal JSCallNode::EXTRA_INPUT_COUNT below.
    pub const EXTRA_CALL_INPUT_COUNT: i32 = 3;

    #[inline]
    pub unsafe fn new(
        arity: usize,
        frequency: CallFrequency,
        feedback: FeedbackSource,
        convert_mode: ConvertReceiverMode,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> Self {
        // CallFeedbackRelation is ignored if the feedback slot is invalid.
        rt::dcheck!(!matches!(speculation_mode, SpeculationMode::AllowSpeculation) || feedback.is_valid());
        rt::dcheck!(!!feedback.is_valid() || matches!(feedback_relation, CallFeedbackRelation::Unrelated));
        rt::dcheck!(arity >= Self::EXTRA_CALL_INPUT_COUNT as usize);
        rt::dcheck!(is_int32(arity as isize));
        Self {
            bit_field: <BitField<usize, 0, 26>>::encode::<{ <BitField<usize, 0, 26>>::MAX }, { BIT_FIELD_SHIFT_0 }>(
                arity,
            ) | <BitField<CallFeedbackRelation, 26, 2>>::encode(feedback_relation)
                | <BitField<SpeculationMode, 28, 2>>::encode::<{ BIT_FIELD_SHIFT_28 }>(speculation_mode)
                | <BitField<ConvertReceiverMode, 30, 2>>::encode(convert_mode),
            frequency,
            feedback,
        }
    }

    /// TODO(jgruber): Consider removing `arity()` and just storing the arity
    /// without extra args in CallParameters.
    #[inline]
    pub unsafe fn arity(this: *const Self) -> usize {
        <BitField<usize, 0, 26>>::decode::<{ <BitField<usize, 0, 26>>::MASK_USIZE }, { BIT_FIELD_SHIFT_0 }>(
            (*this).bit_field,
        )
    }

    #[inline]
    pub unsafe fn arity_without_implicit_args(this: *const Self) -> i32 {
        (Self::arity(this) as i32).wrapping_sub(Self::EXTRA_CALL_INPUT_COUNT)
    }

    #[inline]
    pub unsafe fn frequency(this: *const Self) -> *const CallFrequency { &raw const (*this).frequency }

    #[inline]
    pub unsafe fn convert_mode(this: *const Self) -> ConvertReceiverMode {
        <BitField<ConvertReceiverMode, 30, 2>>::decode((*this).bit_field)
    }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }

    #[inline]
    pub unsafe fn speculation_mode(this: *const Self) -> SpeculationMode {
        <BitField<SpeculationMode, 28, 2>>::decode::<
            { <BitField<SpeculationMode, 28, 2>>::MASK_SPECULATION_MODE },
            { BIT_FIELD_SHIFT_28 },
        >((*this).bit_field)
    }

    #[inline]
    pub unsafe fn feedback_relation(this: *const Self) -> CallFeedbackRelation {
        <BitField<CallFeedbackRelation, 26, 2>>::decode((*this).bit_field)
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, that: *const Self) -> bool {
        (*this).bit_field == (*that).bit_field
            && CallFrequency::eq(&raw const (*this).frequency, &raw const (*that).frequency)
            && feedback_source::eq((*this).feedback, (*that).feedback)
    }
}

#[inline]
pub unsafe fn hash_value_call_parameters(p: *const CallParameters) -> usize {
    let feedback_hash = rt::room!(FeedbackSourceHash);
    hash_combine_u32((*p).bit_field, &raw const (*p).frequency, &feedback_hash.call(&raw const (*p).feedback))
}

rt::forward!(CallParameters as algorithm::Eq: eq(this: *const Self, that: *const Self) -> bool = Self::eq);
rt::forward!(*const CallParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_call_parameters);

/// Defines the arity and the ID for a runtime function call. This is used as a
/// parameter by JSCallRuntime operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeParameters {
    pub id: FunctionId,
    pub arity: usize,
}

impl CallRuntimeParameters {
    #[inline]
    pub unsafe fn new(id: FunctionId, arity: usize) -> Self { Self { id, arity } }

    #[inline]
    pub unsafe fn id(self) -> FunctionId { self.id }

    #[inline]
    pub unsafe fn arity(self) -> usize { self.arity }
}

/// Defines the location of a context slot relative to a specific scope. This is
/// used as a parameter by JSLoadContextNoCell and JSStoreContextNoCell operators
/// and allows accessing a context-allocated variable without keeping track of
/// the scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextAccess {
    /// For space reasons, we keep this tightly packed, otherwise we could just use
    /// a simple int/int/bool POD.
    pub immutable_and_depth: u32,
    pub index: u32,
}

impl ContextAccess {
    #[inline]
    pub unsafe fn depth(self) -> usize {
        BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(self.immutable_and_depth)
            as usize
    }

    #[inline]
    pub unsafe fn index(self) -> usize { self.index as usize }

    #[inline]
    pub unsafe fn immutable(self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(self.immutable_and_depth)
    }
}

/// Defines the slot count and ScopeType for a new function or eval context. This
/// is used as a parameter by the JSCreateFunctionContext operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextParameters {
    pub scope_info: ScopeInfoRef,
    pub slot_count: i32,
    pub scope_type: ScopeType,
}

impl CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn new(scope_info: ScopeInfoRef, slot_count: i32, scope_type: ScopeType) -> Self {
        Self { scope_info, slot_count, scope_type }
    }

    #[inline]
    pub unsafe fn scope_info(self) -> ScopeInfoRef { self.scope_info }

    #[inline]
    pub unsafe fn slot_count(self) -> i32 { self.slot_count }

    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType { self.scope_type }
}

/// Defines parameters for JSDefineNamedOwnProperty operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnPropertyParameters {
    pub in_literal: bool,
    pub name: NameRef,
    pub feedback: FeedbackSource,
}

impl DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn new(in_literal: bool, name: NameRef, feedback: FeedbackSource) -> Self {
        Self { in_literal, name, feedback }
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }

    #[inline]
    pub unsafe fn in_literal(this: *const Self) -> bool { (*this).in_literal }
}

/// Defines the feedback, i.e., vector and index, for storing a data property in
/// an object literal. This is used as a parameter by JSCreateEmptyLiteralArray
/// and JSDefineKeyedOwnPropertyInLiteral operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackParameter {
    pub feedback: FeedbackSource,
}

impl FeedbackParameter {
    #[inline]
    pub unsafe fn new(feedback: FeedbackSource) -> Self { Self { feedback } }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedHintParameter {
    pub hint: VariantBinaryOperationHint,
}

impl EmbeddedHintParameter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { hint: VariantBinaryOperationHint::from_0::<monostate, monostate>(rt::zeroed!(monostate)) }
    }

    #[inline]
    pub unsafe fn with_hint(hint: CompareOperationHint) -> Self {
        Self { hint: VariantBinaryOperationHint::new::<_, *const CompareOperationHint>(hint) }
    }

    #[inline]
    pub unsafe fn with_hint_binary_operation_hint(hint: BinaryOperationHint) -> Self {
        Self { hint: VariantBinaryOperationHint::from_2::<_, *const BinaryOperationHint>(hint) }
    }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn is_invalid(this: *const Self) -> bool { holds_alternative_2::<_, _, 0>((*this).hint) }

    #[inline]
    pub unsafe fn hint(this: *const Self) -> *const VariantBinaryOperationHint { &raw const (*this).hint }
}

/// Defines the property of an object for a named access. This is
/// used as a parameter by the JSLoadNamed and JSSetNamedProperty operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedAccess {
    pub name: NameRef,
    pub feedback: FeedbackSource,
    pub language_mode: LanguageMode,
}

impl NamedAccess {
    #[inline]
    pub unsafe fn new(language_mode: LanguageMode, name: NameRef, feedback: FeedbackSource) -> Self {
        Self { name, feedback, language_mode }
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { (*this).language_mode }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateGeneratorObjectParameters {
    pub bytecode_array: Handle<BytecodeArray>,
}

impl CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn new(bytecode_array: Handle<BytecodeArray>) -> Self { Self { bytecode_array } }
}

/// Defines the property being loaded from an object by a named load. This is
/// used as a parameter by JSLoadGlobal operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadGlobalParameters {
    pub name: NameRef,
    pub feedback: FeedbackSource,
    pub typeof_mode: TypeofMode,
}

impl LoadGlobalParameters {
    #[inline]
    pub unsafe fn new(name: NameRef, feedback: FeedbackSource, typeof_mode: TypeofMode) -> Self {
        Self { name, feedback, typeof_mode }
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name }

    #[inline]
    pub unsafe fn typeof_mode(this: *const Self) -> TypeofMode { (*this).typeof_mode }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
}

/// Defines the property being stored to an object by a named store. This is
/// used as a parameter by JSStoreGlobal operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalParameters {
    pub language_mode: LanguageMode,
    pub name: NameRef,
    pub feedback: FeedbackSource,
}

impl StoreGlobalParameters {
    #[inline]
    pub unsafe fn new(language_mode: LanguageMode, feedback: FeedbackSource, name: NameRef) -> Self {
        Self { language_mode, name, feedback }
    }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { (*this).language_mode }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name }
}

/// Defines the property of an object for a keyed access. This is used
/// as a parameter by the JSLoadProperty and JSSetKeyedProperty
/// operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccess {
    pub feedback: FeedbackSource,
    pub language_mode: LanguageMode,
}

impl PropertyAccess {
    #[inline]
    pub unsafe fn new(language_mode: LanguageMode, feedback: FeedbackSource) -> Self {
        Self { feedback, language_mode }
    }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { (*this).language_mode }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
}

/// Defines shared information for the array that should be created. This is
/// used as parameter by JSCreateArray operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayParameters {
    pub arity: usize,
    pub site: OptionalAllocationSiteRef,
    pub feedback: FeedbackSource,
}

impl CreateArrayParameters {
    #[inline]
    pub unsafe fn new(arity: usize, site: OptionalAllocationSiteRef, feedback: FeedbackSource) -> Self {
        Self { arity, site, feedback }
    }

    #[inline]
    pub unsafe fn arity(this: *const Self) -> usize { (*this).arity }

    #[inline]
    pub unsafe fn site(this: *const Self) -> OptionalAllocationSiteRef { (*this).site }

    #[inline]
    pub unsafe fn call_feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
}

/// Defines shared information for the array iterator that should be created.
/// This is used as parameter by JSCreateArrayIterator operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayIteratorParameters {
    pub kind: IterationKind,
}

impl CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn new(kind: IterationKind) -> Self { Self { kind } }

    #[inline]
    pub unsafe fn kind(self) -> IterationKind { self.kind }
}

/// Defines shared information for the array iterator that should be created.
/// This is used as parameter by JSCreateCollectionIterator operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateCollectionIteratorParameters {
    pub collection_kind: CollectionKind,
    pub iteration_kind: IterationKind,
}

impl CreateCollectionIteratorParameters {
    #[inline]
    pub unsafe fn new(collection_kind: CollectionKind, iteration_kind: IterationKind) -> Self {
        let this = Self { collection_kind, iteration_kind };
        check!(
            !(matches!(collection_kind, CollectionKind::Set) && matches!(iteration_kind, IterationKind::Keys)),
            c"!(collection_kind == CollectionKind::kSet && iteration_kind == IterationKind::kKeys)"
        );
        this
    }

    #[inline]
    pub unsafe fn collection_kind(self) -> CollectionKind { self.collection_kind }

    #[inline]
    pub unsafe fn iteration_kind(self) -> IterationKind { self.iteration_kind }
}

/// Defines shared information for the bound function that should be created.
/// This is used as parameter by JSCreateBoundFunction operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateBoundFunctionParameters {
    pub arity: usize,
    pub map: MapRef,
}

impl CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn new(arity: usize, map: MapRef) -> Self { Self { arity, map } }

    #[inline]
    pub unsafe fn arity(self) -> usize { self.arity }

    #[inline]
    pub unsafe fn map(self) -> MapRef { self.map }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObjectParameters {
    pub description: TemplateObjectDescriptionRef,
    pub shared: SharedFunctionInfoRef,
    pub feedback: FeedbackSource,
}

impl GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn new(
        description: TemplateObjectDescriptionRef,
        shared: SharedFunctionInfoRef,
        feedback: FeedbackSource,
    ) -> Self {
        Self { description, shared, feedback }
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> TemplateObjectDescriptionRef { (*this).description }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> SharedFunctionInfoRef { (*this).shared }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }
}

/// Defines shared information for the literal that should be created. This is
/// used as parameter by JSCreateLiteralArray, JSCreateLiteralObject and
/// JSCreateLiteralRegExp operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateLiteralParameters {
    pub constant: HeapObjectRef,
    pub feedback: FeedbackSource,
    pub length: i32,
    pub flags: i32,
}

impl CreateLiteralParameters {
    #[inline]
    pub unsafe fn new(constant: HeapObjectRef, feedback: FeedbackSource, length: i32, flags: i32) -> Self {
        Self { constant, feedback, length, flags }
    }

    #[inline]
    pub unsafe fn constant(this: *const Self) -> HeapObjectRef { (*this).constant }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SetPrototypePropertiesParameters {
    pub constant: ObjectBoilerplateDescriptionRef,
    pub source: FeedbackSource,
}

impl SetPrototypePropertiesParameters {
    #[inline]
    pub unsafe fn new(constant: ObjectBoilerplateDescriptionRef, source: FeedbackSource) -> Self {
        Self { constant, source }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneObjectParameters {
    pub feedback: FeedbackSource,
    pub flags: i32,
}

impl CloneObjectParameters {
    #[inline]
    pub unsafe fn new(feedback: FeedbackSource, flags: i32) -> Self { Self { feedback, flags } }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags }
}

/// Defines the shared information for the iterator symbol thats loaded and
/// called. This is used as a parameter by JSGetIterator operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorParameters {
    pub load_feedback: FeedbackSource,
    pub call_feedback: FeedbackSource,
}

impl GetIteratorParameters {
    #[inline]
    pub unsafe fn new(load_feedback: FeedbackSource, call_feedback: FeedbackSource) -> Self {
        Self { load_feedback, call_feedback }
    }

    #[inline]
    pub unsafe fn load_feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).load_feedback }

    #[inline]
    pub unsafe fn call_feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).call_feedback }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextParameters {
    pub call_feedback: FeedbackSource,
}

impl ForOfNextParameters {
    #[inline]
    pub unsafe fn new(call_feedback: FeedbackSource) -> Self { Self { call_feedback } }

    #[inline]
    pub unsafe fn call_feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).call_feedback }
}

/// Distinguishes explicit ToObject conversions (e.g. Object(x), where a boxed
/// primitive wrapper can escape and acquire own properties) from implicit
/// Bytecode::ToObject conversions emitted for for..in / with statements.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToObjectMode {
    Explicit,
    ForInOrWith,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForInMode {
    UseEnumCacheKeysAndIndices,
    UseEnumCacheKeys,
    Generic,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInParameters {
    pub feedback: FeedbackSource,
    pub mode: ForInMode,
}

impl ForInParameters {
    #[inline]
    pub unsafe fn new(feedback: FeedbackSource, mode: ForInMode) -> Self { Self { feedback, mode } }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> ForInMode { (*this).mode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmCallParameters {
    pub native_module: *mut NativeModule,
    pub function_index: i32,
    pub shared_fct_info: SharedFunctionInfoRef,
    pub feedback: FeedbackSource,
    pub internal_function: Handle<WasmInternalFunction>,
}

impl JSWasmCallParameters {
    #[inline]
    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule { (*this).native_module }

    #[inline]
    pub unsafe fn function_index(this: *const Self) -> i32 { (*this).function_index }

    #[inline]
    pub unsafe fn shared_fct_info(this: *const Self) -> SharedFunctionInfoRef { (*this).shared_fct_info }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback }

    #[inline]
    pub unsafe fn internal_function(this: *const Self) -> Handle<WasmInternalFunction> { (*this).internal_function }
}

/// Interface for building JavaScript-level operators, e.g. directly from the
/// AST. Most operators have no parameters, thus can be globally shared for all
/// graphs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorBuilder {
    pub cache: *const JSOperatorGlobalCache,
    pub zone: *mut Zone,
}

impl JSOperatorBuilder {
    #[inline]
    pub unsafe fn to_object(this: *mut Self) -> *const Operator {
        Self::to_object_with_mode(this, ToObjectMode::Explicit)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }
}

// Node wrappers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNodeWrapperBase {
    pub base: NodeWrapper,
}

impl JSNodeWrapperBase {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: NodeWrapper::new(node) } }

    /// Valid iff this node has a context input.
    #[inline]
    pub unsafe fn context(self) -> TNode<Object> {
        // Could be a Context or NoContextConstant.
        TNode::unchecked_cast(NodeProperties::get_context_input(self.base.node()))
    }

    /// Valid iff this node has exactly one effect input.
    #[inline]
    // DCHECK_EQ(node()->op()->effect_input_count(), 1);
    pub unsafe fn effect(self) -> Effect { Effect::new(NodeProperties::get_effect_input(self.base.node(), 0)) }

    /// Valid iff this node has exactly one control input.
    #[inline]
    // DCHECK_EQ(node()->op()->control_input_count(), 1);
    pub unsafe fn control(self) -> Control { Control::new(NodeProperties::get_control_input(self.base.node(), 0)) }

    /// Valid iff this node has a frame state input.
    #[inline]
    pub unsafe fn frame_state(self) -> FrameState {
        FrameState::new(NodeProperties::get_frame_state_input(self.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBinaryOpNode {
    pub base: JSNodeWrapperBase,
}

impl JSBinaryOpNode {
    #[inline]
    // DCHECK(JSOperator::is_binary_with_feedback(node->opcode()));
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const FeedbackParameter {
        feedback_parameter_of(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn left_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn right_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn left(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 0))
    }

    #[inline]
    pub unsafe fn right(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGetIteratorNode {
    pub base: JSNodeWrapperBase,
}

impl JSGetIteratorNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSGetIterator, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const GetIteratorParameters {
        get_iterator_parameters_of(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn feedback_vector(self) -> TNode<HeapObject> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn receiver(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForOfNextNode {
    pub base: JSNodeWrapperBase,
}

impl JSForOfNextNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSForOfNext, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const ForOfNextParameters {
        for_of_next_parameters_of(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCloneObjectNode {
    pub base: JSNodeWrapperBase,
}

impl JSCloneObjectNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSCloneObject, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const CloneObjectParameters {
        clone_object_parameters_of(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGetTemplateObjectNode {
    pub base: JSNodeWrapperBase,
}

impl JSGetTemplateObjectNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSGetTemplateObject, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const GetTemplateObjectParameters {
        get_template_object_parameters_of(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLiteralOpNode {
    pub base: JSNodeWrapperBase,
}

impl JSCreateLiteralOpNode {
    #[inline]
    // DCHECK(node->opcode() == IrOpcode::JSCreateLiteralArray || node->opcode() ==
    //     IrOpcode::JSCreateLiteralObject || node->opcode() == IrOpcode::JSCreateLiteralRegExp);
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const CreateLiteralParameters {
        create_literal_parameters_of(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHasPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSHasPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSHasProperty, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const PropertyAccess { property_access_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn key(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSLoadPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSLoadProperty, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const PropertyAccess { property_access_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn key(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetKeyedPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSSetKeyedPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSSetKeyedProperty, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const PropertyAccess { property_access_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 3 }

    #[inline]
    pub unsafe fn key(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineKeyedOwnPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSDefineKeyedOwnPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSDefineKeyedOwnProperty, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const PropertyAccess { property_access_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 4 }

    #[inline]
    pub unsafe fn key(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallOrConstructNode {
    pub vptr: *const rt::Table,
    pub base: JSNodeWrapperBase,
}
const _: () = assert!(JSCallOrConstructNode::EXTRA_INPUT_COUNT == CallParameters::EXTRA_CALL_INPUT_COUNT);
const _: () = assert!(JSCallOrConstructNode::EXTRA_INPUT_COUNT == ConstructParameters::EXTRA_CONSTRUCT_INPUT_COUNT);

impl JSCallOrConstructNode {
    #[inline]
    // DCHECK(IsValidNode(node));
    pub unsafe fn new(node: *mut Node) -> Self {
        Self { vptr: rt::table!(JS_CALL_OR_CONSTRUCT_NODE_VTABLE), base: JSNodeWrapperBase::new(node) }
    }

    #[inline]
    pub unsafe fn receiver_or_new_target_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn target_index() -> i32 { 0 }

    /// Besides actual arguments, js_call nodes (and variants) also take the
    /// following. Note that we rely on the fact that all variants (js_call,
    /// JSCallWithArrayLike, JSCallWithSpread, JSConstruct,
    /// JSConstructWithArrayLike, JSConstructWithSpread, JSWasmCall) have the same
    /// underlying node layout.
    pub const TARGET_INPUT_COUNT: i32 = 1;

    pub const RECEIVER_OR_NEW_TARGET_INPUT_COUNT: i32 = 1;

    pub const FEEDBACK_VECTOR_INPUT_COUNT: i32 = 1;

    pub const EXTRA_INPUT_COUNT: i32 =
        Self::TARGET_INPUT_COUNT + Self::RECEIVER_OR_NEW_TARGET_INPUT_COUNT + Self::FEEDBACK_VECTOR_INPUT_COUNT;

    /// This is the arity fed into Call/ConstructArguments.
    #[inline]
    pub unsafe fn arity_for_argc(parameters: i32) -> i32 { parameters.wrapping_add(Self::EXTRA_INPUT_COUNT) }

    #[inline]
    pub unsafe fn first_argument_index() -> i32 { Self::receiver_or_new_target_index().wrapping_add(1) }

    #[inline]
    pub unsafe fn argument_index(i: i32) -> i32 { Self::first_argument_index().wrapping_add(i) }

    #[inline]
    // DCHECK_LT(i, argument_count());
    pub unsafe fn argument(this: *const Self, i: i32) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input((*this).base.base.node(), Self::argument_index(i)))
    }

    #[inline]
    // DCHECK_GT(argument_count(), 0);
    pub unsafe fn last_argument_index(this: *const Self) -> i32 {
        Self::argument_index(Self::argument_count(this).wrapping_sub(1))
    }

    #[inline]
    // DCHECK_GT(argument_count(), 0);
    pub unsafe fn last_argument(this: *const Self) -> TNode<Object> {
        Self::argument(this, Self::argument_count(this).wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn argument_or(this: *const Self, i: i32, default_value: TNode<Object>) -> TNode<Object> {
        if i < Self::argument_count(this) { Self::argument(this, i) } else { default_value }
    }

    #[inline]
    pub unsafe fn argument_or_undefined(this: *const Self, i: i32, jsgraph: *mut JSGraph) -> TNode<Object> {
        Self::argument_or(this, i, TNode::<Object>::from_t_node_oddball(undefined_constant(jsgraph)))
    }

    #[inline(always)]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        ((**(this as *const *const JSCallOrConstructNodeVtable)).argument_count)(this)
    }

    #[inline]
    pub unsafe fn feedback_vector_index_for_argc(argc: i32) -> i32 {
        Self::argument_index(argc.wrapping_sub(1)).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn feedback_vector_index(this: *const Self) -> i32 {
        Self::feedback_vector_index_for_argc(Self::argument_count(this))
    }

    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> TNode<HeapObject> {
        TNode::unchecked_cast(NodeProperties::get_value_input(
            (*this).base.base.node(),
            Self::feedback_vector_index(this),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallOrConstructNodeVtable {
    pub argument_count: unsafe fn(*const JSCallOrConstructNode) -> i32,
}

pub static JS_CALL_OR_CONSTRUCT_NODE_VTABLE: rt::Const<(rt::VTable<JSCallOrConstructNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSCallOrConstructNodeVtable { argument_count: |p0| rt::pure_virtual() },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallNodeBase<const OPCODES0: i32> {
    pub base: JSCallOrConstructNode,
}

pub type JSCallWithSpreadNode = JSCallNodeBase<1000>;

pub type JSCallNode = JSCallNodeBase<997>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithArrayLikeOrSpreadNode {
    pub base: JSCallOrConstructNode,
}

pub type JSCallWithArrayLikeNode = JSCallNodeBase<999>;

impl JSCallWithSpreadNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_CALL_NODE_BASE_1000_VTABLE);
        // DCHECK(IsExpectedOpcode<kOpcodes...>(node->opcode()));
        this
    }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        CallParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

impl JSCallNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_CALL_NODE_BASE_997_VTABLE);
        // DCHECK(IsExpectedOpcode<kOpcodes...>(node->opcode()));
        this
    }

    #[inline]
    pub unsafe fn receiver_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        CallParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

impl JSCallWithArrayLikeOrSpreadNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_CALL_WITH_ARRAY_LIKE_OR_SPREAD_NODE_VTABLE);
        // DCHECK(IsExpectedOpcode<kOpcodes...>(node->opcode()));
        this
    }

    #[inline]
    pub unsafe fn parameters(this: *const Self) -> *const CallParameters {
        call_parameters_of(Node::op((*this).base.base.base.node()))
    }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        CallParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

impl JSCallWithArrayLikeNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_CALL_NODE_BASE_999_VTABLE);
        // DCHECK(IsExpectedOpcode<kOpcodes...>(node->opcode()));
        this
    }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        CallParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

impl<const OPCODES0: i32> JSCallNodeBase<OPCODES0> {
    #[inline]
    pub unsafe fn parameters(this: *const Self) -> *const CallParameters {
        call_parameters_of(Node::op((*this).base.base.base.node()))
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input((*this).base.base.base.node(), 0))
    }

    #[inline]
    pub unsafe fn target_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input((*this).base.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallNodeBaseVtable<const OPCODES0: i32> {
    pub argument_count: unsafe fn(*const JSCallNodeBase<OPCODES0>) -> i32,
}

pub type JSCallWithSpreadNodeVtable = JSCallNodeBaseVtable<1000>;

pub static JS_CALL_NODE_BASE_1000_VTABLE: rt::Const<(rt::VTable<JSCallWithSpreadNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSCallWithSpreadNodeVtable { argument_count: JSCallWithSpreadNode::argument_count },
    },));

pub type JSCallNodeVtable = JSCallNodeBaseVtable<997>;

pub static JS_CALL_NODE_BASE_997_VTABLE: rt::Const<(rt::VTable<JSCallNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCallNodeVtable { argument_count: JSCallNode::argument_count },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithArrayLikeOrSpreadNodeVtable {
    pub argument_count: unsafe fn(*const JSCallWithArrayLikeOrSpreadNode) -> i32,
}

pub static JS_CALL_WITH_ARRAY_LIKE_OR_SPREAD_NODE_VTABLE: rt::Const<(
    rt::VTable<JSCallWithArrayLikeOrSpreadNodeVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCallWithArrayLikeOrSpreadNodeVtable { argument_count: JSCallWithArrayLikeOrSpreadNode::argument_count },
},));

pub type JSCallWithArrayLikeNodeVtable = JSCallNodeBaseVtable<999>;

pub static JS_CALL_NODE_BASE_999_VTABLE: rt::Const<(rt::VTable<JSCallWithArrayLikeNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSCallWithArrayLikeNodeVtable { argument_count: JSCallWithArrayLikeNode::argument_count },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmCallNode {
    pub base: JSCallOrConstructNode,
}

impl JSWasmCallNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_WASM_CALL_NODE_VTABLE);
        rt::dcheck!(matches!(Node::opcode(node), IrOpcodeValue::JSWasmCall));
        this
    }

    #[inline]
    pub unsafe fn parameters(this: *const Self) -> *const JSWasmCallParameters {
        op_parameter::<JSWasmCallParameters, OpEqualTo<JSWasmCallParameters>, OpHash<JSWasmCallParameters>>(Node::op(
            (*this).base.base.base.node(),
        ))
    }

    #[inline]
    pub unsafe fn receiver_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn target_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter
        // count, thus adding/removing inputs will not affect it.
        JSWasmCallParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmCallNodeVtable {
    pub argument_count: unsafe fn(*const JSWasmCallNode) -> i32,
}

pub static JS_WASM_CALL_NODE_VTABLE: rt::Const<(rt::VTable<JSWasmCallNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSWasmCallNodeVtable { argument_count: JSWasmCallNode::argument_count },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructNodeBase<const OPCODE: i32> {
    pub base: JSCallOrConstructNode,
}

pub type JSConstructForwardAllArgsNode = JSConstructNodeBase<1003>;

pub type JSConstructNode = JSConstructNodeBase<1004>;

pub type JSConstructWithArrayLikeNode = JSConstructNodeBase<1005>;

pub type JSConstructWithSpreadNode = JSConstructNodeBase<1006>;

impl JSConstructForwardAllArgsNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_CONSTRUCT_NODE_BASE_1003_VTABLE);
        // DCHECK_EQ(kOpcode, node->opcode());
        this
    }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        ConstructParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

impl JSConstructNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_CONSTRUCT_NODE_BASE_1004_VTABLE);
        // DCHECK_EQ(kOpcode, node->opcode());
        this
    }

    #[inline]
    pub unsafe fn new_target_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn target_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn new_target(this: *const Self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input((*this).base.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        ConstructParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

impl JSConstructWithArrayLikeNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_CONSTRUCT_NODE_BASE_1005_VTABLE);
        // DCHECK_EQ(kOpcode, node->opcode());
        this
    }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        ConstructParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

impl JSConstructWithSpreadNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = rt::table!(JS_CONSTRUCT_NODE_BASE_1006_VTABLE);
        // DCHECK_EQ(kOpcode, node->opcode());
        this
    }

    #[inline]
    pub unsafe fn argument_count(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        ConstructParameters::arity_without_implicit_args(Self::parameters(this))
    }
}

impl<const OPCODE: i32> JSConstructNodeBase<OPCODE> {
    #[inline]
    pub unsafe fn parameters(this: *const Self) -> *const ConstructParameters {
        construct_parameters_of(Node::op((*this).base.base.base.node()))
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input((*this).base.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructNodeBaseVtable<const OPCODE: i32> {
    pub argument_count: unsafe fn(*const JSConstructNodeBase<OPCODE>) -> i32,
}

pub type JSConstructForwardAllArgsNodeVtable = JSConstructNodeBaseVtable<1003>;

pub static JS_CONSTRUCT_NODE_BASE_1003_VTABLE: rt::Const<(rt::VTable<JSConstructForwardAllArgsNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSConstructForwardAllArgsNodeVtable { argument_count: JSConstructForwardAllArgsNode::argument_count },
    },));

pub type JSConstructNodeVtable = JSConstructNodeBaseVtable<1004>;

pub static JS_CONSTRUCT_NODE_BASE_1004_VTABLE: rt::Const<(rt::VTable<JSConstructNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSConstructNodeVtable { argument_count: JSConstructNode::argument_count },
    },));

pub type JSConstructWithArrayLikeNodeVtable = JSConstructNodeBaseVtable<1005>;

pub static JS_CONSTRUCT_NODE_BASE_1005_VTABLE: rt::Const<(rt::VTable<JSConstructWithArrayLikeNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSConstructWithArrayLikeNodeVtable { argument_count: JSConstructWithArrayLikeNode::argument_count },
    },));

pub type JSConstructWithSpreadNodeVtable = JSConstructNodeBaseVtable<1006>;

pub static JS_CONSTRUCT_NODE_BASE_1006_VTABLE: rt::Const<(rt::VTable<JSConstructWithSpreadNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSConstructWithSpreadNodeVtable { argument_count: JSConstructWithSpreadNode::argument_count },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadNamedNode {
    pub base: JSNodeWrapperBase,
}

impl JSLoadNamedNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSLoadNamed, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const NamedAccess { named_access_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn object(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadNamedFromSuperNode {
    pub base: JSNodeWrapperBase,
}

impl JSLoadNamedFromSuperNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSLoadNamedFromSuper, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const NamedAccess { named_access_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn home_object_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn home_object(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetNamedPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSSetNamedPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSSetNamedProperty, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const NamedAccess { named_access_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineNamedOwnPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSDefineNamedOwnPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSDefineNamedOwnProperty, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const DefineNamedOwnPropertyParameters {
        define_named_own_property_parameters_of(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStoreGlobalNode {
    pub base: JSNodeWrapperBase,
}

impl JSStoreGlobalNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSStoreGlobal, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const StoreGlobalParameters {
        store_global_parameters_of(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadGlobalNode {
    pub base: JSNodeWrapperBase,
}

impl JSLoadGlobalNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSLoadGlobal, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const LoadGlobalParameters {
        load_global_parameters_of(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateEmptyLiteralArrayNode {
    pub base: JSNodeWrapperBase,
}

impl JSCreateEmptyLiteralArrayNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSCreateEmptyLiteralArray, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const FeedbackParameter {
        feedback_parameter_of(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineKeyedOwnPropertyInLiteralNode {
    pub base: JSNodeWrapperBase,
}

impl JSDefineKeyedOwnPropertyInLiteralNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSDefineKeyedOwnPropertyInLiteral, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const FeedbackParameter {
        feedback_parameter_of(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn flags(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 3))
    }

    #[inline]
    pub unsafe fn name(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStoreInArrayLiteralNode {
    pub base: JSNodeWrapperBase,
}

impl JSStoreInArrayLiteralNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSStoreInArrayLiteral, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const FeedbackParameter {
        feedback_parameter_of(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn index(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateClosureNode {
    pub base: JSNodeWrapperBase,
}

impl JSCreateClosureNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSCreateClosure, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn shared_info(self) -> SharedFunctionInfoRef {
        shared_function_info_of(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn feedback_cell(self) -> TNode<FeedbackCell> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForInPrepareNode {
    pub base: JSNodeWrapperBase,
}

impl JSForInPrepareNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSForInPrepare, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const ForInParameters { for_in_parameters_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn enumerator(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForInNextNode {
    pub base: JSNodeWrapperBase,
}

impl JSForInNextNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSForInNext, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> *const ForInParameters { for_in_parameters_of(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn cache_array(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn cache_type(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 2))
    }

    #[inline]
    pub unsafe fn index(self) -> TNode<Smi> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 3))
    }

    #[inline]
    pub unsafe fn receiver(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFindNonDefaultConstructorOrConstructNode {
    pub base: JSNodeWrapperBase,
}

impl JSFindNonDefaultConstructorOrConstructNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSFindNonDefaultConstructorOrConstruct, node->opcode());
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn new_target(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn this_function(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.node(), 0))
    }
}

pub unsafe fn address_or_null(ref_: OptionalAllocationSiteRef) -> usize {
    if !ref_.has_value() {
        return NULL_ADDRESS;
    }
    AllocationSiteRef::object(ArrowOperatorHelper::arrow(&mut ref_.arrow())).base.address()
}

/// Avoids template definitions in the .cc file.
pub unsafe fn undefined_constant(jsgraph: *mut JSGraph) -> TNode<Oddball> {
    TNode::unchecked_cast(JSGraph::undefined_constant(jsgraph).to_node_ptr())
}

impl JSCreateClosureNode {
    pub unsafe fn get_feedback_cell_ref_checked(this: *const Self, broker: *mut JSHeapBroker) -> FeedbackCellRef {
        let m = HeapObjectMatcher::new((*this).feedback_cell().to_node_ptr());
        check!(ValueMatcher::has_resolved_value(&raw const m.base), c"m.HasResolvedValue()");
        make_ref_handle(
            broker,
            cast::<FeedbackCell, HeapObject, _, Handle<FeedbackCell>>(*ValueMatcher::resolved_value(&raw const m.base)),
        )
    }
}

pub unsafe fn print_call_frequency(os: *mut ostream, f: *const CallFrequency) -> *mut ostream {
    if (*f).is_unknown() {
        return print_str(os, c"unknown".as_ptr());
    }
    ostream::shl_f32(os, (*f).value())
}

pub unsafe fn print_construct_forward_varargs_parameters(
    os: *mut ostream,
    p: *const ConstructForwardVarargsParameters,
) -> *mut ostream {
    ostream::shl_u32(print_str(ostream::shl_usize(os, (*p).arity()), c", ".as_ptr()), (*p).start_index())
}

rt::forward!(*mut ostream as operator::OpShl<*const ConstructForwardVarargsParameters>: op_shl(os: Self, p: *const ConstructForwardVarargsParameters) -> Self = print_construct_forward_varargs_parameters);

// DCHECK_EQ(IrOpcode::JSConstructForwardVarargs, op->opcode());
pub unsafe fn construct_forward_varargs_parameters_of(op: *const Operator) -> *const ConstructForwardVarargsParameters {
    op_parameter::<
        ConstructForwardVarargsParameters,
        OpEqualTo<ConstructForwardVarargsParameters>,
        OpHash<ConstructForwardVarargsParameters>,
    >(op)
}

pub unsafe fn eq(lhs: *const ConstructParameters, rhs: *const ConstructParameters) -> bool {
    ConstructParameters::arity(lhs) == ConstructParameters::arity(rhs)
        && CallFrequency::eq(ConstructParameters::frequency(lhs), ConstructParameters::frequency(rhs))
        && feedback_source::eq(*ConstructParameters::feedback(lhs), *ConstructParameters::feedback(rhs))
}

pub unsafe fn ne(lhs: *const ConstructParameters, rhs: *const ConstructParameters) -> bool { !eq(lhs, rhs) }

pub unsafe fn hash_value_construct_parameters(p: *const ConstructParameters) -> usize {
    hash_combine_u32(
        ConstructParameters::arity(p),
        ConstructParameters::frequency(p),
        &rt::zeroed!(FeedbackSourceHash).call(ConstructParameters::feedback(p)),
    )
}

rt::forward!(*const ConstructParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_construct_parameters);

pub unsafe fn print_construct_parameters(os: *mut ostream, p: *const ConstructParameters) -> *mut ostream {
    print_call_frequency(
        print_str(ostream::shl_u32(os, ConstructParameters::arity(p)), c", ".as_ptr()),
        ConstructParameters::frequency(p),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const ConstructParameters>: op_shl(os: Self, p: *const ConstructParameters) -> Self = print_construct_parameters);

// DCHECK(op->opcode() == IrOpcode::JSConstruct || op->opcode() == IrOpcode::JSConstructWithArrayLike ||
//     op->opcode() == IrOpcode::JSConstructWithSpread || op->opcode() ==
//     IrOpcode::JSConstructForwardAllArgs);
pub unsafe fn construct_parameters_of(op: *const Operator) -> *const ConstructParameters {
    op_parameter::<ConstructParameters, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(op)
}

pub unsafe fn print_call_parameters(os: *mut ostream, p: *const CallParameters) -> *mut ostream {
    print_call_feedback_relation(
        print_str(
            print_speculation_mode(
                print_str(
                    print_convert_receiver_mode(
                        print_str(
                            print_call_frequency(
                                print_str(ostream::shl_usize(os, CallParameters::arity(p)), c", ".as_ptr()),
                                CallParameters::frequency(p),
                            ),
                            c", ".as_ptr(),
                        ),
                        CallParameters::convert_mode(p),
                    ),
                    c", ".as_ptr(),
                ),
                CallParameters::speculation_mode(p),
            ),
            c", ".as_ptr(),
        ),
        CallParameters::feedback_relation(p),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const CallParameters>: op_shl(os: Self, p: *const CallParameters) -> Self = print_call_parameters);

// DCHECK(op->opcode() == IrOpcode::JSCall || op->opcode() == IrOpcode::JSCallWithArrayLike || op->opcode()
//     == IrOpcode::JSCallWithSpread);
pub unsafe fn call_parameters_of(op: *const Operator) -> *const CallParameters {
    op_parameter::<CallParameters, OpEqualTo<CallParameters>, OpHash<CallParameters>>(op)
}

pub unsafe fn print_call_forward_varargs_parameters(
    os: *mut ostream,
    p: *const CallForwardVarargsParameters,
) -> *mut ostream {
    ostream::shl_u32(print_str(ostream::shl_usize(os, (*p).arity()), c", ".as_ptr()), (*p).start_index())
}

rt::forward!(*mut ostream as operator::OpShl<*const CallForwardVarargsParameters>: op_shl(os: Self, p: *const CallForwardVarargsParameters) -> Self = print_call_forward_varargs_parameters);

// DCHECK_EQ(IrOpcode::JSCallForwardVarargs, op->opcode());
pub unsafe fn call_forward_varargs_parameters_of(op: *const Operator) -> *const CallForwardVarargsParameters {
    op_parameter::<
        CallForwardVarargsParameters,
        OpEqualTo<CallForwardVarargsParameters>,
        OpHash<CallForwardVarargsParameters>,
    >(op)
}

pub unsafe fn eq_call_runtime_parameters(lhs: *const CallRuntimeParameters, rhs: *const CallRuntimeParameters) -> bool {
    (*lhs).id() == (*rhs).id() && (*lhs).arity() == (*rhs).arity()
}

pub unsafe fn ne_call_runtime_parameters(lhs: *const CallRuntimeParameters, rhs: *const CallRuntimeParameters) -> bool {
    !eq_call_runtime_parameters(lhs, rhs)
}

pub unsafe fn hash_value_call_runtime_parameters(p: *const CallRuntimeParameters) -> usize {
    hash_combine_with_2_args_3::<FunctionId, usize, FunctionId>((*p).id(), &(*p).arity())
}

rt::forward!(*const CallRuntimeParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_call_runtime_parameters);

pub unsafe fn print_call_runtime_parameters(os: *mut ostream, p: *const CallRuntimeParameters) -> *mut ostream {
    ostream::shl_usize(print_str(print_function_id(os, (*p).id()), c", ".as_ptr()), (*p).arity())
}

rt::forward!(*mut ostream as operator::OpShl<*const CallRuntimeParameters>: op_shl(os: Self, p: *const CallRuntimeParameters) -> Self = print_call_runtime_parameters);

// DCHECK_EQ(IrOpcode::JSCallRuntime, op->opcode());
pub unsafe fn call_runtime_parameters_of(op: *const Operator) -> *const CallRuntimeParameters {
    op_parameter::<CallRuntimeParameters, OpEqualTo<CallRuntimeParameters>, OpHash<CallRuntimeParameters>>(op)
}

impl ContextAccess {
    pub unsafe fn construct(this: *mut Self, depth: usize, index: usize, immutable: bool) {
        (*this).immutable_and_depth = <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(immutable)
            | BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                depth as u32,
            );
        (*this).index = index as u32;
        let _cmp = cmp_eq_impl_usize(
            depth,
            BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(
                (*this).immutable_and_depth,
            ),
        );
        rt::check!(_cmp, v8_fatal, c"depth == DepthField::decode(immutable_and_depth_)");
        rt::dcheck!(index <= u32::MAX as usize);
    }
}

pub unsafe fn eq_context_access(lhs: *const ContextAccess, rhs: *const ContextAccess) -> bool {
    (*lhs).depth() == (*rhs).depth() && (*lhs).index() == (*rhs).index() && (*lhs).immutable() == (*rhs).immutable()
}

pub unsafe fn ne_context_access(lhs: *const ContextAccess, rhs: *const ContextAccess) -> bool {
    !eq_context_access(lhs, rhs)
}

pub unsafe fn hash_value_context_access(access: *const ContextAccess) -> usize {
    hash_combine_with_3_args::<usize, usize, bool>((*access).depth(), &(*access).index(), &(*access).immutable())
}

rt::forward!(*const ContextAccess as HashValueWithCreateArrayParameters: hash_value(access: Self) -> usize = hash_value_context_access);

pub unsafe fn print_context_access(os: *mut ostream, access: *const ContextAccess) -> *mut ostream {
    ostream::shl_bool(
        print_str(
            ostream::shl_usize(print_str(ostream::shl_usize(os, (*access).depth()), c", ".as_ptr()), (*access).index()),
            c", ".as_ptr(),
        ),
        (*access).immutable(),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const ContextAccess>: op_shl(os: Self, access: *const ContextAccess) -> Self = print_context_access);

// DCHECK(op->opcode() == IrOpcode::JSLoadContextNoCell || op->opcode() == IrOpcode::JSLoadContext ||
//     op->opcode() == IrOpcode::JSStoreContextNoCell || op->opcode() == IrOpcode::JSStoreContext);
pub unsafe fn context_access_of(op: *const Operator) -> *const ContextAccess {
    op_parameter::<ContextAccess, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(op)
}

pub unsafe fn eq_create_function_context_parameters(
    lhs: *const CreateFunctionContextParameters,
    rhs: *const CreateFunctionContextParameters,
) -> bool {
    ScopeInfoRef::object(&raw const (*lhs).scope_info).base.location()
        == ScopeInfoRef::object(&raw const (*rhs).scope_info).base.location()
        && (*lhs).slot_count() == (*rhs).slot_count()
        && (*lhs).scope_type() == (*rhs).scope_type()
}

pub unsafe fn ne_create_function_context_parameters(
    lhs: *const CreateFunctionContextParameters,
    rhs: *const CreateFunctionContextParameters,
) -> bool {
    !eq_create_function_context_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_function_context_parameters(
    parameters: *const CreateFunctionContextParameters,
) -> usize {
    hash_combine_usize_ptr(
        ScopeInfoRef::object(&raw const (*parameters).scope_info).base.location(),
        &(*parameters).slot_count(),
        &((*parameters).scope_type() as i32),
    )
}

rt::forward!(*const CreateFunctionContextParameters as HashValueWithCreateArrayParameters: hash_value(parameters: Self) -> usize = hash_value_create_function_context_parameters);

pub unsafe fn print_create_function_context_parameters(
    os: *mut ostream,
    parameters: *const CreateFunctionContextParameters,
) -> *mut ostream {
    print_scope_type(
        print_str(ostream::shl_i32(os, (*parameters).slot_count()), c", ".as_ptr()),
        (*parameters).scope_type(),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const CreateFunctionContextParameters>: op_shl(os: Self, parameters: *const CreateFunctionContextParameters) -> Self = print_create_function_context_parameters);

// DCHECK_EQ(IrOpcode::JSCreateFunctionContext, op->opcode());
pub unsafe fn create_function_context_parameters_of(op: *const Operator) -> *const CreateFunctionContextParameters {
    op_parameter::<
        CreateFunctionContextParameters,
        OpEqualTo<CreateFunctionContextParameters>,
        OpHash<CreateFunctionContextParameters>,
    >(op)
}

pub unsafe fn eq_define_named_own_property_parameters(
    lhs: *const DefineNamedOwnPropertyParameters,
    rhs: *const DefineNamedOwnPropertyParameters,
) -> bool {
    DefineNamedOwnPropertyParameters::in_literal(lhs) == DefineNamedOwnPropertyParameters::in_literal(rhs)
        && NameRef::object(&raw const (*lhs).name).base.location()
            == NameRef::object(&raw const (*rhs).name).base.location()
        && feedback_source::eq(
            *DefineNamedOwnPropertyParameters::feedback(lhs),
            *DefineNamedOwnPropertyParameters::feedback(rhs),
        )
}

pub unsafe fn ne_define_named_own_property_parameters(
    lhs: *const DefineNamedOwnPropertyParameters,
    rhs: *const DefineNamedOwnPropertyParameters,
) -> bool {
    !eq_define_named_own_property_parameters(lhs, rhs)
}

pub unsafe fn hash_value_define_named_own_property_parameters(p: *const DefineNamedOwnPropertyParameters) -> usize {
    hash_combine_usize::<bool>(
        DefineNamedOwnPropertyParameters::in_literal(p),
        NameRef::object(&raw const (*p).name).base.location(),
        &rt::zeroed!(FeedbackSourceHash).call(DefineNamedOwnPropertyParameters::feedback(p)),
    )
}

rt::forward!(*const DefineNamedOwnPropertyParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_define_named_own_property_parameters);

pub unsafe fn print_define_named_own_property_parameters(
    os: *mut ostream,
    p: *const DefineNamedOwnPropertyParameters,
) -> *mut ostream {
    print_brief(os, &Brief::new(NameRef::object(&raw const (*p).name).deref().base.base))
}

rt::forward!(*mut ostream as operator::OpShl<*const DefineNamedOwnPropertyParameters>: op_shl(os: Self, p: *const DefineNamedOwnPropertyParameters) -> Self = print_define_named_own_property_parameters);

// DCHECK_EQ(IrOpcode::JSDefineNamedOwnProperty, op->opcode());
pub unsafe fn define_named_own_property_parameters_of(op: *const Operator) -> *const DefineNamedOwnPropertyParameters {
    op_parameter::<
        DefineNamedOwnPropertyParameters,
        OpEqualTo<DefineNamedOwnPropertyParameters>,
        OpHash<DefineNamedOwnPropertyParameters>,
    >(op)
}

pub unsafe fn eq_feedback_parameter(lhs: *const FeedbackParameter, rhs: *const FeedbackParameter) -> bool {
    feedback_source::eq(*FeedbackParameter::feedback(lhs), *FeedbackParameter::feedback(rhs))
}

pub unsafe fn ne_feedback_parameter(lhs: *const FeedbackParameter, rhs: *const FeedbackParameter) -> bool {
    !eq_feedback_parameter(lhs, rhs)
}

pub unsafe fn hash_value_feedback_parameter(p: *const FeedbackParameter) -> usize {
    rt::zeroed!(FeedbackSourceHash).call(FeedbackParameter::feedback(p))
}

rt::forward!(*const FeedbackParameter as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_feedback_parameter);

pub unsafe fn print_feedback_parameter(os: *mut ostream, p: *const FeedbackParameter) -> *mut ostream {
    print_feedback_source(os, FeedbackParameter::feedback(p))
}

rt::forward!(*mut ostream as operator::OpShl<*const FeedbackParameter>: op_shl(os: Self, p: *const FeedbackParameter) -> Self = print_feedback_parameter);

// DCHECK(JSOperator::is_binary_with_feedback(op->opcode()) || op->opcode() ==
//     IrOpcode::JSCreateEmptyLiteralArray || op->opcode() == IrOpcode::JSInstanceOf || op->opcode() ==
//     IrOpcode::JSDefineKeyedOwnPropertyInLiteral || op->opcode() == IrOpcode::JSStoreInArrayLiteral);
pub unsafe fn feedback_parameter_of(op: *const Operator) -> *const FeedbackParameter {
    op_parameter::<FeedbackParameter, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(op)
}

pub unsafe fn eq_embedded_hint_parameter(lhs: *const EmbeddedHintParameter, rhs: *const EmbeddedHintParameter) -> bool {
    eq_variant(EmbeddedHintParameter::hint(lhs), EmbeddedHintParameter::hint(rhs))
}

pub unsafe fn ne_embedded_hint_parameter(lhs: *const EmbeddedHintParameter, rhs: *const EmbeddedHintParameter) -> bool {
    !eq_embedded_hint_parameter(lhs, rhs)
}

pub unsafe fn hash_value_embedded_hint_parameter(p: *const EmbeddedHintParameter) -> usize {
    visit_monostate(&mut HashValueClosure { _empty: 0 }, EmbeddedHintParameter::hint(p))
}

rt::forward!(*const EmbeddedHintParameter as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_embedded_hint_parameter);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashValueClosure {
    pub _empty: u8,
}

impl HashValueClosure {
    #[inline]
    pub unsafe fn call_monostate(this: *const Self, hint: monostate) -> usize { 0 }

    #[inline]
    pub unsafe fn call_binary_operation_hint(this: *const Self, hint: BinaryOperationHint) -> usize { hint as usize }

    #[inline]
    pub unsafe fn call_compare_operation_hint(this: *const Self, hint: CompareOperationHint) -> usize { hint as usize }
}

rt::forward!(HashValueClosure as CallWithArgsAndArgs<monostate, usize, monostate, (), 0, 0, 0>: call(this: *const Self, hint: monostate) -> usize = Self::call_monostate);
rt::forward!(HashValueClosure as CallWithArgsAndArgs<BinaryOperationHint, usize, BinaryOperationHint, (), 0, 0, 0>: call(this: *const Self, hint: BinaryOperationHint) -> usize = Self::call_binary_operation_hint);
rt::forward!(HashValueClosure as CallWithArgsAndArgs<CompareOperationHint, usize, CompareOperationHint, (), 0, 0, 0>: call(this: *const Self, hint: CompareOperationHint) -> usize = Self::call_compare_operation_hint);

pub unsafe fn print_embedded_hint_parameter(os: *mut ostream, p: *const EmbeddedHintParameter) -> *mut ostream {
    visit_monostate_print_embedded_hint_parameter_closure(
        &mut PrintEmbeddedHintParameterClosure { os },
        EmbeddedHintParameter::hint(p),
    );
    os
}

rt::forward!(*mut ostream as operator::OpShl<*const EmbeddedHintParameter>: op_shl(os: Self, p: *const EmbeddedHintParameter) -> Self = print_embedded_hint_parameter);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintEmbeddedHintParameterClosure {
    pub os: *mut ostream,
}

impl PrintEmbeddedHintParameterClosure {
    #[inline]
    pub unsafe fn call_monostate(this: *const Self, hint: monostate) { print_str((*this).os, c"Invalid".as_ptr()); }

    #[inline]
    pub unsafe fn call<hint_auto: Copy>(this: *const Self, hint: hint_auto)
    where
        *mut ostream: OpShl<hint_auto>,
    {
        <*mut ostream as OpShl<hint_auto>>::op_shl((*this).os, hint);
    }
}

pub trait OpShl<T>: Sized {
    unsafe fn op_shl(os: *mut ostream, hint: T) -> *mut ostream;
}

impl<hint_auto: Copy> CallWithAlt<hint_auto, hint_auto, 0, (), 0, 0> for PrintEmbeddedHintParameterClosure
where
    *mut ostream: OpShl<hint_auto>,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, hint: hint_auto) {
        PrintEmbeddedHintParameterClosure::call::<hint_auto>(this, hint)
    }
}

// DCHECK(JSOperator::IsBinaryWithEmbeddedFeedback(op->opcode()) ||
//     JSOperator::IsUnaryWithEmbeddedFeedback(op->opcode()));
pub unsafe fn embedded_hint_parameter_of(op: *const Operator) -> *const EmbeddedHintParameter {
    op_parameter::<EmbeddedHintParameter, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(op)
}

pub unsafe fn eq_named_access(lhs: *const NamedAccess, rhs: *const NamedAccess) -> bool {
    NameRef::object(&raw const (*lhs).name).base.location() == NameRef::object(&raw const (*rhs).name).base.location()
        && NamedAccess::language_mode(lhs) == NamedAccess::language_mode(rhs)
        && feedback_source::eq(*NamedAccess::feedback(lhs), *NamedAccess::feedback(rhs))
}

pub unsafe fn ne_named_access(lhs: *const NamedAccess, rhs: *const NamedAccess) -> bool { !eq_named_access(lhs, rhs) }

pub unsafe fn hash_value_named_access(p: *const NamedAccess) -> usize {
    hash_combine_with_3_args::<*mut usize, LanguageMode, usize>(
        NameRef::object(&raw const (*p).name).base.location(),
        &NamedAccess::language_mode(p),
        &rt::zeroed!(FeedbackSourceHash).call(NamedAccess::feedback(p)),
    )
}

rt::forward!(*const NamedAccess as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_named_access);

pub unsafe fn print_named_access(os: *mut ostream, p: *const NamedAccess) -> *mut ostream {
    print_language_mode(
        print_str(
            print_brief(os, &Brief::new(NameRef::object(&raw const (*p).name).deref().base.base)),
            c", ".as_ptr(),
        ),
        NamedAccess::language_mode(p),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const NamedAccess>: op_shl(os: Self, p: *const NamedAccess) -> Self = print_named_access);

// DCHECK(op->opcode() == IrOpcode::JSLoadNamed || op->opcode() == IrOpcode::JSLoadNamedFromSuper ||
//     op->opcode() == IrOpcode::JSSetNamedProperty);
pub unsafe fn named_access_of(op: *const Operator) -> *const NamedAccess {
    op_parameter::<NamedAccess, OpEqualTo<NamedAccess>, OpHash<NamedAccess>>(op)
}

pub unsafe fn print_property_access(os: *mut ostream, p: *const PropertyAccess) -> *mut ostream {
    print_feedback_source(
        print_str(print_language_mode(os, PropertyAccess::language_mode(p)), c", ".as_ptr()),
        PropertyAccess::feedback(p),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const PropertyAccess>: op_shl(os: Self, p: *const PropertyAccess) -> Self = print_property_access);

pub unsafe fn eq_property_access(lhs: *const PropertyAccess, rhs: *const PropertyAccess) -> bool {
    PropertyAccess::language_mode(lhs) == PropertyAccess::language_mode(rhs)
        && feedback_source::eq(*PropertyAccess::feedback(lhs), *PropertyAccess::feedback(rhs))
}

pub unsafe fn ne_property_access(lhs: *const PropertyAccess, rhs: *const PropertyAccess) -> bool {
    !eq_property_access(lhs, rhs)
}

// DCHECK(op->opcode() == IrOpcode::JSHasProperty || op->opcode() == IrOpcode::JSLoadProperty || op->opcode()
//     == IrOpcode::JSSetKeyedProperty || op->opcode() == IrOpcode::JSDefineKeyedOwnProperty);
pub unsafe fn property_access_of(op: *const Operator) -> *const PropertyAccess {
    op_parameter::<PropertyAccess, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(op)
}

pub unsafe fn hash_value_property_access(p: *const PropertyAccess) -> usize {
    hash_combine_with_2_args::<LanguageMode, usize, usize>(
        PropertyAccess::language_mode(p),
        rt::zeroed!(FeedbackSourceHash).call(PropertyAccess::feedback(p)),
    )
}

rt::forward!(*const PropertyAccess as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_property_access);

pub unsafe fn eq_create_generator_object_parameters(
    lhs: *const CreateGeneratorObjectParameters,
    rhs: *const CreateGeneratorObjectParameters,
) -> bool {
    (*lhs).bytecode_array.base.location() == (*rhs).bytecode_array.base.location()
}

pub unsafe fn ne_create_generator_object_parameters(
    lhs: *const CreateGeneratorObjectParameters,
    rhs: *const CreateGeneratorObjectParameters,
) -> bool {
    !eq_create_generator_object_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_generator_object_parameters(p: *const CreateGeneratorObjectParameters) -> usize {
    hashing::hash_combine_usize((*p).bytecode_array.base.location())
}

rt::forward!(*const CreateGeneratorObjectParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_create_generator_object_parameters);

pub unsafe fn print_create_generator_object_parameters(
    os: *mut ostream,
    p: *const CreateGeneratorObjectParameters,
) -> *mut ostream {
    print_brief(os, &Brief::new((*p).bytecode_array.deref().base.base))
}

rt::forward!(*mut ostream as operator::OpShl<*const CreateGeneratorObjectParameters>: op_shl(os: Self, p: *const CreateGeneratorObjectParameters) -> Self = print_create_generator_object_parameters);

// DCHECK_EQ(IrOpcode::JSCreateGeneratorObject, op->opcode());
pub unsafe fn create_generator_object_parameters_of(op: *const Operator) -> *const CreateGeneratorObjectParameters {
    op_parameter::<
        CreateGeneratorObjectParameters,
        OpEqualTo<CreateGeneratorObjectParameters>,
        OpHash<CreateGeneratorObjectParameters>,
    >(op)
}

pub unsafe fn eq_load_global_parameters(lhs: *const LoadGlobalParameters, rhs: *const LoadGlobalParameters) -> bool {
    NameRef::object(&raw const (*lhs).name).base.location() == NameRef::object(&raw const (*rhs).name).base.location()
        && feedback_source::eq(*LoadGlobalParameters::feedback(lhs), *LoadGlobalParameters::feedback(rhs))
        && LoadGlobalParameters::typeof_mode(lhs) == LoadGlobalParameters::typeof_mode(rhs)
}

pub unsafe fn ne_load_global_parameters(lhs: *const LoadGlobalParameters, rhs: *const LoadGlobalParameters) -> bool {
    !eq_load_global_parameters(lhs, rhs)
}

pub unsafe fn hash_value_load_global_parameters(p: *const LoadGlobalParameters) -> usize {
    hash_combine_i32_usize(
        NameRef::object(&raw const (*p).name).base.location(),
        &(LoadGlobalParameters::typeof_mode(p) as i32),
    )
}

rt::forward!(*const LoadGlobalParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_load_global_parameters);

pub unsafe fn print_load_global_parameters(os: *mut ostream, p: *const LoadGlobalParameters) -> *mut ostream {
    ostream::shl_i32(
        print_str(
            print_brief(os, &Brief::new(NameRef::object(&raw const (*p).name).deref().base.base)),
            c", ".as_ptr(),
        ),
        LoadGlobalParameters::typeof_mode(p) as i32,
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const LoadGlobalParameters>: op_shl(os: Self, p: *const LoadGlobalParameters) -> Self = print_load_global_parameters);

// DCHECK_EQ(IrOpcode::JSLoadGlobal, op->opcode());
pub unsafe fn load_global_parameters_of(op: *const Operator) -> *const LoadGlobalParameters {
    op_parameter::<LoadGlobalParameters, OpEqualTo<LoadGlobalParameters>, OpHash<LoadGlobalParameters>>(op)
}

pub unsafe fn eq_store_global_parameters(lhs: *const StoreGlobalParameters, rhs: *const StoreGlobalParameters) -> bool {
    StoreGlobalParameters::language_mode(lhs) == StoreGlobalParameters::language_mode(rhs)
        && NameRef::object(&raw const (*lhs).name).base.location()
            == NameRef::object(&raw const (*rhs).name).base.location()
        && feedback_source::eq(*StoreGlobalParameters::feedback(lhs), *StoreGlobalParameters::feedback(rhs))
}

pub unsafe fn ne_store_global_parameters(lhs: *const StoreGlobalParameters, rhs: *const StoreGlobalParameters) -> bool {
    !eq_store_global_parameters(lhs, rhs)
}

pub unsafe fn hash_value_store_global_parameters(p: *const StoreGlobalParameters) -> usize {
    hash_combine_usize::<LanguageMode>(
        StoreGlobalParameters::language_mode(p),
        NameRef::object(&raw const (*p).name).base.location(),
        &rt::zeroed!(FeedbackSourceHash).call(StoreGlobalParameters::feedback(p)),
    )
}

rt::forward!(*const StoreGlobalParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_store_global_parameters);

pub unsafe fn print_store_global_parameters(os: *mut ostream, p: *const StoreGlobalParameters) -> *mut ostream {
    print_brief(
        print_str(print_language_mode(os, StoreGlobalParameters::language_mode(p)), c", ".as_ptr()),
        &Brief::new(NameRef::object(&raw const (*p).name).deref().base.base),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const StoreGlobalParameters>: op_shl(os: Self, p: *const StoreGlobalParameters) -> Self = print_store_global_parameters);

// DCHECK_EQ(IrOpcode::JSStoreGlobal, op->opcode());
pub unsafe fn store_global_parameters_of(op: *const Operator) -> *const StoreGlobalParameters {
    op_parameter::<StoreGlobalParameters, OpEqualTo<StoreGlobalParameters>, OpHash<StoreGlobalParameters>>(op)
}

/// CreateArgumentsType is used as parameter to JSCreateArguments nodes.
// DCHECK_EQ(IrOpcode::JSCreateArguments, op->opcode());
pub unsafe fn create_arguments_type_of(op: *const Operator) -> *const CreateArgumentsType {
    op_parameter::<CreateArgumentsType, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>>(op)
}

pub unsafe fn eq_create_array_parameters(lhs: *const CreateArrayParameters, rhs: *const CreateArrayParameters) -> bool {
    CreateArrayParameters::arity(lhs) == CreateArrayParameters::arity(rhs)
        && address_or_null((*lhs).site) == address_or_null((*rhs).site)
        && feedback_source::eq(*CreateArrayParameters::call_feedback(lhs), *CreateArrayParameters::call_feedback(rhs))
}

pub unsafe fn ne_create_array_parameters(lhs: *const CreateArrayParameters, rhs: *const CreateArrayParameters) -> bool {
    !eq_create_array_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_array_parameters(p: *const CreateArrayParameters) -> usize {
    hash_combine_with_3_args::<usize, usize, usize>(
        CreateArrayParameters::arity(p),
        &address_or_null((*p).site),
        &rt::zeroed!(FeedbackSourceHash).call(&raw const (*p).feedback),
    )
}

rt::forward!(*const CreateArrayParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_create_array_parameters);

pub unsafe fn print_create_array_parameters(os: *mut ostream, p: *const CreateArrayParameters) -> *mut ostream {
    ostream::shl_usize(os, CreateArrayParameters::arity(p));
    if (*p).site.has_value() {
        print_brief(
            print_str(os, c", ".as_ptr()),
            &Brief::new(
                AllocationSiteRef::object(ArrowOperatorHelper::arrow(&mut (*p).site.arrow())).deref().base.base,
            ),
        );
    }
    print_feedback_source(print_str(os, c", ".as_ptr()), CreateArrayParameters::call_feedback(p));
    os
}

rt::forward!(*mut ostream as operator::OpShl<*const CreateArrayParameters>: op_shl(os: Self, p: *const CreateArrayParameters) -> Self = print_create_array_parameters);

// DCHECK_EQ(IrOpcode::JSCreateArray, op->opcode());
pub unsafe fn create_array_parameters_of(op: *const Operator) -> *const CreateArrayParameters {
    op_parameter::<CreateArrayParameters, OpEqualTo<CreateArrayParameters>, OpHash<CreateArrayParameters>>(op)
}

pub unsafe fn eq_create_array_iterator_parameters(
    lhs: *const CreateArrayIteratorParameters,
    rhs: *const CreateArrayIteratorParameters,
) -> bool {
    (*lhs).kind() == (*rhs).kind()
}

pub unsafe fn ne_create_array_iterator_parameters(
    lhs: *const CreateArrayIteratorParameters,
    rhs: *const CreateArrayIteratorParameters,
) -> bool {
    !eq_create_array_iterator_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_array_iterator_parameters(p: *const CreateArrayIteratorParameters) -> usize {
    (*p).kind() as usize
}

rt::forward!(*const CreateArrayIteratorParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_create_array_iterator_parameters);

pub unsafe fn print_create_array_iterator_parameters(
    os: *mut ostream,
    p: *const CreateArrayIteratorParameters,
) -> *mut ostream {
    print_iteration_kind(os, (*p).kind())
}

rt::forward!(*mut ostream as operator::OpShl<*const CreateArrayIteratorParameters>: op_shl(os: Self, p: *const CreateArrayIteratorParameters) -> Self = print_create_array_iterator_parameters);

// DCHECK_EQ(IrOpcode::JSCreateArrayIterator, op->opcode());
pub unsafe fn create_array_iterator_parameters_of(op: *const Operator) -> *const CreateArrayIteratorParameters {
    op_parameter::<
        CreateArrayIteratorParameters,
        OpEqualTo<CreateArrayIteratorParameters>,
        OpHash<CreateArrayIteratorParameters>,
    >(op)
}

pub unsafe fn eq_create_collection_iterator_parameters(
    lhs: *const CreateCollectionIteratorParameters,
    rhs: *const CreateCollectionIteratorParameters,
) -> bool {
    (*lhs).collection_kind() == (*rhs).collection_kind() && (*lhs).iteration_kind() == (*rhs).iteration_kind()
}

pub unsafe fn ne_create_collection_iterator_parameters(
    lhs: *const CreateCollectionIteratorParameters,
    rhs: *const CreateCollectionIteratorParameters,
) -> bool {
    !eq_create_collection_iterator_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_collection_iterator_parameters(p: *const CreateCollectionIteratorParameters) -> usize {
    hash_combine_usize_2((*p).collection_kind() as usize, (*p).iteration_kind() as usize)
}

rt::forward!(*const CreateCollectionIteratorParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_create_collection_iterator_parameters);

pub unsafe fn print_create_collection_iterator_parameters(
    os: *mut ostream,
    p: *const CreateCollectionIteratorParameters,
) -> *mut ostream {
    print_iteration_kind(
        print_str(print_collection_kind(os, (*p).collection_kind()), c", ".as_ptr()),
        (*p).iteration_kind(),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const CreateCollectionIteratorParameters>: op_shl(os: Self, p: *const CreateCollectionIteratorParameters) -> Self = print_create_collection_iterator_parameters);

// DCHECK_EQ(IrOpcode::JSCreateCollectionIterator, op->opcode());
pub unsafe fn create_collection_iterator_parameters_of(
    op: *const Operator,
) -> *const CreateCollectionIteratorParameters {
    op_parameter::<
        CreateCollectionIteratorParameters,
        OpEqualTo<CreateCollectionIteratorParameters>,
        OpHash<CreateCollectionIteratorParameters>,
    >(op)
}

pub unsafe fn eq_create_bound_function_parameters(
    lhs: *const CreateBoundFunctionParameters,
    rhs: *const CreateBoundFunctionParameters,
) -> bool {
    (*lhs).arity() == (*rhs).arity()
        && MapRef::object(&raw const (*lhs).map).base.location()
            == MapRef::object(&raw const (*rhs).map).base.location()
}

pub unsafe fn ne_create_bound_function_parameters(
    lhs: *const CreateBoundFunctionParameters,
    rhs: *const CreateBoundFunctionParameters,
) -> bool {
    !eq_create_bound_function_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_bound_function_parameters(p: *const CreateBoundFunctionParameters) -> usize {
    hash_combine_with_2_args_4::<usize, *mut usize, usize>(
        (*p).arity(),
        &MapRef::object(&raw const (*p).map).base.location(),
    )
}

rt::forward!(*const CreateBoundFunctionParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_create_bound_function_parameters);

pub unsafe fn print_create_bound_function_parameters(
    os: *mut ostream,
    p: *const CreateBoundFunctionParameters,
) -> *mut ostream {
    ostream::shl_usize(os, (*p).arity());
    if !MapRef::object(&raw const (*p).map).base.is_null() {
        print_brief(print_str(os, c", ".as_ptr()), &Brief::new(MapRef::object(&raw const (*p).map).deref().base.base));
    }
    os
}

rt::forward!(*mut ostream as operator::OpShl<*const CreateBoundFunctionParameters>: op_shl(os: Self, p: *const CreateBoundFunctionParameters) -> Self = print_create_bound_function_parameters);

// DCHECK_EQ(IrOpcode::JSCreateBoundFunction, op->opcode());
pub unsafe fn create_bound_function_parameters_of(op: *const Operator) -> *const CreateBoundFunctionParameters {
    op_parameter::<
        CreateBoundFunctionParameters,
        OpEqualTo<CreateBoundFunctionParameters>,
        OpHash<CreateBoundFunctionParameters>,
    >(op)
}

pub unsafe fn eq_get_template_object_parameters(
    lhs: *const GetTemplateObjectParameters,
    rhs: *const GetTemplateObjectParameters,
) -> bool {
    TemplateObjectDescriptionRef::object(&raw const (*lhs).description).base.location()
        == TemplateObjectDescriptionRef::object(&raw const (*rhs).description).base.location()
        && SharedFunctionInfoRef::object(&raw const (*lhs).shared).base.location()
            == SharedFunctionInfoRef::object(&raw const (*rhs).shared).base.location()
        && feedback_source::eq(*GetTemplateObjectParameters::feedback(lhs), *GetTemplateObjectParameters::feedback(rhs))
}

pub unsafe fn ne_get_template_object_parameters(
    lhs: *const GetTemplateObjectParameters,
    rhs: *const GetTemplateObjectParameters,
) -> bool {
    !eq_get_template_object_parameters(lhs, rhs)
}

pub unsafe fn hash_value_get_template_object_parameters(p: *const GetTemplateObjectParameters) -> usize {
    hash_combine_with_3_args::<*mut usize, *mut usize, usize>(
        TemplateObjectDescriptionRef::object(&raw const (*p).description).base.location(),
        &SharedFunctionInfoRef::object(&raw const (*p).shared).base.location(),
        &rt::zeroed!(FeedbackSourceHash).call(GetTemplateObjectParameters::feedback(p)),
    )
}

rt::forward!(*const GetTemplateObjectParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_get_template_object_parameters);

pub unsafe fn print_get_template_object_parameters(
    os: *mut ostream,
    p: *const GetTemplateObjectParameters,
) -> *mut ostream {
    print_brief(
        print_str(
            print_brief(
                os,
                &Brief::new(TemplateObjectDescriptionRef::object(&raw const (*p).description).deref().base.base),
            ),
            c", ".as_ptr(),
        ),
        &Brief::new(SharedFunctionInfoRef::object(&raw const (*p).shared).deref().base.base),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const GetTemplateObjectParameters>: op_shl(os: Self, p: *const GetTemplateObjectParameters) -> Self = print_get_template_object_parameters);

// DCHECK(op->opcode() == IrOpcode::JSGetTemplateObject);
pub unsafe fn get_template_object_parameters_of(op: *const Operator) -> *const GetTemplateObjectParameters {
    op_parameter::<
        GetTemplateObjectParameters,
        OpEqualTo<GetTemplateObjectParameters>,
        OpHash<GetTemplateObjectParameters>,
    >(op)
}

pub unsafe fn eq_create_literal_parameters(
    lhs: *const CreateLiteralParameters,
    rhs: *const CreateLiteralParameters,
) -> bool {
    HeapObjectRef::object(&raw const (*lhs).constant).base.location()
        == HeapObjectRef::object(&raw const (*rhs).constant).base.location()
        && feedback_source::eq(*CreateLiteralParameters::feedback(lhs), *CreateLiteralParameters::feedback(rhs))
        && CreateLiteralParameters::length(lhs) == CreateLiteralParameters::length(rhs)
        && CreateLiteralParameters::flags(lhs) == CreateLiteralParameters::flags(rhs)
}

pub unsafe fn ne_create_literal_parameters(
    lhs: *const CreateLiteralParameters,
    rhs: *const CreateLiteralParameters,
) -> bool {
    !eq_create_literal_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_literal_parameters(p: *const CreateLiteralParameters) -> usize {
    hash_combine_i32_i32_usize(
        HeapObjectRef::object(&raw const (*p).constant).base.location(),
        &rt::zeroed!(FeedbackSourceHash).call(CreateLiteralParameters::feedback(p)),
        &CreateLiteralParameters::length(p),
        &CreateLiteralParameters::flags(p),
    )
}

rt::forward!(*const CreateLiteralParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_create_literal_parameters);

pub unsafe fn print_create_literal_parameters(os: *mut ostream, p: *const CreateLiteralParameters) -> *mut ostream {
    ostream::shl_i32(
        print_str(
            ostream::shl_i32(
                print_str(
                    print_brief(
                        os,
                        &Brief::new(HeapObjectRef::object(&raw const (*p).constant).deref_heap_object().base),
                    ),
                    c", ".as_ptr(),
                ),
                CreateLiteralParameters::length(p),
            ),
            c", ".as_ptr(),
        ),
        CreateLiteralParameters::flags(p),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const CreateLiteralParameters>: op_shl(os: Self, p: *const CreateLiteralParameters) -> Self = print_create_literal_parameters);

pub unsafe fn eq_set_prototype_properties_parameters(
    lhs: *const SetPrototypePropertiesParameters,
    rhs: *const SetPrototypePropertiesParameters,
) -> bool {
    ObjectBoilerplateDescriptionRef::object(&raw const (*lhs).constant).base.location()
        == ObjectBoilerplateDescriptionRef::object(&raw const (*rhs).constant).base.location()
        && feedback_source::eq((*lhs).source, (*rhs).source)
}

pub unsafe fn ne_set_prototype_properties_parameters(
    lhs: *const SetPrototypePropertiesParameters,
    rhs: *const SetPrototypePropertiesParameters,
) -> bool {
    !eq_set_prototype_properties_parameters(lhs, rhs)
}

pub unsafe fn hash_value_set_prototype_properties_parameters(p: *const SetPrototypePropertiesParameters) -> usize {
    hash_combine_with_2_args_5::<*mut usize, FeedbackSource, *const FeedbackSource, usize>(
        ObjectBoilerplateDescriptionRef::object(&raw const (*p).constant).base.location(),
        &raw const (*p).source,
    )
}

rt::forward!(*const SetPrototypePropertiesParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_set_prototype_properties_parameters);

pub unsafe fn print_set_prototype_properties_parameters(
    os: *mut ostream,
    p: *const SetPrototypePropertiesParameters,
) -> *mut ostream {
    print_feedback_source(
        print_str(
            print_brief(
                os,
                &Brief::new(ObjectBoilerplateDescriptionRef::object(&raw const (*p).constant).deref().base.base),
            ),
            c"\nslot: ".as_ptr(),
        ),
        &raw const (*p).source,
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const SetPrototypePropertiesParameters>: op_shl(os: Self, p: *const SetPrototypePropertiesParameters) -> Self = print_set_prototype_properties_parameters);

// DCHECK_EQ(IrOpcode::JSSetPrototypeProperties, op->opcode());
pub unsafe fn set_prototype_properties_parameters_of(op: *const Operator) -> SetPrototypePropertiesParameters {
    *op_parameter::<
        SetPrototypePropertiesParameters,
        OpEqualTo<SetPrototypePropertiesParameters>,
        OpHash<SetPrototypePropertiesParameters>,
    >(op)
}

// DCHECK(op->opcode() == IrOpcode::JSCreateLiteralArray || op->opcode() == IrOpcode::JSCreateLiteralObject
//     || op->opcode() == IrOpcode::JSCreateLiteralRegExp);
pub unsafe fn create_literal_parameters_of(op: *const Operator) -> *const CreateLiteralParameters {
    op_parameter::<CreateLiteralParameters, OpEqualTo<CreateLiteralParameters>, OpHash<CreateLiteralParameters>>(op)
}

pub unsafe fn eq_clone_object_parameters(lhs: *const CloneObjectParameters, rhs: *const CloneObjectParameters) -> bool {
    feedback_source::eq(*CloneObjectParameters::feedback(lhs), *CloneObjectParameters::feedback(rhs))
        && CloneObjectParameters::flags(lhs) == CloneObjectParameters::flags(rhs)
}

pub unsafe fn ne_clone_object_parameters(lhs: *const CloneObjectParameters, rhs: *const CloneObjectParameters) -> bool {
    !eq_clone_object_parameters(lhs, rhs)
}

pub unsafe fn hash_value_clone_object_parameters(p: *const CloneObjectParameters) -> usize {
    hash_combine::<usize>(
        rt::zeroed!(FeedbackSourceHash).call(CloneObjectParameters::feedback(p)),
        &CloneObjectParameters::flags(p),
    )
}

rt::forward!(*const CloneObjectParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_clone_object_parameters);

pub unsafe fn print_clone_object_parameters(os: *mut ostream, p: *const CloneObjectParameters) -> *mut ostream {
    ostream::shl_i32(os, CloneObjectParameters::flags(p))
}

rt::forward!(*mut ostream as operator::OpShl<*const CloneObjectParameters>: op_shl(os: Self, p: *const CloneObjectParameters) -> Self = print_clone_object_parameters);

// DCHECK(op->opcode() == IrOpcode::JSCloneObject);
pub unsafe fn clone_object_parameters_of(op: *const Operator) -> *const CloneObjectParameters {
    op_parameter::<CloneObjectParameters, OpEqualTo<CloneObjectParameters>, OpHash<CloneObjectParameters>>(op)
}

pub unsafe fn print_get_iterator_parameters(os: *mut ostream, p: *const GetIteratorParameters) -> *mut ostream {
    print_feedback_source(
        print_str(print_feedback_source(os, GetIteratorParameters::load_feedback(p)), c", ".as_ptr()),
        GetIteratorParameters::call_feedback(p),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const GetIteratorParameters>: op_shl(os: Self, p: *const GetIteratorParameters) -> Self = print_get_iterator_parameters);

pub unsafe fn eq_get_iterator_parameters(lhs: *const GetIteratorParameters, rhs: *const GetIteratorParameters) -> bool {
    feedback_source::eq(*GetIteratorParameters::load_feedback(lhs), *GetIteratorParameters::load_feedback(rhs))
        && feedback_source::eq(*GetIteratorParameters::call_feedback(lhs), *GetIteratorParameters::call_feedback(rhs))
}

pub unsafe fn ne_get_iterator_parameters(lhs: *const GetIteratorParameters, rhs: *const GetIteratorParameters) -> bool {
    !eq_get_iterator_parameters(lhs, rhs)
}

// DCHECK(op->opcode() == IrOpcode::JSGetIterator);
pub unsafe fn get_iterator_parameters_of(op: *const Operator) -> *const GetIteratorParameters {
    op_parameter::<GetIteratorParameters, OpEqualTo<GetIteratorParameters>, OpHash<GetIteratorParameters>>(op)
}

pub unsafe fn hash_value_get_iterator_parameters(p: *const GetIteratorParameters) -> usize {
    hash_combine_usize_2(
        rt::zeroed!(FeedbackSourceHash).call(GetIteratorParameters::load_feedback(p)),
        rt::zeroed!(FeedbackSourceHash).call(GetIteratorParameters::call_feedback(p)),
    )
}

rt::forward!(*const GetIteratorParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_get_iterator_parameters);

pub unsafe fn print_for_of_next_parameters(os: *mut ostream, p: *const ForOfNextParameters) -> *mut ostream {
    print_feedback_source(os, ForOfNextParameters::call_feedback(p))
}

rt::forward!(*mut ostream as operator::OpShl<*const ForOfNextParameters>: op_shl(os: Self, p: *const ForOfNextParameters) -> Self = print_for_of_next_parameters);

pub unsafe fn eq_for_of_next_parameters(lhs: *const ForOfNextParameters, rhs: *const ForOfNextParameters) -> bool {
    feedback_source::eq(*ForOfNextParameters::call_feedback(lhs), *ForOfNextParameters::call_feedback(rhs))
}

pub unsafe fn ne_for_of_next_parameters(lhs: *const ForOfNextParameters, rhs: *const ForOfNextParameters) -> bool {
    !eq_for_of_next_parameters(lhs, rhs)
}

// DCHECK(op->opcode() == IrOpcode::JSForOfNext);
pub unsafe fn for_of_next_parameters_of(op: *const Operator) -> *const ForOfNextParameters {
    op_parameter::<ForOfNextParameters, OpEqualTo<ForOfNextParameters>, OpHash<ForOfNextParameters>>(op)
}

pub unsafe fn hash_value_for_of_next_parameters(p: *const ForOfNextParameters) -> usize {
    rt::zeroed!(FeedbackSourceHash).call(ForOfNextParameters::call_feedback(p))
}

rt::forward!(*const ForOfNextParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_for_of_next_parameters);

pub unsafe fn hash_value_to_object_mode(mode: ToObjectMode) -> usize { mode as usize }

rt::forward!(ToObjectMode as HashValueWithId: hash_value(mode: Self) -> usize = hash_value_to_object_mode);

pub unsafe fn print_to_object_mode(os: *mut ostream, mode: ToObjectMode) -> *mut ostream {
    match mode {
        ToObjectMode::Explicit => print_str(os, c"Explicit".as_ptr()),
        ToObjectMode::ForInOrWith => print_str(os, c"ForInOrWith".as_ptr()),
    }
}

rt::forward!(*mut ostream as operator::OpShl<ToObjectMode>: op_shl(os: Self, mode: ToObjectMode) -> Self = print_to_object_mode);

// DCHECK_EQ(IrOpcode::JSToObject, op->opcode());
pub unsafe fn to_object_mode_of(op: *const Operator) -> ToObjectMode {
    *op_parameter::<ToObjectMode, OpEqualTo<ToObjectMode>, OpHash<ToObjectMode>>(op)
}

pub unsafe fn hash_value_for_in_mode(mode: *const ForInMode) -> usize { *mode as usize }

rt::forward!(*const ForInMode as HashValueWithCreateArrayParameters: hash_value(mode: Self) -> usize = hash_value_for_in_mode);

pub unsafe fn print_for_in_mode(os: *mut ostream, mode: *const ForInMode) -> *mut ostream {
    match *mode {
        ForInMode::UseEnumCacheKeysAndIndices => print_str(os, c"UseEnumCacheKeysAndIndices".as_ptr()),
        ForInMode::UseEnumCacheKeys => print_str(os, c"UseEnumCacheKeys".as_ptr()),
        ForInMode::Generic => print_str(os, c"Generic".as_ptr()),
    }
}

pub unsafe fn eq_for_in_parameters(lhs: *const ForInParameters, rhs: *const ForInParameters) -> bool {
    feedback_source::eq(*ForInParameters::feedback(lhs), *ForInParameters::feedback(rhs))
        && ForInParameters::mode(lhs) == ForInParameters::mode(rhs)
}

pub unsafe fn ne_for_in_parameters(lhs: *const ForInParameters, rhs: *const ForInParameters) -> bool {
    !eq_for_in_parameters(lhs, rhs)
}

pub unsafe fn hash_value_for_in_parameters(p: *const ForInParameters) -> usize {
    hash_combine_with_2_args::<usize, ForInMode, *const ForInMode>(
        rt::zeroed!(FeedbackSourceHash).call(ForInParameters::feedback(p)),
        &ForInParameters::mode(p),
    )
}

rt::forward!(*const ForInParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_for_in_parameters);

pub unsafe fn print_for_in_parameters(os: *mut ostream, p: *const ForInParameters) -> *mut ostream {
    print_for_in_mode(
        print_str(print_feedback_source(os, ForInParameters::feedback(p)), c", ".as_ptr()),
        &ForInParameters::mode(p),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const ForInParameters>: op_shl(os: Self, p: *const ForInParameters) -> Self = print_for_in_parameters);

// DCHECK(op->opcode() == IrOpcode::JSForInNext || op->opcode() == IrOpcode::JSForInPrepare);
pub unsafe fn for_in_parameters_of(op: *const Operator) -> *const ForInParameters {
    op_parameter::<ForInParameters, OpEqualTo<ForInParameters>, OpHash<ForInParameters>>(op)
}

impl JSWasmCallParameters {
    pub unsafe fn construct(
        this: *mut Self,
        native_module: *mut NativeModule,
        function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: *const FeedbackSource,
        internal_function: Handle<WasmInternalFunction>,
    ) {
        (*this).native_module = native_module;
        (*this).function_index = function_index;
        (*this).shared_fct_info = shared_fct_info;
        (*this).feedback = *feedback;
        (*this).internal_function = internal_function;
        rt::dcheck!(!(*this).internal_function.base.is_null());
    }
}

// DCHECK_EQ(IrOpcode::JSWasmCall, op->opcode());
pub unsafe fn js_wasm_call_parameters_of(op: *const Operator) -> *const JSWasmCallParameters {
    op_parameter::<JSWasmCallParameters, OpEqualTo<JSWasmCallParameters>, OpHash<JSWasmCallParameters>>(op)
}

pub unsafe fn print_js_wasm_call_parameters(os: *mut ostream, p: *const JSWasmCallParameters) -> *mut ostream {
    print_feedback_source(
        print_str(
            print_brief(
                print_str(
                    ostream::shl_i32(
                        print_str(
                            ostream::shl_void(os, JSWasmCallParameters::native_module(p) as *const rt::c_void),
                            c", ".as_ptr(),
                        ),
                        JSWasmCallParameters::function_index(p),
                    ),
                    c", ".as_ptr(),
                ),
                &Brief::new(SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(p)).deref().base.base),
            ),
            c", ".as_ptr(),
        ),
        JSWasmCallParameters::feedback(p),
    )
}

rt::forward!(*mut ostream as operator::OpShl<*const JSWasmCallParameters>: op_shl(os: Self, p: *const JSWasmCallParameters) -> Self = print_js_wasm_call_parameters);

pub unsafe fn hash_value_js_wasm_call_parameters(p: *const JSWasmCallParameters) -> usize {
    hash_combine_with_5_args(
        JSWasmCallParameters::native_module(p),
        &JSWasmCallParameters::function_index(p),
        &SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(p)).base.location(),
        &rt::zeroed!(FeedbackSourceHash).call(JSWasmCallParameters::feedback(p)),
        &JSWasmCallParameters::internal_function(p).base.location(),
    )
}

rt::forward!(*const JSWasmCallParameters as HashValueWithCreateArrayParameters: hash_value(p: Self) -> usize = hash_value_js_wasm_call_parameters);

pub unsafe fn eq_js_wasm_call_parameters(lhs: *const JSWasmCallParameters, rhs: *const JSWasmCallParameters) -> bool {
    JSWasmCallParameters::native_module(lhs) == JSWasmCallParameters::native_module(rhs)
        && JSWasmCallParameters::function_index(lhs) == JSWasmCallParameters::function_index(rhs)
        && SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(lhs)).base.location()
            == SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(rhs)).base.location()
        && feedback_source::eq(*JSWasmCallParameters::feedback(lhs), *JSWasmCallParameters::feedback(rhs))
        && JSWasmCallParameters::internal_function(lhs).base.location()
            == JSWasmCallParameters::internal_function(rhs).base.location()
}

impl JSWasmCallParameters {
    pub unsafe fn arity_without_implicit_args(this: *const Self) -> i32 {
        let module = NativeModule::module((*this).native_module);
        let sig = (*vector::index(&raw const (*module).functions, (*this).function_index as usize)).sig;
        FunctionSig::parameter_count_value_type(sig) as i32
    }

    pub unsafe fn input_count(this: *const Self) -> i32 {
        Self::arity_without_implicit_args(this).wrapping_add(JSCallOrConstructNode::EXTRA_INPUT_COUNT)
    }
}

impl JSWasmCallNode {
    pub unsafe fn type_for_wasm_return_kind(kind: ValueKind) -> Type {
        match kind {
            ValueKind::I32 => Type::signed32(),
            ValueKind::I64 => Type::signed_bigint64(),
            ValueKind::F32 | ValueKind::F64 => Type::number(),
            ValueKind::Ref | ValueKind::RefNull => Type::any(),
            _ => unreachable!(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache {
    pub to_length_operator: ToLengthOperator,
    pub to_name_operator: ToNameOperator,
    pub to_number_operator: ToNumberOperator,
    pub to_number_convert_bigint_operator: ToNumberConvertBigIntOperator,
    pub to_bigint_operator: ToBigIntOperator,
    pub to_bigint_convert_number_operator: ToBigIntConvertNumberOperator,
    pub to_numeric_operator: ToNumericOperator,
    pub to_string_operator: ToStringOperator,
    pub create_operator: CreateOperator,
    pub create_iter_result_object_operator: CreateIterResultObjectOperator,
    pub create_string_iterator_operator: CreateStringIteratorOperator,
    pub create_key_value_array_operator: CreateKeyValueArrayOperator,
    pub create_promise_operator: CreatePromiseOperator,
    pub create_typed_array_operator: CreateTypedArrayOperator,
    pub create_object_operator: CreateObjectOperator,
    pub create_string_wrapper_operator: CreateStringWrapperOperator,
    pub object_is_array_operator: ObjectIsArrayOperator,
    pub has_in_prototype_chain_operator: HasInPrototypeChainOperator,
    pub ordinary_has_instance_operator: OrdinaryHasInstanceOperator,
    pub for_in_enumerate_operator: ForInEnumerateOperator,
    pub async_function_await_operator: AsyncFunctionAwaitOperator,
    pub async_function_enter_operator: AsyncFunctionEnterOperator,
    pub async_function_reject_operator: AsyncFunctionRejectOperator,
    pub async_function_resolve_operator: AsyncFunctionResolveOperator,
    pub load_message_operator: LoadMessageOperator,
    pub store_message_operator: StoreMessageOperator,
    pub generator_restore_continuation_operator: GeneratorRestoreContinuationOperator,
    pub generator_restore_context_no_cell_operator: GeneratorRestoreContextNoCellOperator,
    pub generator_restore_input_or_debug_pos_operator: GeneratorRestoreInputOrDebugPosOperator,
    pub debugger_operator: DebuggerOperator,
    pub fulfill_promise_operator: FulfillPromiseOperator,
    pub perform_promise_then_operator: PerformPromiseThenOperator,
    pub promise_resolve_operator: PromiseResolveOperator,
    pub reject_promise_operator: RejectPromiseOperator,
    pub resolve_promise_operator: ResolvePromiseOperator,
    pub get_super_constructor_operator: GetSuperConstructorOperator,
    pub find_non_default_constructor_or_construct_operator: FindNonDefaultConstructorOrConstructOperator,
    pub parse_int_operator: ParseIntOperator,
    pub regexp_test_operator: RegExpTestOperator,
    pub to_object_explicit_operator: ToObjectOperator,
    pub to_object_for_in_or_with_operator: ToObjectOperator,
}

impl JSOperatorGlobalCache {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ToLengthOperator::construct(&raw mut (*this).to_length_operator);
        ToNameOperator::construct(&raw mut (*this).to_name_operator);
        ToNumberOperator::construct(&raw mut (*this).to_number_operator);
        ToNumberConvertBigIntOperator::construct(&raw mut (*this).to_number_convert_bigint_operator);
        ToBigIntOperator::construct(&raw mut (*this).to_bigint_operator);
        ToBigIntConvertNumberOperator::construct(&raw mut (*this).to_bigint_convert_number_operator);
        ToNumericOperator::construct(&raw mut (*this).to_numeric_operator);
        ToStringOperator::construct(&raw mut (*this).to_string_operator);
        CreateOperator::construct(&raw mut (*this).create_operator);
        CreateIterResultObjectOperator::construct(&raw mut (*this).create_iter_result_object_operator);
        CreateStringIteratorOperator::construct(&raw mut (*this).create_string_iterator_operator);
        CreateKeyValueArrayOperator::construct(&raw mut (*this).create_key_value_array_operator);
        CreatePromiseOperator::construct(&raw mut (*this).create_promise_operator);
        CreateTypedArrayOperator::construct(&raw mut (*this).create_typed_array_operator);
        CreateObjectOperator::construct(&raw mut (*this).create_object_operator);
        CreateStringWrapperOperator::construct(&raw mut (*this).create_string_wrapper_operator);
        ObjectIsArrayOperator::construct(&raw mut (*this).object_is_array_operator);
        HasInPrototypeChainOperator::construct(&raw mut (*this).has_in_prototype_chain_operator);
        OrdinaryHasInstanceOperator::construct(&raw mut (*this).ordinary_has_instance_operator);
        ForInEnumerateOperator::construct(&raw mut (*this).for_in_enumerate_operator);
        AsyncFunctionAwaitOperator::construct(&raw mut (*this).async_function_await_operator);
        AsyncFunctionEnterOperator::construct(&raw mut (*this).async_function_enter_operator);
        AsyncFunctionRejectOperator::construct(&raw mut (*this).async_function_reject_operator);
        AsyncFunctionResolveOperator::construct(&raw mut (*this).async_function_resolve_operator);
        LoadMessageOperator::construct(&raw mut (*this).load_message_operator);
        StoreMessageOperator::construct(&raw mut (*this).store_message_operator);
        GeneratorRestoreContinuationOperator::construct(&raw mut (*this).generator_restore_continuation_operator);
        GeneratorRestoreContextNoCellOperator::construct(&raw mut (*this).generator_restore_context_no_cell_operator);
        GeneratorRestoreInputOrDebugPosOperator::construct(
            &raw mut (*this).generator_restore_input_or_debug_pos_operator,
        );
        DebuggerOperator::construct(&raw mut (*this).debugger_operator);
        FulfillPromiseOperator::construct(&raw mut (*this).fulfill_promise_operator);
        PerformPromiseThenOperator::construct(&raw mut (*this).perform_promise_then_operator);
        PromiseResolveOperator::construct(&raw mut (*this).promise_resolve_operator);
        RejectPromiseOperator::construct(&raw mut (*this).reject_promise_operator);
        ResolvePromiseOperator::construct(&raw mut (*this).resolve_promise_operator);
        GetSuperConstructorOperator::construct(&raw mut (*this).get_super_constructor_operator);
        FindNonDefaultConstructorOrConstructOperator::construct(
            &raw mut (*this).find_non_default_constructor_or_construct_operator,
        );
        ParseIntOperator::construct(&raw mut (*this).parse_int_operator);
        RegExpTestOperator::construct(&raw mut (*this).regexp_test_operator);
        ToObjectOperator::construct(&raw mut (*this).to_object_explicit_operator, ToObjectMode::Explicit);
        ToObjectOperator::construct(&raw mut (*this).to_object_for_in_or_with_operator, ToObjectMode::ForInOrWith);
    }
}

rt::forward!(JSOperatorGlobalCache as Construct_2: construct(this: *mut Self) = Self::construct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionEnterOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionRejectOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionResolveOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateIterResultObjectOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateKeyValueArrayOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreatePromiseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateStringIteratorOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateStringWrapperOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateTypedArrayOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNonDefaultConstructorOrConstructOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumerateOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FulfillPromiseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreContextNoCellOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreContinuationOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreInputOrDebugPosOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetSuperConstructorOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasInPrototypeChainOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadMessageOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIsArrayOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryHasInstanceOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseIntOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformPromiseThenOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseResolveOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RejectPromiseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvePromiseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreMessageOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntConvertNumberOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToLengthOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberConvertBigIntOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringOperator {
    pub base: Operator,
}

impl AsyncFunctionAwaitOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSAsyncFunctionAwait as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoDeopt),
            c"JSAsyncFunctionAwait".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoDeopt,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoDeopt,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoDeopt,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoDeopt,
            )),
        );
        (*this).base.vptr = rt::table!(ASYNC_FUNCTION_AWAIT_OPERATOR_VTABLE);
    }
}

impl AsyncFunctionEnterOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSAsyncFunctionEnter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSAsyncFunctionEnter".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(ASYNC_FUNCTION_ENTER_OPERATOR_VTABLE);
    }
}

impl AsyncFunctionRejectOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSAsyncFunctionReject as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSAsyncFunctionReject".as_ptr(),
            2,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        (*this).base.vptr = rt::table!(ASYNC_FUNCTION_REJECT_OPERATOR_VTABLE);
    }
}

impl AsyncFunctionResolveOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSAsyncFunctionResolve as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSAsyncFunctionResolve".as_ptr(),
            2,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        (*this).base.vptr = rt::table!(ASYNC_FUNCTION_RESOLVE_OPERATOR_VTABLE);
    }
}

impl CreateIterResultObjectOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSCreateIterResultObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateIterResultObject".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
        );
        (*this).base.vptr = rt::table!(CREATE_ITER_RESULT_OBJECT_OPERATOR_VTABLE);
    }
}

impl CreateKeyValueArrayOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSCreateKeyValueArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateKeyValueArray".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
        );
        (*this).base.vptr = rt::table!(CREATE_KEY_VALUE_ARRAY_OPERATOR_VTABLE);
    }
}

impl CreateObjectOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSCreateObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSCreateObject".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(CREATE_OBJECT_OPERATOR_VTABLE);
    }
}

impl CreateOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSCreate as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSCreate".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(CREATE_OPERATOR_VTABLE);
    }
}

impl CreatePromiseOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSCreatePromise as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreatePromise".as_ptr(),
            0,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
        );
        (*this).base.vptr = rt::table!(CREATE_PROMISE_OPERATOR_VTABLE);
    }
}

impl CreateStringIteratorOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSCreateStringIterator as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateStringIterator".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
        );
        (*this).base.vptr = rt::table!(CREATE_STRING_ITERATOR_OPERATOR_VTABLE);
    }
}

impl CreateStringWrapperOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSCreateStringWrapper as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateStringWrapper".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::Eliminatable,
            )),
        );
        (*this).base.vptr = rt::table!(CREATE_STRING_WRAPPER_OPERATOR_VTABLE);
    }
}

impl CreateTypedArrayOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSCreateTypedArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSCreateTypedArray".as_ptr(),
            5,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(CREATE_TYPED_ARRAY_OPERATOR_VTABLE);
    }
}

impl DebuggerOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSDebugger as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSDebugger".as_ptr(),
            0,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            0,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(DEBUGGER_OPERATOR_VTABLE);
    }
}

impl FindNonDefaultConstructorOrConstructOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSFindNonDefaultConstructorOrConstruct".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(FIND_NON_DEFAULT_CONSTRUCTOR_OR_CONSTRUCT_OPERATOR_VTABLE);
    }
}

impl ForInEnumerateOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSForInEnumerate as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSForInEnumerate".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(FOR_IN_ENUMERATE_OPERATOR_VTABLE);
    }
}

impl FulfillPromiseOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSFulfillPromise as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSFulfillPromise".as_ptr(),
            2,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        (*this).base.vptr = rt::table!(FULFILL_PROMISE_OPERATOR_VTABLE);
    }
}

impl GeneratorRestoreContextNoCellOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSGeneratorRestoreContextNoCell as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            c"JSGeneratorRestoreContextNoCell".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
        );
        (*this).base.vptr = rt::table!(GENERATOR_RESTORE_CONTEXT_NO_CELL_OPERATOR_VTABLE);
    }
}

impl GeneratorRestoreContinuationOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSGeneratorRestoreContinuation as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            c"JSGeneratorRestoreContinuation".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
        );
        (*this).base.vptr = rt::table!(GENERATOR_RESTORE_CONTINUATION_OPERATOR_VTABLE);
    }
}

impl GeneratorRestoreInputOrDebugPosOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            c"JSGeneratorRestoreInputOrDebugPos".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoThrow,
            )),
        );
        (*this).base.vptr = rt::table!(GENERATOR_RESTORE_INPUT_OR_DEBUG_POS_OPERATOR_VTABLE);
    }
}

impl GetSuperConstructorOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSGetSuperConstructor as u16,
            bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow),
            c"JSGetSuperConstructor".as_ptr(),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow)),
        );
        (*this).base.vptr = rt::table!(GET_SUPER_CONSTRUCTOR_OPERATOR_VTABLE);
    }
}

impl HasInPrototypeChainOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSHasInPrototypeChain as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSHasInPrototypeChain".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(HAS_IN_PROTOTYPE_CHAIN_OPERATOR_VTABLE);
    }
}

impl LoadMessageOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSLoadMessage as u16,
            bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite),
            c"JSLoadMessage".as_ptr(),
            0,
            Operator::zero_if_pure(bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite)),
        );
        (*this).base.vptr = rt::table!(LOAD_MESSAGE_OPERATOR_VTABLE);
    }
}

impl ObjectIsArrayOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSObjectIsArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSObjectIsArray".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(OBJECT_IS_ARRAY_OPERATOR_VTABLE);
    }
}

impl OrdinaryHasInstanceOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSOrdinaryHasInstance as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSOrdinaryHasInstance".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(ORDINARY_HAS_INSTANCE_OPERATOR_VTABLE);
    }
}

impl ParseIntOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSParseInt as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSParseInt".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(PARSE_INT_OPERATOR_VTABLE);
    }
}

impl PerformPromiseThenOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSPerformPromiseThen as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSPerformPromiseThen".as_ptr(),
            4,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        (*this).base.vptr = rt::table!(PERFORM_PROMISE_THEN_OPERATOR_VTABLE);
    }
}

impl PromiseResolveOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSPromiseResolve as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSPromiseResolve".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(PROMISE_RESOLVE_OPERATOR_VTABLE);
    }
}

impl RegExpTestOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSRegExpTest as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSRegExpTest".as_ptr(),
            2,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(REGEXP_TEST_OPERATOR_VTABLE);
    }
}

impl RejectPromiseOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSRejectPromise as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSRejectPromise".as_ptr(),
            3,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        (*this).base.vptr = rt::table!(REJECT_PROMISE_OPERATOR_VTABLE);
    }
}

impl ResolvePromiseOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSResolvePromise as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSResolvePromise".as_ptr(),
            2,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        (*this).base.vptr = rt::table!(RESOLVE_PROMISE_OPERATOR_VTABLE);
    }
}

impl StoreMessageOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSStoreMessage as u16,
            bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow),
            c"JSStoreMessage".as_ptr(),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow)),
            0,
            Operator::zero_if_pure(bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow)),
        );
        (*this).base.vptr = rt::table!(STORE_MESSAGE_OPERATOR_VTABLE);
    }
}

impl ToBigIntConvertNumberOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSToBigIntConvertNumber as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToBigIntConvertNumber".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(TO_BIGINT_CONVERT_NUMBER_OPERATOR_VTABLE);
    }
}

impl ToBigIntOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSToBigInt as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToBigInt".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(TO_BIGINT_OPERATOR_VTABLE);
    }
}

impl ToLengthOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSToLength as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToLength".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(TO_LENGTH_OPERATOR_VTABLE);
    }
}

impl ToNameOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSToName as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToName".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(TO_NAME_OPERATOR_VTABLE);
    }
}

impl ToNumberConvertBigIntOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSToNumberConvertBigInt as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToNumberConvertBigInt".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(TO_NUMBER_CONVERT_BIGINT_OPERATOR_VTABLE);
    }
}

impl ToNumberOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSToNumber as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToNumber".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(TO_NUMBER_OPERATOR_VTABLE);
    }
}

impl ToNumericOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSToNumeric as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToNumeric".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(TO_NUMERIC_OPERATOR_VTABLE);
    }
}

impl ToStringOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Operator::construct(
            this as *mut Operator,
            IrOpcodeValue::JSToString as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToString".as_ptr(),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_eliminatable(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            1,
            Operator::zero_if_pure(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
            Operator::zero_if_no_throw(<Flags<OperatorProperty, u8>>::from_flag_operator_property(
                OperatorProperty::NoProperties,
            )),
        );
        (*this).base.vptr = rt::table!(TO_STRING_OPERATOR_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitOperatorVtable {
    pub destroy: unsafe fn(*mut AsyncFunctionAwaitOperator),
    pub delete: unsafe fn(*mut AsyncFunctionAwaitOperator),
    pub equals: unsafe fn(*const AsyncFunctionAwaitOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const AsyncFunctionAwaitOperator) -> usize,
    pub print_to_impl: unsafe fn(*const AsyncFunctionAwaitOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionEnterOperatorVtable {
    pub destroy: unsafe fn(*mut AsyncFunctionEnterOperator),
    pub delete: unsafe fn(*mut AsyncFunctionEnterOperator),
    pub equals: unsafe fn(*const AsyncFunctionEnterOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const AsyncFunctionEnterOperator) -> usize,
    pub print_to_impl: unsafe fn(*const AsyncFunctionEnterOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionRejectOperatorVtable {
    pub destroy: unsafe fn(*mut AsyncFunctionRejectOperator),
    pub delete: unsafe fn(*mut AsyncFunctionRejectOperator),
    pub equals: unsafe fn(*const AsyncFunctionRejectOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const AsyncFunctionRejectOperator) -> usize,
    pub print_to_impl: unsafe fn(*const AsyncFunctionRejectOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionResolveOperatorVtable {
    pub destroy: unsafe fn(*mut AsyncFunctionResolveOperator),
    pub delete: unsafe fn(*mut AsyncFunctionResolveOperator),
    pub equals: unsafe fn(*const AsyncFunctionResolveOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const AsyncFunctionResolveOperator) -> usize,
    pub print_to_impl: unsafe fn(*const AsyncFunctionResolveOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateIterResultObjectOperatorVtable {
    pub destroy: unsafe fn(*mut CreateIterResultObjectOperator),
    pub delete: unsafe fn(*mut CreateIterResultObjectOperator),
    pub equals: unsafe fn(*const CreateIterResultObjectOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CreateIterResultObjectOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CreateIterResultObjectOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateKeyValueArrayOperatorVtable {
    pub destroy: unsafe fn(*mut CreateKeyValueArrayOperator),
    pub delete: unsafe fn(*mut CreateKeyValueArrayOperator),
    pub equals: unsafe fn(*const CreateKeyValueArrayOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CreateKeyValueArrayOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CreateKeyValueArrayOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectOperatorVtable {
    pub destroy: unsafe fn(*mut CreateObjectOperator),
    pub delete: unsafe fn(*mut CreateObjectOperator),
    pub equals: unsafe fn(*const CreateObjectOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CreateObjectOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CreateObjectOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateOperatorVtable {
    pub destroy: unsafe fn(*mut CreateOperator),
    pub delete: unsafe fn(*mut CreateOperator),
    pub equals: unsafe fn(*const CreateOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CreateOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CreateOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreatePromiseOperatorVtable {
    pub destroy: unsafe fn(*mut CreatePromiseOperator),
    pub delete: unsafe fn(*mut CreatePromiseOperator),
    pub equals: unsafe fn(*const CreatePromiseOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CreatePromiseOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CreatePromiseOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateStringIteratorOperatorVtable {
    pub destroy: unsafe fn(*mut CreateStringIteratorOperator),
    pub delete: unsafe fn(*mut CreateStringIteratorOperator),
    pub equals: unsafe fn(*const CreateStringIteratorOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CreateStringIteratorOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CreateStringIteratorOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateStringWrapperOperatorVtable {
    pub destroy: unsafe fn(*mut CreateStringWrapperOperator),
    pub delete: unsafe fn(*mut CreateStringWrapperOperator),
    pub equals: unsafe fn(*const CreateStringWrapperOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CreateStringWrapperOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CreateStringWrapperOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateTypedArrayOperatorVtable {
    pub destroy: unsafe fn(*mut CreateTypedArrayOperator),
    pub delete: unsafe fn(*mut CreateTypedArrayOperator),
    pub equals: unsafe fn(*const CreateTypedArrayOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const CreateTypedArrayOperator) -> usize,
    pub print_to_impl: unsafe fn(*const CreateTypedArrayOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerOperatorVtable {
    pub destroy: unsafe fn(*mut DebuggerOperator),
    pub delete: unsafe fn(*mut DebuggerOperator),
    pub equals: unsafe fn(*const DebuggerOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const DebuggerOperator) -> usize,
    pub print_to_impl: unsafe fn(*const DebuggerOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNonDefaultConstructorOrConstructOperatorVtable {
    pub destroy: unsafe fn(*mut FindNonDefaultConstructorOrConstructOperator),
    pub delete: unsafe fn(*mut FindNonDefaultConstructorOrConstructOperator),
    pub equals: unsafe fn(*const FindNonDefaultConstructorOrConstructOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const FindNonDefaultConstructorOrConstructOperator) -> usize,
    pub print_to_impl: unsafe fn(*const FindNonDefaultConstructorOrConstructOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumerateOperatorVtable {
    pub destroy: unsafe fn(*mut ForInEnumerateOperator),
    pub delete: unsafe fn(*mut ForInEnumerateOperator),
    pub equals: unsafe fn(*const ForInEnumerateOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ForInEnumerateOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ForInEnumerateOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FulfillPromiseOperatorVtable {
    pub destroy: unsafe fn(*mut FulfillPromiseOperator),
    pub delete: unsafe fn(*mut FulfillPromiseOperator),
    pub equals: unsafe fn(*const FulfillPromiseOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const FulfillPromiseOperator) -> usize,
    pub print_to_impl: unsafe fn(*const FulfillPromiseOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreContextNoCellOperatorVtable {
    pub destroy: unsafe fn(*mut GeneratorRestoreContextNoCellOperator),
    pub delete: unsafe fn(*mut GeneratorRestoreContextNoCellOperator),
    pub equals: unsafe fn(*const GeneratorRestoreContextNoCellOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const GeneratorRestoreContextNoCellOperator) -> usize,
    pub print_to_impl: unsafe fn(*const GeneratorRestoreContextNoCellOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreContinuationOperatorVtable {
    pub destroy: unsafe fn(*mut GeneratorRestoreContinuationOperator),
    pub delete: unsafe fn(*mut GeneratorRestoreContinuationOperator),
    pub equals: unsafe fn(*const GeneratorRestoreContinuationOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const GeneratorRestoreContinuationOperator) -> usize,
    pub print_to_impl: unsafe fn(*const GeneratorRestoreContinuationOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreInputOrDebugPosOperatorVtable {
    pub destroy: unsafe fn(*mut GeneratorRestoreInputOrDebugPosOperator),
    pub delete: unsafe fn(*mut GeneratorRestoreInputOrDebugPosOperator),
    pub equals: unsafe fn(*const GeneratorRestoreInputOrDebugPosOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const GeneratorRestoreInputOrDebugPosOperator) -> usize,
    pub print_to_impl: unsafe fn(*const GeneratorRestoreInputOrDebugPosOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetSuperConstructorOperatorVtable {
    pub destroy: unsafe fn(*mut GetSuperConstructorOperator),
    pub delete: unsafe fn(*mut GetSuperConstructorOperator),
    pub equals: unsafe fn(*const GetSuperConstructorOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const GetSuperConstructorOperator) -> usize,
    pub print_to_impl: unsafe fn(*const GetSuperConstructorOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasInPrototypeChainOperatorVtable {
    pub destroy: unsafe fn(*mut HasInPrototypeChainOperator),
    pub delete: unsafe fn(*mut HasInPrototypeChainOperator),
    pub equals: unsafe fn(*const HasInPrototypeChainOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const HasInPrototypeChainOperator) -> usize,
    pub print_to_impl: unsafe fn(*const HasInPrototypeChainOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadMessageOperatorVtable {
    pub destroy: unsafe fn(*mut LoadMessageOperator),
    pub delete: unsafe fn(*mut LoadMessageOperator),
    pub equals: unsafe fn(*const LoadMessageOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const LoadMessageOperator) -> usize,
    pub print_to_impl: unsafe fn(*const LoadMessageOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIsArrayOperatorVtable {
    pub destroy: unsafe fn(*mut ObjectIsArrayOperator),
    pub delete: unsafe fn(*mut ObjectIsArrayOperator),
    pub equals: unsafe fn(*const ObjectIsArrayOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ObjectIsArrayOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ObjectIsArrayOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryHasInstanceOperatorVtable {
    pub destroy: unsafe fn(*mut OrdinaryHasInstanceOperator),
    pub delete: unsafe fn(*mut OrdinaryHasInstanceOperator),
    pub equals: unsafe fn(*const OrdinaryHasInstanceOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const OrdinaryHasInstanceOperator) -> usize,
    pub print_to_impl: unsafe fn(*const OrdinaryHasInstanceOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseIntOperatorVtable {
    pub destroy: unsafe fn(*mut ParseIntOperator),
    pub delete: unsafe fn(*mut ParseIntOperator),
    pub equals: unsafe fn(*const ParseIntOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ParseIntOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ParseIntOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformPromiseThenOperatorVtable {
    pub destroy: unsafe fn(*mut PerformPromiseThenOperator),
    pub delete: unsafe fn(*mut PerformPromiseThenOperator),
    pub equals: unsafe fn(*const PerformPromiseThenOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const PerformPromiseThenOperator) -> usize,
    pub print_to_impl: unsafe fn(*const PerformPromiseThenOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseResolveOperatorVtable {
    pub destroy: unsafe fn(*mut PromiseResolveOperator),
    pub delete: unsafe fn(*mut PromiseResolveOperator),
    pub equals: unsafe fn(*const PromiseResolveOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const PromiseResolveOperator) -> usize,
    pub print_to_impl: unsafe fn(*const PromiseResolveOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestOperatorVtable {
    pub destroy: unsafe fn(*mut RegExpTestOperator),
    pub delete: unsafe fn(*mut RegExpTestOperator),
    pub equals: unsafe fn(*const RegExpTestOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const RegExpTestOperator) -> usize,
    pub print_to_impl: unsafe fn(*const RegExpTestOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RejectPromiseOperatorVtable {
    pub destroy: unsafe fn(*mut RejectPromiseOperator),
    pub delete: unsafe fn(*mut RejectPromiseOperator),
    pub equals: unsafe fn(*const RejectPromiseOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const RejectPromiseOperator) -> usize,
    pub print_to_impl: unsafe fn(*const RejectPromiseOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvePromiseOperatorVtable {
    pub destroy: unsafe fn(*mut ResolvePromiseOperator),
    pub delete: unsafe fn(*mut ResolvePromiseOperator),
    pub equals: unsafe fn(*const ResolvePromiseOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ResolvePromiseOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ResolvePromiseOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreMessageOperatorVtable {
    pub destroy: unsafe fn(*mut StoreMessageOperator),
    pub delete: unsafe fn(*mut StoreMessageOperator),
    pub equals: unsafe fn(*const StoreMessageOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const StoreMessageOperator) -> usize,
    pub print_to_impl: unsafe fn(*const StoreMessageOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntConvertNumberOperatorVtable {
    pub destroy: unsafe fn(*mut ToBigIntConvertNumberOperator),
    pub delete: unsafe fn(*mut ToBigIntConvertNumberOperator),
    pub equals: unsafe fn(*const ToBigIntConvertNumberOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToBigIntConvertNumberOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToBigIntConvertNumberOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntOperatorVtable {
    pub destroy: unsafe fn(*mut ToBigIntOperator),
    pub delete: unsafe fn(*mut ToBigIntOperator),
    pub equals: unsafe fn(*const ToBigIntOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToBigIntOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToBigIntOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToLengthOperatorVtable {
    pub destroy: unsafe fn(*mut ToLengthOperator),
    pub delete: unsafe fn(*mut ToLengthOperator),
    pub equals: unsafe fn(*const ToLengthOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToLengthOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToLengthOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameOperatorVtable {
    pub destroy: unsafe fn(*mut ToNameOperator),
    pub delete: unsafe fn(*mut ToNameOperator),
    pub equals: unsafe fn(*const ToNameOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToNameOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToNameOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberConvertBigIntOperatorVtable {
    pub destroy: unsafe fn(*mut ToNumberConvertBigIntOperator),
    pub delete: unsafe fn(*mut ToNumberConvertBigIntOperator),
    pub equals: unsafe fn(*const ToNumberConvertBigIntOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToNumberConvertBigIntOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToNumberConvertBigIntOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberOperatorVtable {
    pub destroy: unsafe fn(*mut ToNumberOperator),
    pub delete: unsafe fn(*mut ToNumberOperator),
    pub equals: unsafe fn(*const ToNumberOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToNumberOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToNumberOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericOperatorVtable {
    pub destroy: unsafe fn(*mut ToNumericOperator),
    pub delete: unsafe fn(*mut ToNumericOperator),
    pub equals: unsafe fn(*const ToNumericOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToNumericOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToNumericOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringOperatorVtable {
    pub destroy: unsafe fn(*mut ToStringOperator),
    pub delete: unsafe fn(*mut ToStringOperator),
    pub equals: unsafe fn(*const ToStringOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToStringOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToStringOperator, *mut ostream, i32),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectOperator {
    pub base: Operator1<ToObjectMode>,
}

impl ToObjectOperator {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mode: ToObjectMode) {
        <Operator1<ToObjectMode>>::construct_to_object_mode(
            this as *mut Operator1<ToObjectMode>,
            IrOpcodeValue::JSToObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"JSToObject".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            mode,
        );
        (*this).base.base.vptr = rt::table!(TO_OBJECT_OPERATOR_VTABLE);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToObjectOperatorVtable {
    pub destroy: unsafe fn(*mut ToObjectOperator),
    pub delete: unsafe fn(*mut ToObjectOperator),
    pub equals: unsafe fn(*const ToObjectOperator, *const Operator) -> bool,
    pub hash_code: unsafe fn(*const ToObjectOperator) -> usize,
    pub print_to_impl: unsafe fn(*const ToObjectOperator, *mut ostream, i32),
    pub print_parameter: unsafe fn(*const ToObjectOperator, *mut ostream, i32),
}

impl AsyncFunctionAwaitOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl AsyncFunctionEnterOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl AsyncFunctionRejectOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl AsyncFunctionResolveOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl CreateIterResultObjectOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl CreateKeyValueArrayOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl CreateObjectOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl CreateOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl CreatePromiseOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl CreateStringIteratorOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl CreateStringWrapperOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl CreateTypedArrayOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl DebuggerOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl FindNonDefaultConstructorOrConstructOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ForInEnumerateOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl FulfillPromiseOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl GeneratorRestoreContextNoCellOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl GeneratorRestoreContinuationOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl GeneratorRestoreInputOrDebugPosOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl GetSuperConstructorOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl HasInPrototypeChainOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl LoadMessageOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ObjectIsArrayOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl OrdinaryHasInstanceOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ParseIntOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl PerformPromiseThenOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl PromiseResolveOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl RegExpTestOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl RejectPromiseOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ResolvePromiseOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl StoreMessageOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ToBigIntConvertNumberOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ToBigIntOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ToLengthOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ToNameOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ToNumberConvertBigIntOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ToNumberOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ToNumericOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

impl ToStringOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Operator::destroy(this as *mut Operator); }
}

pub static ASYNC_FUNCTION_AWAIT_OPERATOR_VTABLE: rt::Const<(rt::VTable<AsyncFunctionAwaitOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncFunctionAwaitOperatorVtable {
            destroy: AsyncFunctionAwaitOperator::destroy,
            delete: |p0| unsafe {
                AsyncFunctionAwaitOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<AsyncFunctionAwaitOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static ASYNC_FUNCTION_ENTER_OPERATOR_VTABLE: rt::Const<(rt::VTable<AsyncFunctionEnterOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncFunctionEnterOperatorVtable {
            destroy: AsyncFunctionEnterOperator::destroy,
            delete: |p0| unsafe {
                AsyncFunctionEnterOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<AsyncFunctionEnterOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static ASYNC_FUNCTION_REJECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<AsyncFunctionRejectOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncFunctionRejectOperatorVtable {
            destroy: AsyncFunctionRejectOperator::destroy,
            delete: |p0| unsafe {
                AsyncFunctionRejectOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<AsyncFunctionRejectOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static ASYNC_FUNCTION_RESOLVE_OPERATOR_VTABLE: rt::Const<(rt::VTable<AsyncFunctionResolveOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncFunctionResolveOperatorVtable {
            destroy: AsyncFunctionResolveOperator::destroy,
            delete: |p0| unsafe {
                AsyncFunctionResolveOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<AsyncFunctionResolveOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_ITER_RESULT_OBJECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateIterResultObjectOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateIterResultObjectOperatorVtable {
            destroy: CreateIterResultObjectOperator::destroy,
            delete: |p0| unsafe {
                CreateIterResultObjectOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreateIterResultObjectOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_KEY_VALUE_ARRAY_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateKeyValueArrayOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateKeyValueArrayOperatorVtable {
            destroy: CreateKeyValueArrayOperator::destroy,
            delete: |p0| unsafe {
                CreateKeyValueArrayOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreateKeyValueArrayOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_OBJECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateObjectOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateObjectOperatorVtable {
            destroy: CreateObjectOperator::destroy,
            delete: |p0| unsafe {
                CreateObjectOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreateObjectOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CreateOperatorVtable {
        destroy: CreateOperator::destroy,
        delete: |p0| unsafe {
            CreateOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreateOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static CREATE_PROMISE_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreatePromiseOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreatePromiseOperatorVtable {
            destroy: CreatePromiseOperator::destroy,
            delete: |p0| unsafe {
                CreatePromiseOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreatePromiseOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_STRING_ITERATOR_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateStringIteratorOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateStringIteratorOperatorVtable {
            destroy: CreateStringIteratorOperator::destroy,
            delete: |p0| unsafe {
                CreateStringIteratorOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreateStringIteratorOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_STRING_WRAPPER_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateStringWrapperOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateStringWrapperOperatorVtable {
            destroy: CreateStringWrapperOperator::destroy,
            delete: |p0| unsafe {
                CreateStringWrapperOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreateStringWrapperOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_TYPED_ARRAY_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateTypedArrayOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateTypedArrayOperatorVtable {
            destroy: CreateTypedArrayOperator::destroy,
            delete: |p0| unsafe {
                CreateTypedArrayOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<CreateTypedArrayOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static DEBUGGER_OPERATOR_VTABLE: rt::Const<(rt::VTable<DebuggerOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebuggerOperatorVtable {
        destroy: DebuggerOperator::destroy,
        delete: |p0| unsafe {
            DebuggerOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<DebuggerOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static FIND_NON_DEFAULT_CONSTRUCTOR_OR_CONSTRUCT_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<FindNonDefaultConstructorOrConstructOperatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FindNonDefaultConstructorOrConstructOperatorVtable {
        destroy: FindNonDefaultConstructorOrConstructOperator::destroy,
        delete: |p0| unsafe {
            FindNonDefaultConstructorOrConstructOperator::destroy(p0);
            ZoneObject::operator_delete(
                p0 as *mut rt::c_void,
                size_of::<FindNonDefaultConstructorOrConstructOperator>(),
            );
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static FOR_IN_ENUMERATE_OPERATOR_VTABLE: rt::Const<(rt::VTable<ForInEnumerateOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ForInEnumerateOperatorVtable {
            destroy: ForInEnumerateOperator::destroy,
            delete: |p0| unsafe {
                ForInEnumerateOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ForInEnumerateOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static FULFILL_PROMISE_OPERATOR_VTABLE: rt::Const<(rt::VTable<FulfillPromiseOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FulfillPromiseOperatorVtable {
            destroy: FulfillPromiseOperator::destroy,
            delete: |p0| unsafe {
                FulfillPromiseOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<FulfillPromiseOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static GENERATOR_RESTORE_CONTEXT_NO_CELL_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<GeneratorRestoreContextNoCellOperatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GeneratorRestoreContextNoCellOperatorVtable {
        destroy: GeneratorRestoreContextNoCellOperator::destroy,
        delete: |p0| unsafe {
            GeneratorRestoreContextNoCellOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<GeneratorRestoreContextNoCellOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static GENERATOR_RESTORE_CONTINUATION_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<GeneratorRestoreContinuationOperatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GeneratorRestoreContinuationOperatorVtable {
        destroy: GeneratorRestoreContinuationOperator::destroy,
        delete: |p0| unsafe {
            GeneratorRestoreContinuationOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<GeneratorRestoreContinuationOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static GENERATOR_RESTORE_INPUT_OR_DEBUG_POS_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<GeneratorRestoreInputOrDebugPosOperatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GeneratorRestoreInputOrDebugPosOperatorVtable {
        destroy: GeneratorRestoreInputOrDebugPosOperator::destroy,
        delete: |p0| unsafe {
            GeneratorRestoreInputOrDebugPosOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<GeneratorRestoreInputOrDebugPosOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static GET_SUPER_CONSTRUCTOR_OPERATOR_VTABLE: rt::Const<(rt::VTable<GetSuperConstructorOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GetSuperConstructorOperatorVtable {
            destroy: GetSuperConstructorOperator::destroy,
            delete: |p0| unsafe {
                GetSuperConstructorOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<GetSuperConstructorOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static HAS_IN_PROTOTYPE_CHAIN_OPERATOR_VTABLE: rt::Const<(rt::VTable<HasInPrototypeChainOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HasInPrototypeChainOperatorVtable {
            destroy: HasInPrototypeChainOperator::destroy,
            delete: |p0| unsafe {
                HasInPrototypeChainOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<HasInPrototypeChainOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static LOAD_MESSAGE_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoadMessageOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoadMessageOperatorVtable {
            destroy: LoadMessageOperator::destroy,
            delete: |p0| unsafe {
                LoadMessageOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<LoadMessageOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static OBJECT_IS_ARRAY_OPERATOR_VTABLE: rt::Const<(rt::VTable<ObjectIsArrayOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectIsArrayOperatorVtable {
            destroy: ObjectIsArrayOperator::destroy,
            delete: |p0| unsafe {
                ObjectIsArrayOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ObjectIsArrayOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static ORDINARY_HAS_INSTANCE_OPERATOR_VTABLE: rt::Const<(rt::VTable<OrdinaryHasInstanceOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OrdinaryHasInstanceOperatorVtable {
            destroy: OrdinaryHasInstanceOperator::destroy,
            delete: |p0| unsafe {
                OrdinaryHasInstanceOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<OrdinaryHasInstanceOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARSE_INT_OPERATOR_VTABLE: rt::Const<(rt::VTable<ParseIntOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseIntOperatorVtable {
        destroy: ParseIntOperator::destroy,
        delete: |p0| unsafe {
            ParseIntOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ParseIntOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PERFORM_PROMISE_THEN_OPERATOR_VTABLE: rt::Const<(rt::VTable<PerformPromiseThenOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PerformPromiseThenOperatorVtable {
            destroy: PerformPromiseThenOperator::destroy,
            delete: |p0| unsafe {
                PerformPromiseThenOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<PerformPromiseThenOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PROMISE_RESOLVE_OPERATOR_VTABLE: rt::Const<(rt::VTable<PromiseResolveOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PromiseResolveOperatorVtable {
            destroy: PromiseResolveOperator::destroy,
            delete: |p0| unsafe {
                PromiseResolveOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<PromiseResolveOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static REGEXP_TEST_OPERATOR_VTABLE: rt::Const<(rt::VTable<RegExpTestOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestOperatorVtable {
            destroy: RegExpTestOperator::destroy,
            delete: |p0| unsafe {
                RegExpTestOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<RegExpTestOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static REJECT_PROMISE_OPERATOR_VTABLE: rt::Const<(rt::VTable<RejectPromiseOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RejectPromiseOperatorVtable {
            destroy: RejectPromiseOperator::destroy,
            delete: |p0| unsafe {
                RejectPromiseOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<RejectPromiseOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static RESOLVE_PROMISE_OPERATOR_VTABLE: rt::Const<(rt::VTable<ResolvePromiseOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ResolvePromiseOperatorVtable {
            destroy: ResolvePromiseOperator::destroy,
            delete: |p0| unsafe {
                ResolvePromiseOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ResolvePromiseOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STORE_MESSAGE_OPERATOR_VTABLE: rt::Const<(rt::VTable<StoreMessageOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StoreMessageOperatorVtable {
            destroy: StoreMessageOperator::destroy,
            delete: |p0| unsafe {
                StoreMessageOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<StoreMessageOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static TO_BIGINT_CONVERT_NUMBER_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToBigIntConvertNumberOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ToBigIntConvertNumberOperatorVtable {
            destroy: ToBigIntConvertNumberOperator::destroy,
            delete: |p0| unsafe {
                ToBigIntConvertNumberOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToBigIntConvertNumberOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static TO_BIGINT_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToBigIntOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToBigIntOperatorVtable {
        destroy: ToBigIntOperator::destroy,
        delete: |p0| unsafe {
            ToBigIntOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToBigIntOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TO_LENGTH_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToLengthOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToLengthOperatorVtable {
        destroy: ToLengthOperator::destroy,
        delete: |p0| unsafe {
            ToLengthOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToLengthOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TO_NAME_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToNameOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToNameOperatorVtable {
        destroy: ToNameOperator::destroy,
        delete: |p0| unsafe {
            ToNameOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToNameOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TO_NUMBER_CONVERT_BIGINT_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToNumberConvertBigIntOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ToNumberConvertBigIntOperatorVtable {
            destroy: ToNumberConvertBigIntOperator::destroy,
            delete: |p0| unsafe {
                ToNumberConvertBigIntOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToNumberConvertBigIntOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static TO_NUMBER_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToNumberOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToNumberOperatorVtable {
        destroy: ToNumberOperator::destroy,
        delete: |p0| unsafe {
            ToNumberOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToNumberOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TO_NUMERIC_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToNumericOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ToNumericOperatorVtable {
            destroy: ToNumericOperator::destroy,
            delete: |p0| unsafe {
                ToNumericOperator::destroy(p0);
                ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToNumericOperator>());
            },
            equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
            hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
            print_to_impl: |p0, p1, p2| unsafe {
                Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static TO_STRING_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToStringOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToStringOperatorVtable {
        destroy: ToStringOperator::destroy,
        delete: |p0| unsafe {
            ToStringOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToStringOperator>());
        },
        equals: |p0, p1| unsafe { Operator::equals(p0 as *const Operator, p1) },
        hash_code: |p0| unsafe { Operator::hash_code(p0 as *const Operator) },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator::print_to_impl(p0 as *const Operator, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

impl ToObjectOperator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <Operator1<ToObjectMode>>::destroy_to_object_mode(this as *mut Operator1<ToObjectMode>);
    }
}

pub static TO_OBJECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToObjectOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToObjectOperatorVtable {
        destroy: ToObjectOperator::destroy,
        delete: |p0| unsafe {
            ToObjectOperator::destroy(p0);
            ZoneObject::operator_delete(p0 as *mut rt::c_void, size_of::<ToObjectOperator>());
        },
        equals: |p0, p1| unsafe {
            <Operator1<ToObjectMode>>::equals_to_object_mode(p0 as *const Operator1<ToObjectMode>, p1)
        },
        hash_code: |p0| unsafe {
            <Operator1<ToObjectMode>>::hash_code_to_object_mode(p0 as *const Operator1<ToObjectMode>)
        },
        print_to_impl: |p0, p1, p2| unsafe {
            Operator1::print_to_impl(p0 as *const Operator1<ToObjectMode>, p1, PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Operator1::print_parameter(p0 as *const Operator1<ToObjectMode>, p1, PrintVerbosity::from_raw(p2))
        },
    },
},));

pub unsafe fn get_js_operator_global_cache() -> *mut JSOperatorGlobalCache {
    if GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD.begin() {
        LeakyObject::<JSOperatorGlobalCache>::construct(GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT.p());
        GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD.end();
    }
    LeakyObject::<JSOperatorGlobalCache>::get(GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT.p())
}

pub static GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT: rt::Global<LeakyObject<JSOperatorGlobalCache>> = rt::Global::zeroed();

pub static GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl JSOperatorBuilder {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).cache = get_js_operator_global_cache();
        (*this).zone = zone;
    }
}

rt::forward!(JSOperatorBuilder as ConstructWithZone: construct(this: *mut Self, zone: *mut Zone) = Self::construct);

impl JSOperatorBuilder {
    pub unsafe fn async_function_await(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).async_function_await_operator as *const Operator
    }

    pub unsafe fn async_function_enter(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).async_function_enter_operator as *const Operator
    }

    pub unsafe fn async_function_reject(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).async_function_reject_operator as *const Operator
    }

    pub unsafe fn async_function_resolve(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).async_function_resolve_operator as *const Operator
    }

    pub unsafe fn create(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).create_operator as *const Operator
    }

    pub unsafe fn create_iter_result_object(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).create_iter_result_object_operator as *const Operator
    }

    pub unsafe fn create_key_value_array(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).create_key_value_array_operator as *const Operator
    }

    pub unsafe fn create_object(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).create_object_operator as *const Operator
    }

    pub unsafe fn create_promise(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).create_promise_operator as *const Operator
    }

    pub unsafe fn create_string_iterator(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).create_string_iterator_operator as *const Operator
    }

    pub unsafe fn create_string_wrapper(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).create_string_wrapper_operator as *const Operator
    }

    pub unsafe fn create_typed_array(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).create_typed_array_operator as *const Operator
    }

    pub unsafe fn debugger(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).debugger_operator as *const Operator
    }

    pub unsafe fn find_non_default_constructor_or_construct(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).find_non_default_constructor_or_construct_operator as *const Operator
    }

    pub unsafe fn for_in_enumerate(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).for_in_enumerate_operator as *const Operator
    }

    pub unsafe fn fulfill_promise(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).fulfill_promise_operator as *const Operator
    }

    pub unsafe fn generator_restore_context_no_cell(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).generator_restore_context_no_cell_operator as *const Operator
    }

    /// Used to implement Ignition's switch_on_generator_state bytecode.
    pub unsafe fn generator_restore_continuation(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).generator_restore_continuation_operator as *const Operator
    }

    pub unsafe fn generator_restore_input_or_debug_pos(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).generator_restore_input_or_debug_pos_operator as *const Operator
    }

    pub unsafe fn get_super_constructor(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).get_super_constructor_operator as *const Operator
    }

    pub unsafe fn has_in_prototype_chain(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).has_in_prototype_chain_operator as *const Operator
    }

    pub unsafe fn load_message(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).load_message_operator as *const Operator
    }

    pub unsafe fn object_is_array(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).object_is_array_operator as *const Operator
    }

    pub unsafe fn ordinary_has_instance(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).ordinary_has_instance_operator as *const Operator
    }

    pub unsafe fn parse_int(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).parse_int_operator as *const Operator
    }

    pub unsafe fn perform_promise_then(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).perform_promise_then_operator as *const Operator
    }

    pub unsafe fn promise_resolve(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).promise_resolve_operator as *const Operator
    }

    pub unsafe fn regexp_test(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).regexp_test_operator as *const Operator
    }

    pub unsafe fn reject_promise(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).reject_promise_operator as *const Operator
    }

    pub unsafe fn resolve_promise(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).resolve_promise_operator as *const Operator
    }

    pub unsafe fn store_message(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).store_message_operator as *const Operator
    }

    pub unsafe fn to_bigint(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).to_bigint_operator as *const Operator
    }

    pub unsafe fn to_bigint_convert_number(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).to_bigint_convert_number_operator as *const Operator
    }

    pub unsafe fn to_length(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).to_length_operator as *const Operator
    }

    pub unsafe fn to_name(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).to_name_operator as *const Operator
    }

    pub unsafe fn to_number(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).to_number_operator as *const Operator
    }

    pub unsafe fn to_number_convert_bigint(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).to_number_convert_bigint_operator as *const Operator
    }

    pub unsafe fn to_numeric(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).to_numeric_operator as *const Operator
    }

    pub unsafe fn to_string(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache).to_string_operator as *const Operator
    }

    pub unsafe fn to_object_with_mode(this: *mut Self, mode: ToObjectMode) -> *const Operator {
        match mode {
            ToObjectMode::Explicit => &raw const (*(*this).cache).to_object_explicit_operator.base.base,
            ToObjectMode::ForInOrWith => &raw const (*(*this).cache).to_object_for_in_or_with_operator.base.base,
        }
    }

    pub unsafe fn bitwise_not(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSBitwiseNot as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSBitwiseNot".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn decrement(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSDecrement as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSDecrement".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn increment(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSIncrement as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSIncrement".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn negate(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSNegate as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSNegate".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn add(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSAdd as u16,
            ADD_PROPERTIES,
            c"JSAdd".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(ADD_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn bitwise_and(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSBitwiseAnd as u16,
            BITWISE_AND_PROPERTIES,
            c"JSBitwiseAnd".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(BITWISE_AND_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn bitwise_or(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSBitwiseOr as u16,
            BITWISE_OR_PROPERTIES,
            c"JSBitwiseOr".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(BITWISE_OR_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn bitwise_xor(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSBitwiseXor as u16,
            BITWISE_XOR_PROPERTIES,
            c"JSBitwiseXor".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(BITWISE_XOR_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn divide(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSDivide as u16,
            DIVIDE_PROPERTIES,
            c"JSDivide".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(DIVIDE_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn exponentiate(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSExponentiate as u16,
            EXPONENTIATE_PROPERTIES,
            c"JSExponentiate".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(EXPONENTIATE_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn instance_of(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSInstanceOf as u16,
            INSTANCE_OF_PROPERTIES,
            c"JSInstanceOf".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(INSTANCE_OF_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn modulus(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSModulus as u16,
            MODULUS_PROPERTIES,
            c"JSModulus".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(MODULUS_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn multiply(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSMultiply as u16,
            MULTIPLY_PROPERTIES,
            c"JSMultiply".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(MULTIPLY_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn shift_left(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSShiftLeft as u16,
            SHIFT_LEFT_PROPERTIES,
            c"JSShiftLeft".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(SHIFT_LEFT_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn shift_right(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSShiftRight as u16,
            SHIFT_RIGHT_PROPERTIES,
            c"JSShiftRight".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(SHIFT_RIGHT_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn shift_right_logical(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSShiftRightLogical as u16,
            SHIFT_RIGHT_LOGICAL_PROPERTIES,
            c"JSShiftRightLogical".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(SHIFT_RIGHT_LOGICAL_PROPERTIES),
            parameters,
        ) as *const Operator
    }

    pub unsafe fn subtract(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSSubtract as u16,
            SUBTRACT_PROPERTIES,
            c"JSSubtract".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(SUBTRACT_PROPERTIES),
            parameters,
        ) as *const Operator
    }
}

pub const SHIFT_RIGHT_LOGICAL_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const BITWISE_AND_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const ADD_PROPERTIES: Flags<OperatorProperty, u8> = Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const SUBTRACT_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const EXPONENTIATE_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const SHIFT_LEFT_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const MODULUS_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const DIVIDE_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const SHIFT_RIGHT_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const INSTANCE_OF_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const BITWISE_XOR_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const MULTIPLY_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const BITWISE_OR_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

impl JSOperatorBuilder {
    pub unsafe fn equal(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSEqual as u16,
            EQUAL_PROPERTIES,
            c"JSEqual".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(EQUAL_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn greater_than(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSGreaterThan as u16,
            GREATER_THAN_PROPERTIES,
            c"JSGreaterThan".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(GREATER_THAN_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn greater_than_or_equal(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSGreaterThanOrEqual as u16,
            GREATER_THAN_OR_EQUAL_PROPERTIES,
            c"JSGreaterThanOrEqual".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(GREATER_THAN_OR_EQUAL_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn less_than(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSLessThan as u16,
            LESS_THAN_PROPERTIES,
            c"JSLessThan".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(LESS_THAN_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn less_than_or_equal(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSLessThanOrEqual as u16,
            LESS_THAN_OR_EQUAL_PROPERTIES,
            c"JSLessThanOrEqual".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(LESS_THAN_OR_EQUAL_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn strict_equal(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSStrictEqual as u16,
            STRICT_EQUAL_PROPERTIES,
            c"JSStrictEqual".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(STRICT_EQUAL_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }
}

pub const EQUAL_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const LESS_THAN_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const LESS_THAN_OR_EQUAL_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const GREATER_THAN_OR_EQUAL_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const GREATER_THAN_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const STRICT_EQUAL_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 124, _of: PhantomData };

impl JSOperatorBuilder {
    pub unsafe fn add_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSAdd as u16,
            JS_OPERATOR_BUILDER_ADD_PROPERTIES,
            c"JSAdd".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_ADD_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn divide_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSDivide as u16,
            JS_OPERATOR_BUILDER_DIVIDE_PROPERTIES,
            c"JSDivide".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_DIVIDE_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn exponentiate_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSExponentiate as u16,
            JS_OPERATOR_BUILDER_EXPONENTIATE_PROPERTIES,
            c"JSExponentiate".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_EXPONENTIATE_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn modulus_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSModulus as u16,
            JS_OPERATOR_BUILDER_MODULUS_PROPERTIES,
            c"JSModulus".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_MODULUS_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn multiply_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSMultiply as u16,
            JS_OPERATOR_BUILDER_MULTIPLY_PROPERTIES,
            c"JSMultiply".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_MULTIPLY_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn subtract_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSSubtract as u16,
            JS_OPERATOR_BUILDER_SUBTRACT_PROPERTIES,
            c"JSSubtract".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_SUBTRACT_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }
}

pub const JS_OPERATOR_BUILDER_MODULUS_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_MULTIPLY_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_SUBTRACT_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_DIVIDE_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_ADD_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_EXPONENTIATE_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

impl JSOperatorBuilder {
    pub unsafe fn bitwise_and_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSBitwiseAnd as u16,
            JS_OPERATOR_BUILDER_BITWISE_AND_PROPERTIES,
            c"JSBitwiseAnd".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_BITWISE_AND_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn bitwise_or_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSBitwiseOr as u16,
            JS_OPERATOR_BUILDER_BITWISE_OR_PROPERTIES,
            c"JSBitwiseOr".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_BITWISE_OR_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn bitwise_xor_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSBitwiseXor as u16,
            JS_OPERATOR_BUILDER_BITWISE_XOR_PROPERTIES,
            c"JSBitwiseXor".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_BITWISE_XOR_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn shift_left_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSShiftLeft as u16,
            JS_OPERATOR_BUILDER_SHIFT_LEFT_PROPERTIES,
            c"JSShiftLeft".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_SHIFT_LEFT_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn shift_right_binary_operation_hint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSShiftRight as u16,
            JS_OPERATOR_BUILDER_SHIFT_RIGHT_PROPERTIES,
            c"JSShiftRight".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_SHIFT_RIGHT_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn shift_right_logical_binary_operation_hint(
        this: *mut Self,
        hint: BinaryOperationHint,
    ) -> *const Operator {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        Zone::make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSShiftRightLogical as u16,
            JS_OPERATOR_BUILDER_SHIFT_RIGHT_LOGICAL_PROPERTIES,
            c"JSShiftRightLogical".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_SHIFT_RIGHT_LOGICAL_PROPERTIES),
            hint_parameter,
        ) as *const Operator
    }
}

pub const JS_OPERATOR_BUILDER_BITWISE_XOR_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_BITWISE_AND_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_SHIFT_RIGHT_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_BITWISE_OR_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_SHIFT_LEFT_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

pub const JS_OPERATOR_BUILDER_SHIFT_RIGHT_LOGICAL_PROPERTIES: Flags<OperatorProperty, u8> =
    Flags::<OperatorProperty, u8, u8> { mask: 0, _of: PhantomData };

impl JSOperatorBuilder {
    pub unsafe fn define_keyed_own_property_in_literal(
        this: *mut Self,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            c"JSDefineKeyedOwnPropertyInLiteral".as_ptr(),
            DEFINE_KEYED_OWN_PROPERTY_IN_LITERAL_ARITY as usize,
            1,
            1,
            0,
            1,
            1,
            parameters,
        ) as *const Operator
    }
}

pub const DEFINE_KEYED_OWN_PROPERTY_IN_LITERAL_ARITY: i32 = 1 + 1 + 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn store_in_array_literal(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSStoreInArrayLiteral as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            c"JSStoreInArrayLiteral".as_ptr(),
            STORE_IN_ARRAY_LITERAL_ARITY as usize,
            1,
            1,
            0,
            1,
            1,
            parameters,
        ) as *const Operator
    }
}

pub const STORE_IN_ARRAY_LITERAL_ARITY: i32 = 1 + 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn call_forward_varargs(this: *mut Self, arity: usize, start_index: u32) -> *const Operator {
        let parameters = CallForwardVarargsParameters::new(arity, start_index);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CallForwardVarargsParameters>, OpHash<CallForwardVarargsParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCallForwardVarargs as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCallForwardVarargs".as_ptr(),
            parameters.arity(),
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn call(
        this: *mut Self,
        arity: usize,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
        convert_mode: ConvertReceiverMode,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> *const Operator {
        let parameters =
            CallParameters::new(arity, *frequency, *feedback, convert_mode, speculation_mode, feedback_relation);
        // --
        // name
        // inputs/outputs
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CallParameters>, OpHash<CallParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCall as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCall".as_ptr(),
            CallParameters::arity(&raw const parameters),
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn call_with_array_like(
        this: *mut Self,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> *const Operator {
        let parameters = CallParameters::new(
            JSCallOrConstructNode::arity_for_argc(THE_ARRAY_LIKE_OBJECT) as usize,
            *frequency,
            *feedback,
            ConvertReceiverMode::Any,
            speculation_mode,
            feedback_relation,
        );
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CallParameters>, OpHash<CallParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCallWithArrayLike as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCallWithArrayLike".as_ptr(),
            CallParameters::arity(&raw const parameters),
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }
}

pub const THE_ARRAY_LIKE_OBJECT: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn call_with_spread(
        this: *mut Self,
        arity: u32,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> *const Operator {
        rt::dcheck!(!matches!(speculation_mode, SpeculationMode::AllowSpeculation) || (*feedback).is_valid());
        let parameters = CallParameters::new(
            arity as usize,
            *frequency,
            *feedback,
            ConvertReceiverMode::Any,
            speculation_mode,
            feedback_relation,
        );
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CallParameters>, OpHash<CallParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCallWithSpread as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCallWithSpread".as_ptr(),
            CallParameters::arity(&raw const parameters),
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn call_runtime(this: *mut Self, id: FunctionId) -> *const Operator {
        let f = Runtime::function_for_id(id);
        Self::call_runtime_runtime_function(
            this,
            f,
            (*f).nargs as usize,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        )
    }

    pub unsafe fn call_runtime_with_arity(
        this: *mut Self,
        id: FunctionId,
        arity: usize,
        properties: Flags<OperatorProperty, u8>,
    ) -> *const Operator {
        let f = Runtime::function_for_id(id);
        Self::call_runtime_runtime_function(this, f, arity, properties)
    }

    pub unsafe fn call_runtime_runtime_function(
        this: *mut Self,
        f: *const RuntimeFunction,
        arity: usize,
        properties: Flags<OperatorProperty, u8>,
    ) -> *const Operator {
        let parameters = CallRuntimeParameters::new((*f).function_id, arity);
        rt::dcheck!((*f).nargs == -1 || (*f).nargs as i32 == parameters.arity() as i32);
        // --
        // opcode
        // name
        // inputs/outputs
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CallRuntimeParameters>, OpHash<CallRuntimeParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCallRuntime as u16,
            properties,
            c"JSCallRuntime".as_ptr(),
            parameters.arity(),
            1,
            1,
            (*f).result_size as usize,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn call_wasm(
        this: *mut Self,
        native_module: *mut NativeModule,
        wasm_function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: *const FeedbackSource,
        internal_function: Handle<WasmInternalFunction>,
    ) -> *const Operator {
        rt::local!(
            parameters = JSWasmCallParameters::construct(
                native_module,
                wasm_function_index,
                shared_fct_info,
                feedback,
                internal_function
            )
        );
        // name
        // inputs/outputs
        // parameter
        let object = Self::zone(this);
        let a = JSWasmCallParameters::input_count(parameters);
        Zone::make_operator1::<_, OpEqualTo<JSWasmCallParameters>, OpHash<JSWasmCallParameters>>(
            object,
            IrOpcodeValue::JSWasmCall as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSWasmCall".as_ptr(),
            a as usize,
            1,
            1,
            1,
            1,
            2,
            *parameters,
        ) as *const Operator
    }

    pub unsafe fn construct_forward_varargs(this: *mut Self, arity: usize, start_index: u32) -> *const Operator {
        let parameters = ConstructForwardVarargsParameters::new(arity, start_index);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ConstructForwardVarargsParameters>, OpHash<ConstructForwardVarargsParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSConstructForwardVarargs as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSConstructForwardVarargs".as_ptr(),
            parameters.arity(),
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    /// Note: frequency is taken by reference to work around a GCC bug
    /// on AIX (v8:8193).
    pub unsafe fn construct_u32(
        this: *mut Self,
        arity: u32,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let parameters = ConstructParameters::new(arity, *frequency, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSConstruct as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSConstruct".as_ptr(),
            ConstructParameters::arity(&raw const parameters) as usize,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn construct_with_array_like(
        this: *mut Self,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let parameters = ConstructParameters::new(
            JSCallOrConstructNode::arity_for_argc(CONSTRUCT_WITH_ARRAY_LIKE_THE_ARRAY_LIKE_OBJECT) as u32,
            *frequency,
            *feedback,
        );
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSConstructWithArrayLike as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSConstructWithArrayLike".as_ptr(),
            ConstructParameters::arity(&raw const parameters) as usize,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }
}

pub const CONSTRUCT_WITH_ARRAY_LIKE_THE_ARRAY_LIKE_OBJECT: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn construct_with_spread(
        this: *mut Self,
        arity: u32,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let parameters = ConstructParameters::new(arity, *frequency, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSConstructWithSpread as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSConstructWithSpread".as_ptr(),
            ConstructParameters::arity(&raw const parameters) as usize,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn construct_forward_all_args(
        this: *mut Self,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        // Use 0 as a fake arity. This operator will be reduced away to either a call
        // to Builtin::ConstructForwardAllArgs or an ordinary
        // JSConstruct.
        let parameters =
            ConstructParameters::new(JSCallOrConstructNode::arity_for_argc(0) as u32, *frequency, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSConstructForwardAllArgs as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSConstructForwardAllArgs".as_ptr(),
            ConstructParameters::arity(&raw const parameters) as usize,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn load_named(this: *mut Self, name: NameRef, feedback: *const FeedbackSource) -> *const Operator {
        let access = NamedAccess::new(LanguageMode::Sloppy, name, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<NamedAccess>, OpHash<NamedAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSLoadNamed as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSLoadNamed".as_ptr(),
            LOAD_NAMED_ARITY as usize,
            1,
            1,
            1,
            1,
            2,
            access,
        ) as *const Operator
    }
}

pub const LOAD_NAMED_ARITY: i32 = 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn load_named_from_super(
        this: *mut Self,
        name: NameRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let access = NamedAccess::new(LanguageMode::Sloppy, name, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<NamedAccess>, OpHash<NamedAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSLoadNamedFromSuper as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSLoadNamedFromSuper".as_ptr(),
            LOAD_NAMED_FROM_SUPER_ARITY as usize,
            1,
            1,
            1,
            1,
            2,
            access,
        ) as *const Operator
    }
}

pub const LOAD_NAMED_FROM_SUPER_ARITY: i32 = 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn load_property(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let access = PropertyAccess::new(LanguageMode::Sloppy, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSLoadProperty as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSLoadProperty".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            2,
            access,
        ) as *const Operator
    }

    pub unsafe fn get_iterator(
        this: *mut Self,
        load_feedback: *const FeedbackSource,
        call_feedback: *const FeedbackSource,
    ) -> *const Operator {
        let access = GetIteratorParameters::new(*load_feedback, *call_feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<GetIteratorParameters>, OpHash<GetIteratorParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSGetIterator as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSGetIterator".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            2,
            access,
        ) as *const Operator
    }

    pub unsafe fn for_of_next(this: *mut Self, call_feedback: *const FeedbackSource) -> *const Operator {
        let access = ForOfNextParameters::new(*call_feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ForOfNextParameters>, OpHash<ForOfNextParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSForOfNext as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSForOfNext".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            2,
            access,
        ) as *const Operator
    }

    pub unsafe fn has_property(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let access = PropertyAccess::new(LanguageMode::Sloppy, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSHasProperty as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSHasProperty".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            2,
            access,
        ) as *const Operator
    }

    pub unsafe fn for_in_next(this: *mut Self, mode: ForInMode, feedback: *const FeedbackSource) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ForInParameters>, OpHash<ForInParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSForInNext as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSForInNext".as_ptr(),
            5,
            1,
            1,
            1,
            1,
            2,
            ForInParameters::new(*feedback, mode),
        ) as *const Operator
    }

    pub unsafe fn for_in_prepare(this: *mut Self, mode: ForInMode, feedback: *const FeedbackSource) -> *const Operator {
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ForInParameters>, OpHash<ForInParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSForInPrepare as u16,
            bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
            c"JSForInPrepare".as_ptr(),
            2,
            1,
            1,
            3,
            1,
            1,
            ForInParameters::new(*feedback, mode),
        ) as *const Operator
    }

    /// Used to implement Ignition's suspend_generator bytecode.
    pub unsafe fn generator_store(this: *mut Self, register_count: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::JSGeneratorStore as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            c"JSGeneratorStore".as_ptr(),
            3i32.wrapping_add(register_count) as usize,
            1,
            1,
            0,
            1,
            0,
            register_count,
        ) as *const Operator
    }

    pub unsafe fn detach_context_cell(this: *mut Self, index: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::JSDetachContextCell as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            c"JSDetachContextCell".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            0,
            index,
        ) as *const Operator
    }
}

// DCHECK_EQ(IrOpcode::JSCreateAsyncFunctionObject, op->opcode());
pub unsafe fn register_count_of(op: *const Operator) -> i32 { *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op) }

// DCHECK_EQ(IrOpcode::JSGeneratorStore, op->opcode());
pub unsafe fn generator_store_value_count_of(op: *const Operator) -> i32 {
    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op)
}

impl JSOperatorBuilder {
    /// Used to implement Ignition's resume_generator bytecode.
    pub unsafe fn generator_restore_register(this: *mut Self, index: i32) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::JSGeneratorRestoreRegister as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            c"JSGeneratorRestoreRegister".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            index,
        ) as *const Operator
    }
}

// DCHECK_EQ(IrOpcode::JSGeneratorRestoreRegister, op->opcode());
pub unsafe fn restore_register_index_of(op: *const Operator) -> i32 {
    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op)
}

impl JSOperatorBuilder {
    pub unsafe fn set_named_property(
        this: *mut Self,
        language_mode: LanguageMode,
        name: NameRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let access = NamedAccess::new(language_mode, name, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<NamedAccess>, OpHash<NamedAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSSetNamedProperty as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSSetNamedProperty".as_ptr(),
            SET_NAMED_PROPERTY_ARITY as usize,
            1,
            1,
            0,
            1,
            2,
            access,
        ) as *const Operator
    }
}

pub const SET_NAMED_PROPERTY_ARITY: i32 = 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn set_keyed_property(
        this: *mut Self,
        language_mode: LanguageMode,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let access = PropertyAccess::new(language_mode, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSSetKeyedProperty as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSSetKeyedProperty".as_ptr(),
            4,
            1,
            1,
            0,
            1,
            2,
            access,
        ) as *const Operator
    }

    pub unsafe fn define_keyed_own_property(
        this: *mut Self,
        language_mode: LanguageMode,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let access = PropertyAccess::new(language_mode, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSDefineKeyedOwnProperty as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSDefineKeyedOwnProperty".as_ptr(),
            5,
            1,
            1,
            0,
            1,
            2,
            access,
        ) as *const Operator
    }

    pub unsafe fn define_named_own_property(
        this: *mut Self,
        in_literal: bool,
        name: NameRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let parameters = DefineNamedOwnPropertyParameters::new(in_literal, name, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<DefineNamedOwnPropertyParameters>, OpHash<DefineNamedOwnPropertyParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSDefineNamedOwnProperty as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSDefineNamedOwnProperty".as_ptr(),
            DEFINE_NAMED_OWN_PROPERTY_ARITY as usize,
            1,
            1,
            0,
            1,
            2,
            parameters,
        ) as *const Operator
    }
}

pub const DEFINE_NAMED_OWN_PROPERTY_ARITY: i32 = 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn delete_property(this: *mut Self) -> *const Operator {
        // --
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::JSDeleteProperty as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSDeleteProperty".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            2,
        )
    }

    pub unsafe fn create_generator_object(this: *mut Self, bytecode_array: Handle<BytecodeArray>) -> *const Operator {
        let parameters = CreateGeneratorObjectParameters::new(bytecode_array);
        // --
        // name
        // counts
        // parameters
        Zone::make_operator1::<_, OpEqualTo<CreateGeneratorObjectParameters>, OpHash<CreateGeneratorObjectParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateGeneratorObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
            c"JSCreateGeneratorObject".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            0,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn load_global(
        this: *mut Self,
        name: NameRef,
        feedback: *const FeedbackSource,
        typeof_mode: TypeofMode,
    ) -> *const Operator {
        let parameters = LoadGlobalParameters::new(name, *feedback, typeof_mode);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<LoadGlobalParameters>, OpHash<LoadGlobalParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSLoadGlobal as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSLoadGlobal".as_ptr(),
            LOAD_GLOBAL_ARITY as usize,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }
}

pub const LOAD_GLOBAL_ARITY: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn store_global(
        this: *mut Self,
        language_mode: LanguageMode,
        name: NameRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let parameters = StoreGlobalParameters::new(language_mode, *feedback, name);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<StoreGlobalParameters>, OpHash<StoreGlobalParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSStoreGlobal as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSStoreGlobal".as_ptr(),
            STORE_GLOBAL_ARITY as usize,
            1,
            1,
            0,
            1,
            2,
            parameters,
        ) as *const Operator
    }
}

pub const STORE_GLOBAL_ARITY: i32 = 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn has_context_extension(this: *mut Self, depth: usize) -> *const Operator {
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<usize>, OpHash<usize>>(
            Self::zone(this),
            IrOpcodeValue::JSHasContextExtension as u16,
            bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
            c"JSHasContextExtension".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            0,
            depth,
        ) as *const Operator
    }

    pub unsafe fn load_context_no_cell(
        this: *mut Self,
        depth: usize,
        index: usize,
        immutable: bool,
    ) -> *const Operator {
        rt::local!(access = ContextAccess::construct(depth, index, immutable));
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSLoadContextNoCell as u16,
            bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
            c"JSLoadContextNoCell".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            0,
            *access,
        ) as *const Operator
    }

    pub unsafe fn load_context(this: *mut Self, depth: usize, index: usize) -> *const Operator {
        rt::local!(access = ContextAccess::construct(depth, index, false));
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSLoadContext as u16,
            bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
            c"JSLoadContext".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            1,
            *access,
        ) as *const Operator
    }

    pub unsafe fn store_context_no_cell(this: *mut Self, depth: usize, index: usize) -> *const Operator {
        rt::local!(access = ContextAccess::construct(depth, index, false));
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSStoreContextNoCell as u16,
            bitor(OperatorProperty::NoRead, /* flags */ OperatorProperty::NoThrow),
            c"JSStoreContextNoCell".as_ptr(),
            1,
            1,
            1,
            0,
            1,
            0,
            *access,
        ) as *const Operator
    }

    pub unsafe fn store_context(this: *mut Self, depth: usize, index: usize) -> *const Operator {
        rt::local!(access = ContextAccess::construct(depth, index, false));
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(
            Self::zone(this),
            IrOpcodeValue::JSStoreContext as u16,
            bitor(OperatorProperty::NoRead, /* flags */ OperatorProperty::NoThrow),
            c"JSStoreContext".as_ptr(),
            1,
            1,
            1,
            0,
            1,
            1,
            *access,
        ) as *const Operator
    }

    pub unsafe fn load_module(this: *mut Self, cell_index: i32) -> *const Operator {
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::JSLoadModule as u16,
            bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
            c"JSLoadModule".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            cell_index,
        ) as *const Operator
    }

    pub unsafe fn get_import_meta(this: *mut Self) -> *const Operator {
        // --
        // opcode
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::JSGetImportMeta as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::NoProperties),
            c"JSGetImportMeta".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            2,
        )
    }

    pub unsafe fn store_module(this: *mut Self, cell_index: i32) -> *const Operator {
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::JSStoreModule as u16,
            bitor(OperatorProperty::NoRead, /* flags */ OperatorProperty::NoThrow),
            c"JSStoreModule".as_ptr(),
            2,
            1,
            1,
            0,
            1,
            0,
            cell_index,
        ) as *const Operator
    }

    pub unsafe fn create_arguments(this: *mut Self, type_: CreateArgumentsType) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateArguments as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::Eliminatable,
            ),
            c"JSCreateArguments".as_ptr(),
            1,
            1,
            0,
            1,
            1,
            0,
            type_,
        ) as *const Operator
    }

    pub unsafe fn create_array(
        this: *mut Self,
        arity: usize,
        site: OptionalAllocationSiteRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        // constructor, new_target, arg1, ..., argN
        let value_input_count = (arity as i32).wrapping_add(2);
        let parameters = CreateArrayParameters::new(arity, site, *feedback);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CreateArrayParameters>, OpHash<CreateArrayParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCreateArray".as_ptr(),
            value_input_count as usize,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn create_array_iterator(this: *mut Self, kind: IterationKind) -> *const Operator {
        let parameters = CreateArrayIteratorParameters::new(kind);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CreateArrayIteratorParameters>, OpHash<CreateArrayIteratorParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateArrayIterator as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::Eliminatable,
            ),
            c"JSCreateArrayIterator".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn create_async_function_object(this: *mut Self, register_count: i32) -> *const Operator {
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateAsyncFunctionObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::Eliminatable),
            c"JSCreateAsyncFunctionObject".as_ptr(),
            3,
            1,
            1,
            1,
            1,
            0,
            register_count,
        ) as *const Operator
    }

    pub unsafe fn create_collection_iterator(
        this: *mut Self,
        collection_kind: CollectionKind,
        iteration_kind: IterationKind,
    ) -> *const Operator {
        let parameters = CreateCollectionIteratorParameters::new(collection_kind, iteration_kind);
        Zone::make_operator1::<
            _,
            OpEqualTo<CreateCollectionIteratorParameters>,
            OpHash<CreateCollectionIteratorParameters>,
        >(
            Self::zone(this),
            IrOpcodeValue::JSCreateCollectionIterator as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateCollectionIterator".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn create_bound_function(this: *mut Self, arity: usize, map: MapRef) -> *const Operator {
        // bound_target_function, bound_this, arg1, ..., argN
        let value_input_count = (arity as i32).wrapping_add(2);
        let parameters = CreateBoundFunctionParameters::new(arity, map);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CreateBoundFunctionParameters>, OpHash<CreateBoundFunctionParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateBoundFunction as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::Eliminatable,
            ),
            c"JSCreateBoundFunction".as_ptr(),
            value_input_count as usize,
            1,
            1,
            1,
            1,
            0,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn create_closure(this: *mut Self, shared_info: SharedFunctionInfoRef) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<SharedFunctionInfoRef>, OpHash<SharedFunctionInfoRef>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateClosure as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::Eliminatable,
            ),
            c"JSCreateClosure".as_ptr(),
            CREATE_CLOSURE_ARITY as usize,
            1,
            1,
            1,
            1,
            0,
            shared_info,
        ) as *const Operator
    }
}

pub const CREATE_CLOSURE_ARITY: i32 = 1;

// DCHECK_EQ(IrOpcode::JSCreateClosure, op->opcode());
pub unsafe fn shared_function_info_of(op: *const Operator) -> SharedFunctionInfoRef {
    *op_parameter::<SharedFunctionInfoRef, OpEqualTo<SharedFunctionInfoRef>, OpHash<SharedFunctionInfoRef>>(op)
}

impl JSOperatorBuilder {
    pub unsafe fn create_literal_array(
        this: *mut Self,
        description: ArrayBoilerplateDescriptionRef,
        feedback: *const FeedbackSource,
        literal_flags: i32,
        number_of_elements: i32,
    ) -> *const Operator {
        let parameters = CreateLiteralParameters::new(description.base, *feedback, number_of_elements, literal_flags);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CreateLiteralParameters>, OpHash<CreateLiteralParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateLiteralArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSCreateLiteralArray".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn create_empty_literal_array(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let parameters = FeedbackParameter::new(*feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateEmptyLiteralArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::Eliminatable,
            ),
            c"JSCreateEmptyLiteralArray".as_ptr(),
            CREATE_EMPTY_LITERAL_ARRAY_ARITY as usize,
            1,
            1,
            1,
            1,
            0,
            parameters,
        ) as *const Operator
    }
}

pub const CREATE_EMPTY_LITERAL_ARRAY_ARITY: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn create_array_from_iterable(this: *mut Self) -> *const Operator {
        // --
        // opcode
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::JSCreateArrayFromIterable as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSCreateArrayFromIterable".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
        )
    }

    pub unsafe fn create_literal_object(
        this: *mut Self,
        constant_properties: ObjectBoilerplateDescriptionRef,
        feedback: *const FeedbackSource,
        literal_flags: i32,
        number_of_properties: i32,
    ) -> *const Operator {
        let parameters = CreateLiteralParameters::new(
            constant_properties.base.base.base,
            *feedback,
            number_of_properties,
            literal_flags,
        );
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CreateLiteralParameters>, OpHash<CreateLiteralParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateLiteralObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSCreateLiteralObject".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn set_prototype_properties(
        this: *mut Self,
        constant_properties: ObjectBoilerplateDescriptionRef,
        source: FeedbackSource,
    ) -> *const Operator {
        let parameters = SetPrototypePropertiesParameters::new(constant_properties, source);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<SetPrototypePropertiesParameters>, OpHash<SetPrototypePropertiesParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSSetPrototypeProperties as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSSetPrototypeProperties".as_ptr(),
            1,
            1,
            1,
            0,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn get_template_object(
        this: *mut Self,
        description: TemplateObjectDescriptionRef,
        shared: SharedFunctionInfoRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let parameters = GetTemplateObjectParameters::new(description, shared, *feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<GetTemplateObjectParameters>, OpHash<GetTemplateObjectParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSGetTemplateObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* properties */ OperatorProperty::NoThrow),
            c"JSGetTemplateObject".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            0,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn clone_object(
        this: *mut Self,
        feedback: *const FeedbackSource,
        literal_flags: i32,
    ) -> *const Operator {
        let parameters = CloneObjectParameters::new(*feedback, literal_flags);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CloneObjectParameters>, OpHash<CloneObjectParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCloneObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSCloneObject".as_ptr(),
            2,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn stack_check(this: *mut Self, kind: StackCheckKind) -> *const Operator {
        let properties: Flags<OperatorProperty, u8> = match kind {
            StackCheckKind::JSFunctionEntry | StackCheckKind::CodeStubAssembler | StackCheckKind::Wasm => {
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties)
            }
            StackCheckKind::JSIterationBody => {
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoWrite)
            }
        };
        // --
        // opcode
        // properties
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<StackCheckKind>, OpHash<StackCheckKind>>(
            Self::zone(this),
            IrOpcodeValue::JSStackCheck as u16,
            properties,
            c"JSStackCheck".as_ptr(),
            0,
            1,
            1,
            0,
            1,
            2,
            kind,
        ) as *const Operator
    }

    pub unsafe fn create_empty_literal_object(this: *mut Self) -> *const Operator {
        // --
        // opcode
        // name
        // counts
        Zone::make_operator(
            Self::zone(this),
            IrOpcodeValue::JSCreateEmptyLiteralObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSCreateEmptyLiteralObject".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            2,
        )
    }

    pub unsafe fn create_literal_regexp(
        this: *mut Self,
        constant_pattern: StringRef,
        feedback: *const FeedbackSource,
        literal_flags: i32,
    ) -> *const Operator {
        let parameters = CreateLiteralParameters::new(constant_pattern.base.base, *feedback, -1, literal_flags);
        // --
        // opcode
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CreateLiteralParameters>, OpHash<CreateLiteralParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateLiteralRegExp as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSCreateLiteralRegExp".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn create_function_context(
        this: *mut Self,
        scope_info: ScopeInfoRef,
        slot_count: i32,
        scope_type: ScopeType,
    ) -> *const Operator {
        let parameters = CreateFunctionContextParameters::new(scope_info, slot_count, scope_type);
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<CreateFunctionContextParameters>, OpHash<CreateFunctionContextParameters>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateFunctionContext as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCreateFunctionContext".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            2,
            parameters,
        ) as *const Operator
    }

    pub unsafe fn create_catch_context(this: *mut Self, scope_info: ScopeInfoRef) -> *const Operator {
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateCatchContext as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCreateCatchContext".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            scope_info,
        ) as *const Operator
    }

    pub unsafe fn create_with_context(this: *mut Self, scope_info: ScopeInfoRef) -> *const Operator {
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateWithContext as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCreateWithContext".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            scope_info,
        ) as *const Operator
    }

    pub unsafe fn create_block_context(this: *mut Self, scope_info: ScopeInfoRef) -> *const Operator {
        // --
        // name
        // counts
        // parameter
        Zone::make_operator1::<_, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>>(
            Self::zone(this),
            IrOpcodeValue::JSCreateBlockContext as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSCreateBlockContext".as_ptr(),
            0,
            1,
            1,
            1,
            1,
            2,
            scope_info,
        ) as *const Operator
    }
}

// DCHECK(IrOpcode::JSCreateBlockContext == op->opcode() || IrOpcode::JSCreateWithContext == op->opcode() ||
//     IrOpcode::JSCreateCatchContext == op->opcode());
pub unsafe fn scope_info_of(op: *const Operator) -> ScopeInfoRef {
    *op_parameter::<ScopeInfoRef, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>>(op)
}

pub unsafe fn eq_scope_info_ref(lhs: ScopeInfoRef, rhs: ScopeInfoRef) -> bool {
    ScopeInfoRef::object(&raw const lhs).base.location() == ScopeInfoRef::object(&raw const rhs).base.location()
}

pub unsafe fn ne_scope_info_ref(lhs: ScopeInfoRef, rhs: ScopeInfoRef) -> bool { !eq_scope_info_ref(lhs, rhs) }

pub unsafe fn hash_value_scope_info_ref(ref_: ScopeInfoRef) -> usize {
    ScopeInfoRef::object(&raw const ref_).base.location() as usize
}

rt::forward!(ScopeInfoRef as HashValueWithId: hash_value(ref_: Self) -> usize = hash_value_scope_info_ref);

pub unsafe fn print_scope_info_ref(os: *mut ostream, ref_: ScopeInfoRef) -> *mut ostream {
    print_brief(os, &Brief::new(ScopeInfoRef::object(&raw const ref_).deref().base.base))
}

rt::forward!(*mut ostream as operator::OpShl<ScopeInfoRef>: op_shl(os: Self, ref_: ScopeInfoRef) -> Self = print_scope_info_ref);
