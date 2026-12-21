// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-operator.cc, src/compiler/js-operator.h

use std::marker::PhantomData;
use std::ptr;
use crate::include::v8_internal::NULL_ADDRESS;
use crate::lib::math::isnan;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::type_traits::CallWithHint;
use crate::lib::variant::{
    VariantBinaryOperationHint, eq_variant, holds_alternative, monostate, visit_monostate,
    visit_print_embedded_hint_parameter_closure,
};
use crate::src::base::bit_field::{
    BIT_FIELD_MASK_1, BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BIT_FIELD_SHIFT_15, BIT_FIELD_SHIFT_16, BIT_FIELD_SHIFT_28,
    BitField,
};
use crate::src::base::flags::Flags;
use crate::src::base::hashing::{
    HashValueWithId, HashValueWithValue, hash_combine, hash_combine_i32, hash_combine_usize, hash_combine_usize_2,
    hash_combine_with_2_args, hash_combine_with_2_args_2, hash_combine_with_3_args, hash_combine_with_5_args,
    hash_combine_with_arg,
};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::{check, unreachable, v8_fatal};
use crate::src::base::macros::bit_cast;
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
    ArrayBoilerplateDescriptionRef, FeedbackCellRef, HeapObjectRef, MapRef, NameRef, ObjectBoilerplateDescriptionRef,
    OptionalAllocationSiteRef, ScopeInfoRef, SharedFunctionInfoRef, StringRef, TemplateObjectDescriptionRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, make_ref_handle};
use crate::src::compiler::node::{Control, Effect, Node, NodeWrapper};
use crate::src::compiler::node_matchers::HeapObjectMatcher;
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcodeValue;
use crate::src::compiler::operator::{
    OpEqualTo, OpHash, Operator, Operator1, OperatorProperty, PrintVerbosity, bitor, op_parameter,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::compiler::turboshaft::operations::EqWithLhs;
use crate::src::copies::base::hashing::hash_combine_usize_ptr;
use crate::src::handles::handles::Handle_2;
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
use crate::src::zone::zone::{Zone, ZoneObject};
use rt::{Place as _, Ptr, Text as _};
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
    pub unsafe fn eq(&self, that: Ptr<Self>) -> bool {
        bit_cast::<u32, _>(self.value.p()) == bit_cast::<u32, _>(that.value.p())
    }
}

#[inline]
pub unsafe fn hash_value(f: Ptr<CallFrequency>) -> usize { bit_cast::<u32, _>(f.value.p()) as usize }

rt::forward!(Ptr<CallFrequency> as HashValueWithValue: hash_value(f: Self) -> usize = hash_value);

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
    pub unsafe fn arity(&self) -> u32 { self.arity }

    #[inline]
    pub unsafe fn arity_without_implicit_args(&self) -> i32 {
        (self.arity as i32).wrapping_sub(Self::EXTRA_CONSTRUCT_INPUT_COUNT)
    }

    #[inline]
    pub unsafe fn frequency(&self) -> Ptr<CallFrequency> { self.frequency.p() }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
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
    pub unsafe fn arity(&self) -> usize {
        <BitField<usize, 0, 26>>::decode::<{ <BitField<usize, 0, 26>>::MASK_USIZE }, { BIT_FIELD_SHIFT_0 }>(
            self.bit_field,
        )
    }

    #[inline]
    pub unsafe fn arity_without_implicit_args(&self) -> i32 {
        (self.arity() as i32).wrapping_sub(Self::EXTRA_CALL_INPUT_COUNT)
    }

    #[inline]
    pub unsafe fn frequency(&self) -> Ptr<CallFrequency> { self.frequency.p() }

    #[inline]
    pub unsafe fn convert_mode(&self) -> ConvertReceiverMode {
        <BitField<ConvertReceiverMode, 30, 2>>::decode(self.bit_field)
    }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }

    #[inline]
    pub unsafe fn speculation_mode(&self) -> SpeculationMode {
        <BitField<SpeculationMode, 28, 2>>::decode::<
            { <BitField<SpeculationMode, 28, 2>>::MASK_SPECULATION_MODE },
            { BIT_FIELD_SHIFT_28 },
        >(self.bit_field)
    }

    #[inline]
    pub unsafe fn feedback_relation(&self) -> CallFeedbackRelation {
        <BitField<CallFeedbackRelation, 26, 2>>::decode(self.bit_field)
    }

    #[inline]
    pub unsafe fn eq(&self, that: Ptr<Self>) -> bool {
        self.bit_field == that.bit_field
            && self.frequency.eq(that.frequency.p())
            && feedback_source::eq(self.feedback, that.feedback)
    }
}

#[inline]
pub unsafe fn hash_value_call_parameters(p: Ptr<CallParameters>) -> usize {
    let feedback_hash = rt::room!(FeedbackSourceHash);
    hash_combine_usize::<_, CallFrequency, _>(
        p.bit_field,
        p.frequency.p(),
        Ptr::to(&mut feedback_hash.call(p.feedback.p())),
    )
}

rt::forward!(Ptr<CallParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_call_parameters);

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
    pub unsafe fn name(&self) -> NameRef { self.name }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }

    #[inline]
    pub unsafe fn in_literal(&self) -> bool { self.in_literal }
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
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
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
        Self { hint: VariantBinaryOperationHint::new::<_, Ptr<CompareOperationHint>>(hint) }
    }

    #[inline]
    pub unsafe fn with_hint_binary_operation_hint(hint: BinaryOperationHint) -> Self {
        Self { hint: VariantBinaryOperationHint::from_2::<_, Ptr<BinaryOperationHint>>(hint) }
    }

    #[inline]
    pub unsafe fn invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn is_invalid(&self) -> bool { holds_alternative::<_, 0>(self.hint) }

    #[inline]
    pub unsafe fn hint(&self) -> Ptr<VariantBinaryOperationHint> { self.hint.p() }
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
    pub unsafe fn name(&self) -> NameRef { self.name }

    #[inline]
    pub unsafe fn language_mode(&self) -> LanguageMode { self.language_mode }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateGeneratorObjectParameters {
    pub bytecode_array: Handle_2<BytecodeArray>,
}

impl CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn new(bytecode_array: Handle_2<BytecodeArray>) -> Self { Self { bytecode_array } }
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
    pub unsafe fn name(&self) -> NameRef { self.name }

    #[inline]
    pub unsafe fn typeof_mode(&self) -> TypeofMode { self.typeof_mode }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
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
    pub unsafe fn language_mode(&self) -> LanguageMode { self.language_mode }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }

    #[inline]
    pub unsafe fn name(&self) -> NameRef { self.name }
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
    pub unsafe fn language_mode(&self) -> LanguageMode { self.language_mode }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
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
    pub unsafe fn arity(&self) -> usize { self.arity }

    #[inline]
    pub unsafe fn site(&self) -> OptionalAllocationSiteRef { self.site }

    #[inline]
    pub unsafe fn call_feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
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
    pub unsafe fn description(&self) -> TemplateObjectDescriptionRef { self.description }

    #[inline]
    pub unsafe fn shared(&self) -> SharedFunctionInfoRef { self.shared }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }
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
    pub unsafe fn constant(&self) -> HeapObjectRef { self.constant }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }

    #[inline]
    pub unsafe fn length(&self) -> i32 { self.length }

    #[inline]
    pub unsafe fn flags(&self) -> i32 { self.flags }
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
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }

    #[inline]
    pub unsafe fn flags(&self) -> i32 { self.flags }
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
    pub unsafe fn load_feedback(&self) -> Ptr<FeedbackSource> { self.load_feedback.p() }

    #[inline]
    pub unsafe fn call_feedback(&self) -> Ptr<FeedbackSource> { self.call_feedback.p() }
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
    pub unsafe fn call_feedback(&self) -> Ptr<FeedbackSource> { self.call_feedback.p() }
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
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }

    #[inline]
    pub unsafe fn mode(&self) -> ForInMode { self.mode }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmCallParameters {
    pub native_module: Ptr<NativeModule>,
    pub function_index: i32,
    pub shared_fct_info: SharedFunctionInfoRef,
    pub feedback: FeedbackSource,
    pub internal_function: Handle_2<WasmInternalFunction>,
}

impl JSWasmCallParameters {
    #[inline]
    pub unsafe fn native_module(&self) -> Ptr<NativeModule> { self.native_module }

    #[inline]
    pub unsafe fn function_index(&self) -> i32 { self.function_index }

    #[inline]
    pub unsafe fn shared_fct_info(&self) -> SharedFunctionInfoRef { self.shared_fct_info }

    #[inline]
    pub unsafe fn feedback(&self) -> Ptr<FeedbackSource> { self.feedback.p() }

    #[inline]
    pub unsafe fn internal_function(&self) -> Handle_2<WasmInternalFunction> { self.internal_function }
}

/// Interface for building JavaScript-level operators, e.g. directly from the
/// AST. Most operators have no parameters, thus can be globally shared for all
/// graphs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorBuilder {
    pub cache: Ptr<JSOperatorGlobalCache>,
    pub zone: Ptr<Zone>,
}

impl JSOperatorBuilder {
    pub unsafe fn to_name_plain(p0: *mut Self) -> *const Operator { (*p0).to_name().raw() }

    pub unsafe fn to_number_plain(p0: *mut Self) -> *const Operator { (*p0).to_number().raw() }

    #[inline]
    pub unsafe fn to_object(&self) -> Ptr<Operator> { self.to_object_with_mode(ToObjectMode::Explicit) }

    pub unsafe fn to_object_plain(p0: *mut Self) -> *const Operator { (*p0).to_object().raw() }

    pub unsafe fn to_string_plain(p0: *mut Self) -> *const Operator { (*p0).to_string().raw() }

    pub unsafe fn create_plain(p0: *mut Self) -> *const Operator { (*p0).create().raw() }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }
}

// Node wrappers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNodeWrapperBase {
    pub base: NodeWrapper,
}

rt::derives!(JSNodeWrapperBase, base: NodeWrapper);

impl JSNodeWrapperBase {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: NodeWrapper::new(node) } }

    /// Valid iff this node has a context input.
    #[inline]
    pub unsafe fn context(self) -> TNode<Object> {
        // Could be a Context or NoContextConstant.
        TNode::unchecked_cast(NodeProperties::get_context_input(self.node()))
    }

    /// Valid iff this node has exactly one effect input.
    #[inline]
    // DCHECK_EQ(node()->op()->effect_input_count(), 1);
    pub unsafe fn effect(self) -> Effect { Effect::new(NodeProperties::get_effect_input(self.node(), 0)) }

    /// Valid iff this node has exactly one control input.
    #[inline]
    // DCHECK_EQ(node()->op()->control_input_count(), 1);
    pub unsafe fn control(self) -> Control { Control::new(NodeProperties::get_control_input(self.node(), 0)) }

    /// Valid iff this node has a frame state input.
    #[inline]
    pub unsafe fn frame_state(self) -> FrameState {
        FrameState::new(NodeProperties::get_frame_state_input(self.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBinaryOpNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSBinaryOpNode, base: JSNodeWrapperBase);

impl JSBinaryOpNode {
    #[inline]
    // DCHECK(JSOperator::is_binary_with_feedback(node->opcode()));
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<FeedbackParameter> { feedback_parameter_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn left_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn right_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn left(self) -> TNode<Object> { TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0)) }

    #[inline]
    pub unsafe fn right(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGetIteratorNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSGetIteratorNode, base: JSNodeWrapperBase);

impl JSGetIteratorNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSGetIterator, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<GetIteratorParameters> { get_iterator_parameters_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector(self) -> TNode<HeapObject> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }

    #[inline]
    pub unsafe fn receiver(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForOfNextNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSForOfNextNode, base: JSNodeWrapperBase);

impl JSForOfNextNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSForOfNext, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<ForOfNextParameters> { for_of_next_parameters_of(self.node().op()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCloneObjectNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSCloneObjectNode, base: JSNodeWrapperBase);

impl JSCloneObjectNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSCloneObject, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<CloneObjectParameters> { clone_object_parameters_of(self.node().op()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGetTemplateObjectNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSGetTemplateObjectNode, base: JSNodeWrapperBase);

impl JSGetTemplateObjectNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSGetTemplateObject, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<GetTemplateObjectParameters> {
        get_template_object_parameters_of(self.node().op())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLiteralOpNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSCreateLiteralOpNode, base: JSNodeWrapperBase);

impl JSCreateLiteralOpNode {
    #[inline]
    // DCHECK(node->opcode() == IrOpcode::JSCreateLiteralArray || node->opcode() ==
    //     IrOpcode::JSCreateLiteralObject || node->opcode() == IrOpcode::JSCreateLiteralRegExp);
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<CreateLiteralParameters> { create_literal_parameters_of(self.node().op()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHasPropertyNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSHasPropertyNode, base: JSNodeWrapperBase);

impl JSHasPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSHasProperty, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<PropertyAccess> { property_access_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn key(self) -> TNode<Object> { TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadPropertyNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSLoadPropertyNode, base: JSNodeWrapperBase);

impl JSLoadPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSLoadProperty, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<PropertyAccess> { property_access_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn key(self) -> TNode<Object> { TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1)) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetKeyedPropertyNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSSetKeyedPropertyNode, base: JSNodeWrapperBase);

impl JSSetKeyedPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSSetKeyedProperty, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<PropertyAccess> { property_access_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 3 }

    #[inline]
    pub unsafe fn key(self) -> TNode<Object> { TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1)) }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineKeyedOwnPropertyNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSDefineKeyedOwnPropertyNode, base: JSNodeWrapperBase);

impl JSDefineKeyedOwnPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSDefineKeyedOwnProperty, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<PropertyAccess> { property_access_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 4 }

    #[inline]
    pub unsafe fn key(self) -> TNode<Object> { TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1)) }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallOrConstructNode {
    pub vptr: Ptr<rt::Table>,
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSCallOrConstructNode, base: JSNodeWrapperBase);
const _: () = assert!(JSCallOrConstructNode::EXTRA_INPUT_COUNT == CallParameters::EXTRA_CALL_INPUT_COUNT);
const _: () = assert!(JSCallOrConstructNode::EXTRA_INPUT_COUNT == ConstructParameters::EXTRA_CONSTRUCT_INPUT_COUNT);

impl JSCallOrConstructNode {
    #[inline]
    // DCHECK(IsValidNode(node));
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        Self { vptr: Ptr::new(rt::table!(JS_CALL_OR_CONSTRUCT_NODE_VTABLE)), base: JSNodeWrapperBase::new(node) }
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
    pub unsafe fn argument(&self, i: i32) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), Self::argument_index(i)))
    }

    #[inline]
    // DCHECK_GT(argument_count(), 0);
    pub unsafe fn last_argument_index(&self) -> i32 { Self::argument_index(self.argument_count().wrapping_sub(1)) }

    #[inline]
    // DCHECK_GT(argument_count(), 0);
    pub unsafe fn last_argument(&self) -> TNode<Object> { self.argument(self.argument_count().wrapping_sub(1)) }

    #[inline]
    pub unsafe fn argument_or(&self, i: i32, default_value: TNode<Object>) -> TNode<Object> {
        if i < self.argument_count() { self.argument(i) } else { default_value }
    }

    #[inline]
    pub unsafe fn argument_or_undefined(&self, i: i32, jsgraph: Ptr<JSGraph>) -> TNode<Object> {
        self.argument_or(i, TNode::<Object>::from_t_node_oddball(undefined_constant(jsgraph)))
    }

    #[inline(always)]
    pub unsafe fn argument_count(&self) -> i32 {
        ((*self.p().cast::<Ptr<JSCallOrConstructNodeVtable>>()).argument_count)(self.p().raw())
    }

    #[inline]
    pub unsafe fn feedback_vector_index_for_argc(argc: i32) -> i32 {
        Self::argument_index(argc.wrapping_sub(1)).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn feedback_vector_index(&self) -> i32 { Self::feedback_vector_index_for_argc(self.argument_count()) }

    #[inline]
    pub unsafe fn feedback_vector(&self) -> TNode<HeapObject> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), self.feedback_vector_index()))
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

rt::derives!([const OPCODES0: i32] JSCallNodeBase<OPCODES0>, base: JSCallOrConstructNode);

pub type JSCallWithSpreadNode = JSCallNodeBase<1000>;

pub type JSCallNode = JSCallNodeBase<997>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithArrayLikeOrSpreadNode {
    pub base: JSCallOrConstructNode,
}

rt::derives!(JSCallWithArrayLikeOrSpreadNode, base: JSCallOrConstructNode);

pub type JSCallWithArrayLikeNode = JSCallNodeBase<999>;

impl JSCallWithSpreadNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_CALL_NODE_BASE_1000_VTABLE));
        // DCHECK(IsExpectedOpcode<kOpcodes...>(node->opcode()));
        this
    }
}

impl JSCallNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_CALL_NODE_BASE_997_VTABLE));
        // DCHECK(IsExpectedOpcode<kOpcodes...>(node->opcode()));
        this
    }

    #[inline]
    pub unsafe fn receiver_index() -> i32 { 1 }
}

impl JSCallWithArrayLikeOrSpreadNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_CALL_WITH_ARRAY_LIKE_OR_SPREAD_NODE_VTABLE));
        // DCHECK(IsExpectedOpcode<kOpcodes...>(node->opcode()));
        this
    }

    #[inline]
    pub unsafe fn parameters(&self) -> Ptr<CallParameters> { call_parameters_of(self.node().op()) }

    #[inline]
    pub unsafe fn argument_count(&self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        self.parameters().arity_without_implicit_args()
    }
}

impl JSCallWithArrayLikeNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_CALL_NODE_BASE_999_VTABLE));
        // DCHECK(IsExpectedOpcode<kOpcodes...>(node->opcode()));
        this
    }
}

impl<const OPCODES0: i32> JSCallNodeBase<OPCODES0> {
    #[inline]
    pub unsafe fn parameters(&self) -> Ptr<CallParameters> { call_parameters_of(self.node().op()) }

    #[inline]
    pub unsafe fn target(&self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }

    #[inline]
    pub unsafe fn target_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn receiver(&self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }

    #[inline]
    pub unsafe fn argument_count(&self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        self.parameters().arity_without_implicit_args()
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
        slots: JSCallWithSpreadNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
    },));

pub type JSCallNodeVtable = JSCallNodeBaseVtable<997>;

pub static JS_CALL_NODE_BASE_997_VTABLE: rt::Const<(rt::VTable<JSCallNodeVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSCallNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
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
    slots: JSCallWithArrayLikeOrSpreadNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
},));

pub type JSCallWithArrayLikeNodeVtable = JSCallNodeBaseVtable<999>;

pub static JS_CALL_NODE_BASE_999_VTABLE: rt::Const<(rt::VTable<JSCallWithArrayLikeNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSCallWithArrayLikeNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmCallNode {
    pub base: JSCallOrConstructNode,
}

rt::derives!(JSWasmCallNode, base: JSCallOrConstructNode);

impl JSWasmCallNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_WASM_CALL_NODE_VTABLE));
        rt::dcheck!(matches!(node.opcode(), IrOpcodeValue::JSWasmCall));
        this
    }

    #[inline]
    pub unsafe fn parameters(&self) -> Ptr<JSWasmCallParameters> {
        op_parameter::<JSWasmCallParameters, OpEqualTo<JSWasmCallParameters>, OpHash<JSWasmCallParameters>>(
            self.node().op(),
        )
    }

    #[inline]
    pub unsafe fn receiver_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn target_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn argument_count(&self) -> i32 {
        // Note: The count reported by this function depends only on the parameter
        // count, thus adding/removing inputs will not affect it.
        self.parameters().arity_without_implicit_args()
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
    slots: JSWasmCallNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructNodeBase<const OPCODE: i32> {
    pub base: JSCallOrConstructNode,
}

rt::derives!([const OPCODE: i32] JSConstructNodeBase<OPCODE>, base: JSCallOrConstructNode);

pub type JSConstructForwardAllArgsNode = JSConstructNodeBase<1003>;

pub type JSConstructNode = JSConstructNodeBase<1004>;

pub type JSConstructWithArrayLikeNode = JSConstructNodeBase<1005>;

pub type JSConstructWithSpreadNode = JSConstructNodeBase<1006>;

impl JSConstructForwardAllArgsNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_CONSTRUCT_NODE_BASE_1003_VTABLE));
        // DCHECK_EQ(kOpcode, node->opcode());
        this
    }
}

impl JSConstructNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_CONSTRUCT_NODE_BASE_1004_VTABLE));
        // DCHECK_EQ(kOpcode, node->opcode());
        this
    }

    #[inline]
    pub unsafe fn new_target_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn target_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn new_target(&self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.base.base.base.node(), 1))
    }
}

impl JSConstructWithArrayLikeNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_CONSTRUCT_NODE_BASE_1005_VTABLE));
        // DCHECK_EQ(kOpcode, node->opcode());
        this
    }
}

impl JSConstructWithSpreadNode {
    #[inline]
    pub unsafe fn new(node: Ptr<Node>) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.vptr = Ptr::new(rt::table!(JS_CONSTRUCT_NODE_BASE_1006_VTABLE));
        // DCHECK_EQ(kOpcode, node->opcode());
        this
    }
}

impl<const OPCODE: i32> JSConstructNodeBase<OPCODE> {
    #[inline]
    pub unsafe fn parameters(&self) -> Ptr<ConstructParameters> { construct_parameters_of(self.node().op()) }

    #[inline]
    pub unsafe fn target(&self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }

    #[inline]
    pub unsafe fn argument_count(&self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        self.parameters().arity_without_implicit_args()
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
        slots: JSConstructForwardAllArgsNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
    },));

pub type JSConstructNodeVtable = JSConstructNodeBaseVtable<1004>;

pub static JS_CONSTRUCT_NODE_BASE_1004_VTABLE: rt::Const<(rt::VTable<JSConstructNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSConstructNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
    },));

pub type JSConstructWithArrayLikeNodeVtable = JSConstructNodeBaseVtable<1005>;

pub static JS_CONSTRUCT_NODE_BASE_1005_VTABLE: rt::Const<(rt::VTable<JSConstructWithArrayLikeNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSConstructWithArrayLikeNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
    },));

pub type JSConstructWithSpreadNodeVtable = JSConstructNodeBaseVtable<1006>;

pub static JS_CONSTRUCT_NODE_BASE_1006_VTABLE: rt::Const<(rt::VTable<JSConstructWithSpreadNodeVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: JSConstructWithSpreadNodeVtable { argument_count: |p0| unsafe { (*p0).argument_count() } },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadNamedNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSLoadNamedNode, base: JSNodeWrapperBase);

impl JSLoadNamedNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSLoadNamed, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<NamedAccess> { named_access_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn object(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadNamedFromSuperNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSLoadNamedFromSuperNode, base: JSNodeWrapperBase);

impl JSLoadNamedFromSuperNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSLoadNamedFromSuper, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<NamedAccess> { named_access_of(self.node().op()) }

    #[inline]
    pub unsafe fn home_object_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn home_object(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetNamedPropertyNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSSetNamedPropertyNode, base: JSNodeWrapperBase);

impl JSSetNamedPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSSetNamedProperty, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<NamedAccess> { named_access_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineNamedOwnPropertyNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSDefineNamedOwnPropertyNode, base: JSNodeWrapperBase);

impl JSDefineNamedOwnPropertyNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSDefineNamedOwnProperty, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<DefineNamedOwnPropertyParameters> {
        define_named_own_property_parameters_of(self.node().op())
    }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 2 }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStoreGlobalNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSStoreGlobalNode, base: JSNodeWrapperBase);

impl JSStoreGlobalNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSStoreGlobal, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<StoreGlobalParameters> { store_global_parameters_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 1 }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadGlobalNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSLoadGlobalNode, base: JSNodeWrapperBase);

impl JSLoadGlobalNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSLoadGlobal, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<LoadGlobalParameters> { load_global_parameters_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_vector_index() -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateEmptyLiteralArrayNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSCreateEmptyLiteralArrayNode, base: JSNodeWrapperBase);

impl JSCreateEmptyLiteralArrayNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSCreateEmptyLiteralArray, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<FeedbackParameter> { feedback_parameter_of(self.node().op()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineKeyedOwnPropertyInLiteralNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSDefineKeyedOwnPropertyInLiteralNode, base: JSNodeWrapperBase);

impl JSDefineKeyedOwnPropertyInLiteralNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSDefineKeyedOwnPropertyInLiteral, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<FeedbackParameter> { feedback_parameter_of(self.node().op()) }

    #[inline]
    pub unsafe fn flags(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 3))
    }

    #[inline]
    pub unsafe fn name(self) -> TNode<Object> { TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1)) }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStoreInArrayLiteralNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSStoreInArrayLiteralNode, base: JSNodeWrapperBase);

impl JSStoreInArrayLiteralNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSStoreInArrayLiteral, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<FeedbackParameter> { feedback_parameter_of(self.node().op()) }

    #[inline]
    pub unsafe fn index(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateClosureNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSCreateClosureNode, base: JSNodeWrapperBase);

impl JSCreateClosureNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSCreateClosure, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn shared_info(self) -> SharedFunctionInfoRef { shared_function_info_of(self.node().op()) }

    #[inline]
    pub unsafe fn feedback_cell(self) -> TNode<FeedbackCell> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForInPrepareNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSForInPrepareNode, base: JSNodeWrapperBase);

impl JSForInPrepareNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSForInPrepare, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<ForInParameters> { for_in_parameters_of(self.node().op()) }

    #[inline]
    pub unsafe fn enumerator(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForInNextNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSForInNextNode, base: JSNodeWrapperBase);

impl JSForInNextNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSForInNext, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn parameters(self) -> Ptr<ForInParameters> { for_in_parameters_of(self.node().op()) }

    #[inline]
    pub unsafe fn cache_array(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }

    #[inline]
    pub unsafe fn cache_type(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 2))
    }

    #[inline]
    pub unsafe fn index(self) -> TNode<Smi> { TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 3)) }

    #[inline]
    pub unsafe fn receiver(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFindNonDefaultConstructorOrConstructNode {
    pub base: JSNodeWrapperBase,
}

rt::derives!(JSFindNonDefaultConstructorOrConstructNode, base: JSNodeWrapperBase);

impl JSFindNonDefaultConstructorOrConstructNode {
    #[inline]
    // DCHECK_EQ(IrOpcode::JSFindNonDefaultConstructorOrConstruct, node->opcode());
    pub unsafe fn new(node: Ptr<Node>) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn new_target(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 1))
    }

    #[inline]
    pub unsafe fn this_function(self) -> TNode<Object> {
        TNode::unchecked_cast(NodeProperties::get_value_input(self.node(), 0))
    }
}

pub unsafe fn address_or_null(ref_: OptionalAllocationSiteRef) -> usize {
    if !ref_.has_value() {
        return NULL_ADDRESS;
    }
    Ptr::to(&mut ref_.arrow()).arrow().object().base.address()
}

/// Avoids template definitions in the .cc file.
pub unsafe fn undefined_constant(jsgraph: Ptr<JSGraph>) -> TNode<Oddball> {
    TNode::unchecked_cast(jsgraph.undefined_constant().to_node_ptr())
}

impl JSCreateClosureNode {
    pub unsafe fn get_feedback_cell_ref_checked(&self, broker: Ptr<JSHeapBroker>) -> FeedbackCellRef {
        let m = HeapObjectMatcher::new(self.feedback_cell().to_node_ptr());
        check!(m.has_resolved_value(), c"m.HasResolvedValue()");
        make_ref_handle(broker, cast::<FeedbackCell, HeapObject, _, Handle_2<FeedbackCell>>(*m.resolved_value()))
    }
}

pub unsafe fn print_call_frequency(os: Ptr<ostream>, f: Ptr<CallFrequency>) -> Ptr<ostream> {
    if f.is_unknown() {
        return print_str(os, c"unknown".p());
    }
    os.shl_f32(f.value())
}

pub unsafe fn print_construct_forward_varargs_parameters(
    os: Ptr<ostream>,
    p: Ptr<ConstructForwardVarargsParameters>,
) -> Ptr<ostream> {
    print_str(os.shl_usize(p.arity()), c", ".p()).shl_u32(p.start_index())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<ConstructForwardVarargsParameters>>: op_shl(os: Self, p: Ptr<ConstructForwardVarargsParameters>) -> Self = print_construct_forward_varargs_parameters);

// DCHECK_EQ(IrOpcode::JSConstructForwardVarargs, op->opcode());
pub unsafe fn construct_forward_varargs_parameters_of(op: Ptr<Operator>) -> Ptr<ConstructForwardVarargsParameters> {
    op_parameter::<
        ConstructForwardVarargsParameters,
        OpEqualTo<ConstructForwardVarargsParameters>,
        OpHash<ConstructForwardVarargsParameters>,
    >(op)
}

pub unsafe fn eq(lhs: Ptr<ConstructParameters>, rhs: Ptr<ConstructParameters>) -> bool {
    lhs.arity() == rhs.arity()
        && (*lhs.frequency()).eq(rhs.frequency())
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(Ptr<ConstructParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq);

pub unsafe fn ne(lhs: Ptr<ConstructParameters>, rhs: Ptr<ConstructParameters>) -> bool { !eq(lhs, rhs) }

pub unsafe fn hash_value_construct_parameters(p: Ptr<ConstructParameters>) -> usize {
    hash_combine_usize::<_, CallFrequency, _>(
        p.arity(),
        p.frequency(),
        Ptr::to(&mut rt::zeroed!(FeedbackSourceHash).call(p.feedback())),
    )
}

rt::forward!(Ptr<ConstructParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_construct_parameters);

pub unsafe fn print_construct_parameters(os: Ptr<ostream>, p: Ptr<ConstructParameters>) -> Ptr<ostream> {
    print_call_frequency(print_str(os.shl_u32(p.arity()), c", ".p()), p.frequency())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<ConstructParameters>>: op_shl(os: Self, p: Ptr<ConstructParameters>) -> Self = print_construct_parameters);

// DCHECK(op->opcode() == IrOpcode::JSConstruct || op->opcode() == IrOpcode::JSConstructWithArrayLike ||
//     op->opcode() == IrOpcode::JSConstructWithSpread || op->opcode() ==
//     IrOpcode::JSConstructForwardAllArgs);
pub unsafe fn construct_parameters_of(op: Ptr<Operator>) -> Ptr<ConstructParameters> {
    op_parameter::<ConstructParameters, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(op)
}

pub unsafe fn print_call_parameters(os: Ptr<ostream>, p: Ptr<CallParameters>) -> Ptr<ostream> {
    print_call_feedback_relation(
        print_str(
            print_speculation_mode(
                print_str(
                    print_convert_receiver_mode(
                        print_str(
                            print_call_frequency(print_str(os.shl_usize(p.arity()), c", ".p()), p.frequency()),
                            c", ".p(),
                        ),
                        p.convert_mode(),
                    ),
                    c", ".p(),
                ),
                p.speculation_mode(),
            ),
            c", ".p(),
        ),
        p.feedback_relation(),
    )
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CallParameters>>: op_shl(os: Self, p: Ptr<CallParameters>) -> Self = print_call_parameters);

// DCHECK(op->opcode() == IrOpcode::JSCall || op->opcode() == IrOpcode::JSCallWithArrayLike || op->opcode()
//     == IrOpcode::JSCallWithSpread);
pub unsafe fn call_parameters_of(op: Ptr<Operator>) -> Ptr<CallParameters> {
    op_parameter::<CallParameters, OpEqualTo<CallParameters>, OpHash<CallParameters>>(op)
}

pub unsafe fn print_call_forward_varargs_parameters(
    os: Ptr<ostream>,
    p: Ptr<CallForwardVarargsParameters>,
) -> Ptr<ostream> {
    print_str(os.shl_usize(p.arity()), c", ".p()).shl_u32(p.start_index())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CallForwardVarargsParameters>>: op_shl(os: Self, p: Ptr<CallForwardVarargsParameters>) -> Self = print_call_forward_varargs_parameters);

// DCHECK_EQ(IrOpcode::JSCallForwardVarargs, op->opcode());
pub unsafe fn call_forward_varargs_parameters_of(op: Ptr<Operator>) -> Ptr<CallForwardVarargsParameters> {
    op_parameter::<
        CallForwardVarargsParameters,
        OpEqualTo<CallForwardVarargsParameters>,
        OpHash<CallForwardVarargsParameters>,
    >(op)
}

pub unsafe fn eq_call_runtime_parameters(lhs: Ptr<CallRuntimeParameters>, rhs: Ptr<CallRuntimeParameters>) -> bool {
    lhs.id() == rhs.id() && lhs.arity() == rhs.arity()
}

rt::forward!(Ptr<CallRuntimeParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_call_runtime_parameters);

pub unsafe fn ne_call_runtime_parameters(lhs: Ptr<CallRuntimeParameters>, rhs: Ptr<CallRuntimeParameters>) -> bool {
    !eq_call_runtime_parameters(lhs, rhs)
}

pub unsafe fn hash_value_call_runtime_parameters(p: Ptr<CallRuntimeParameters>) -> usize {
    hash_combine_with_2_args(p.id(), Ptr::to(&mut p.arity()))
}

rt::forward!(Ptr<CallRuntimeParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_call_runtime_parameters);

pub unsafe fn print_call_runtime_parameters(os: Ptr<ostream>, p: Ptr<CallRuntimeParameters>) -> Ptr<ostream> {
    print_str(print_function_id(os, p.id()), c", ".p()).shl_usize(p.arity())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CallRuntimeParameters>>: op_shl(os: Self, p: Ptr<CallRuntimeParameters>) -> Self = print_call_runtime_parameters);

// DCHECK_EQ(IrOpcode::JSCallRuntime, op->opcode());
pub unsafe fn call_runtime_parameters_of(op: Ptr<Operator>) -> Ptr<CallRuntimeParameters> {
    op_parameter::<CallRuntimeParameters, OpEqualTo<CallRuntimeParameters>, OpHash<CallRuntimeParameters>>(op)
}

impl ContextAccess {
    pub unsafe fn construct(&self, depth: usize, index: usize, immutable: bool) {
        self.m().immutable_and_depth = <BitField<bool, 0, 1>>::encode::<{ BIT_FIELD_SHIFT_0 }>(immutable)
            | BitField::<u32, 1, 31, u32>::encode::<{ BitField::<u32, 1, 31, u32>::MAX }, { BIT_FIELD_SHIFT_1 }>(
                depth as u32,
            );
        self.m().index = index as u32;
        let _cmp = depth
            == BitField::<u32, 1, 31, u32>::decode::<{ BIT_FIELD_MASK_1 }, { BIT_FIELD_SHIFT_1 }>(
                self.immutable_and_depth,
            ) as usize;
        rt::check!(_cmp, v8_fatal, c"depth == DepthField::decode(immutable_and_depth_)");
        rt::dcheck!(index <= u32::MAX as usize);
    }
}

pub unsafe fn eq_context_access(lhs: Ptr<ContextAccess>, rhs: Ptr<ContextAccess>) -> bool {
    lhs.depth() == rhs.depth() && lhs.index() == rhs.index() && lhs.immutable() == rhs.immutable()
}

rt::forward!(Ptr<ContextAccess> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_context_access);

pub unsafe fn ne_context_access(lhs: Ptr<ContextAccess>, rhs: Ptr<ContextAccess>) -> bool {
    !eq_context_access(lhs, rhs)
}

pub unsafe fn hash_value_context_access(access: Ptr<ContextAccess>) -> usize {
    hash_combine_with_3_args(access.depth(), Ptr::to(&mut access.index()), Ptr::to(&mut access.immutable()))
}

rt::forward!(Ptr<ContextAccess> as HashValueWithValue: hash_value(access: Self) -> usize = hash_value_context_access);

pub unsafe fn print_context_access(os: Ptr<ostream>, access: Ptr<ContextAccess>) -> Ptr<ostream> {
    print_str(print_str(os.shl_usize(access.depth()), c", ".p()).shl_usize(access.index()), c", ".p())
        .shl_bool(access.immutable())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<ContextAccess>>: op_shl(os: Self, access: Ptr<ContextAccess>) -> Self = print_context_access);

// DCHECK(op->opcode() == IrOpcode::JSLoadContextNoCell || op->opcode() == IrOpcode::JSLoadContext ||
//     op->opcode() == IrOpcode::JSStoreContextNoCell || op->opcode() == IrOpcode::JSStoreContext);
pub unsafe fn context_access_of(op: Ptr<Operator>) -> Ptr<ContextAccess> {
    op_parameter::<ContextAccess, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(op)
}

pub unsafe fn eq_create_function_context_parameters(
    lhs: Ptr<CreateFunctionContextParameters>,
    rhs: Ptr<CreateFunctionContextParameters>,
) -> bool {
    lhs.scope_info.object().base.location() == rhs.scope_info.object().base.location()
        && lhs.slot_count() == rhs.slot_count()
        && lhs.scope_type() == rhs.scope_type()
}

rt::forward!(Ptr<CreateFunctionContextParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_create_function_context_parameters);

pub unsafe fn ne_create_function_context_parameters(
    lhs: Ptr<CreateFunctionContextParameters>,
    rhs: Ptr<CreateFunctionContextParameters>,
) -> bool {
    !eq_create_function_context_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_function_context_parameters(parameters: Ptr<CreateFunctionContextParameters>) -> usize {
    hash_combine_i32(
        parameters.scope_info.object().base.location(),
        Ptr::to(&mut parameters.slot_count()),
        Ptr::to(&mut (parameters.scope_type() as i32)),
    )
}

rt::forward!(Ptr<CreateFunctionContextParameters> as HashValueWithValue: hash_value(parameters: Self) -> usize = hash_value_create_function_context_parameters);

pub unsafe fn print_create_function_context_parameters(
    os: Ptr<ostream>,
    parameters: Ptr<CreateFunctionContextParameters>,
) -> Ptr<ostream> {
    print_scope_type(print_str(os.shl_i32(parameters.slot_count()), c", ".p()), parameters.scope_type())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CreateFunctionContextParameters>>: op_shl(os: Self, parameters: Ptr<CreateFunctionContextParameters>) -> Self = print_create_function_context_parameters);

// DCHECK_EQ(IrOpcode::JSCreateFunctionContext, op->opcode());
pub unsafe fn create_function_context_parameters_of(op: Ptr<Operator>) -> Ptr<CreateFunctionContextParameters> {
    op_parameter::<
        CreateFunctionContextParameters,
        OpEqualTo<CreateFunctionContextParameters>,
        OpHash<CreateFunctionContextParameters>,
    >(op)
}

pub unsafe fn eq_define_named_own_property_parameters(
    lhs: Ptr<DefineNamedOwnPropertyParameters>,
    rhs: Ptr<DefineNamedOwnPropertyParameters>,
) -> bool {
    lhs.in_literal() == rhs.in_literal()
        && lhs.name.object().base.location() == rhs.name.object().base.location()
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(Ptr<DefineNamedOwnPropertyParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_define_named_own_property_parameters);

pub unsafe fn ne_define_named_own_property_parameters(
    lhs: Ptr<DefineNamedOwnPropertyParameters>,
    rhs: Ptr<DefineNamedOwnPropertyParameters>,
) -> bool {
    !eq_define_named_own_property_parameters(lhs, rhs)
}

pub unsafe fn hash_value_define_named_own_property_parameters(p: Ptr<DefineNamedOwnPropertyParameters>) -> usize {
    hash_combine_usize(
        p.in_literal(),
        p.name.object().base.location(),
        Ptr::to(&mut rt::zeroed!(FeedbackSourceHash).call(p.feedback())),
    )
}

rt::forward!(Ptr<DefineNamedOwnPropertyParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_define_named_own_property_parameters);

pub unsafe fn print_define_named_own_property_parameters(
    os: Ptr<ostream>,
    p: Ptr<DefineNamedOwnPropertyParameters>,
) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(p.name.object().deref().base.base)))
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<DefineNamedOwnPropertyParameters>>: op_shl(os: Self, p: Ptr<DefineNamedOwnPropertyParameters>) -> Self = print_define_named_own_property_parameters);

// DCHECK_EQ(IrOpcode::JSDefineNamedOwnProperty, op->opcode());
pub unsafe fn define_named_own_property_parameters_of(op: Ptr<Operator>) -> Ptr<DefineNamedOwnPropertyParameters> {
    op_parameter::<
        DefineNamedOwnPropertyParameters,
        OpEqualTo<DefineNamedOwnPropertyParameters>,
        OpHash<DefineNamedOwnPropertyParameters>,
    >(op)
}

pub unsafe fn eq_feedback_parameter(lhs: Ptr<FeedbackParameter>, rhs: Ptr<FeedbackParameter>) -> bool {
    feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(Ptr<FeedbackParameter> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_feedback_parameter);

pub unsafe fn ne_feedback_parameter(lhs: Ptr<FeedbackParameter>, rhs: Ptr<FeedbackParameter>) -> bool {
    !eq_feedback_parameter(lhs, rhs)
}

pub unsafe fn hash_value_feedback_parameter(p: Ptr<FeedbackParameter>) -> usize {
    rt::zeroed!(FeedbackSourceHash).call(p.feedback())
}

rt::forward!(Ptr<FeedbackParameter> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_feedback_parameter);

pub unsafe fn print_feedback_parameter(os: Ptr<ostream>, p: Ptr<FeedbackParameter>) -> Ptr<ostream> {
    print_feedback_source(os, p.feedback())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<FeedbackParameter>>: op_shl(os: Self, p: Ptr<FeedbackParameter>) -> Self = print_feedback_parameter);

// DCHECK(JSOperator::is_binary_with_feedback(op->opcode()) || op->opcode() ==
//     IrOpcode::JSCreateEmptyLiteralArray || op->opcode() == IrOpcode::JSInstanceOf || op->opcode() ==
//     IrOpcode::JSDefineKeyedOwnPropertyInLiteral || op->opcode() == IrOpcode::JSStoreInArrayLiteral);
pub unsafe fn feedback_parameter_of(op: Ptr<Operator>) -> Ptr<FeedbackParameter> {
    op_parameter::<FeedbackParameter, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(op)
}

pub unsafe fn eq_embedded_hint_parameter(lhs: Ptr<EmbeddedHintParameter>, rhs: Ptr<EmbeddedHintParameter>) -> bool {
    eq_variant(lhs.hint(), rhs.hint())
}

rt::forward!(Ptr<EmbeddedHintParameter> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_embedded_hint_parameter);

pub unsafe fn ne_embedded_hint_parameter(lhs: Ptr<EmbeddedHintParameter>, rhs: Ptr<EmbeddedHintParameter>) -> bool {
    !eq_embedded_hint_parameter(lhs, rhs)
}

pub unsafe fn hash_value_embedded_hint_parameter(p: Ptr<EmbeddedHintParameter>) -> usize {
    visit_monostate(Ptr::to(&mut HashValueClosure { _empty: 0 }), p.hint())
}

rt::forward!(Ptr<EmbeddedHintParameter> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_embedded_hint_parameter);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashValueClosure {
    pub _empty: u8,
}

impl HashValueClosure {
    #[inline]
    pub unsafe fn call_monostate(&self, hint: monostate) -> usize { 0 }

    #[inline]
    pub unsafe fn call_binary_operation_hint(&self, hint: BinaryOperationHint) -> usize { hint as usize }

    #[inline]
    pub unsafe fn call_compare_operation_hint(&self, hint: CompareOperationHint) -> usize { hint as usize }
}

rt::forward!(HashValueClosure as CallWithHint<monostate>: call(&self, hint: monostate) -> usize = Self::call_monostate);
rt::forward!(HashValueClosure as CallWithHint<BinaryOperationHint>: call(&self, hint: BinaryOperationHint) -> usize = Self::call_binary_operation_hint);
rt::forward!(HashValueClosure as CallWithHint<CompareOperationHint>: call(&self, hint: CompareOperationHint) -> usize = Self::call_compare_operation_hint);

pub unsafe fn print_embedded_hint_parameter(os: Ptr<ostream>, p: Ptr<EmbeddedHintParameter>) -> Ptr<ostream> {
    visit_print_embedded_hint_parameter_closure(Ptr::to(&mut PrintEmbeddedHintParameterClosure { os }), p.hint());
    os
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<EmbeddedHintParameter>>: op_shl(os: Self, p: Ptr<EmbeddedHintParameter>) -> Self = print_embedded_hint_parameter);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintEmbeddedHintParameterClosure {
    pub os: Ptr<ostream>,
}

impl PrintEmbeddedHintParameterClosure {
    #[inline]
    pub unsafe fn call_monostate(&self, hint: monostate) { print_str(self.os, c"Invalid".p()); }

    #[inline]
    pub unsafe fn call<hint_auto: Copy>(&self, hint: hint_auto)
    where
        Ptr<ostream>: OpShl<hint_auto>,
    {
        <Ptr<ostream> as OpShl<hint_auto>>::op_shl(self.os, hint);
    }
}

pub trait OpShl<T>: Sized {
    unsafe fn op_shl(os: Ptr<ostream>, hint: T) -> Ptr<ostream>;
}

// DCHECK(JSOperator::IsBinaryWithEmbeddedFeedback(op->opcode()) ||
//     JSOperator::IsUnaryWithEmbeddedFeedback(op->opcode()));
pub unsafe fn embedded_hint_parameter_of(op: Ptr<Operator>) -> Ptr<EmbeddedHintParameter> {
    op_parameter::<EmbeddedHintParameter, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(op)
}

pub unsafe fn eq_named_access(lhs: Ptr<NamedAccess>, rhs: Ptr<NamedAccess>) -> bool {
    lhs.name.object().base.location() == rhs.name.object().base.location()
        && lhs.language_mode() == rhs.language_mode()
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(Ptr<NamedAccess> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_named_access);

pub unsafe fn ne_named_access(lhs: Ptr<NamedAccess>, rhs: Ptr<NamedAccess>) -> bool { !eq_named_access(lhs, rhs) }

pub unsafe fn hash_value_named_access(p: Ptr<NamedAccess>) -> usize {
    hash_combine_with_3_args(
        p.name.object().base.location(),
        Ptr::to(&mut p.language_mode()),
        Ptr::to(&mut rt::zeroed!(FeedbackSourceHash).call(p.feedback())),
    )
}

rt::forward!(Ptr<NamedAccess> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_named_access);

pub unsafe fn print_named_access(os: Ptr<ostream>, p: Ptr<NamedAccess>) -> Ptr<ostream> {
    print_language_mode(
        print_str(print_brief(os, Ptr::to(&mut Brief::new(p.name.object().deref().base.base))), c", ".p()),
        p.language_mode(),
    )
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<NamedAccess>>: op_shl(os: Self, p: Ptr<NamedAccess>) -> Self = print_named_access);

// DCHECK(op->opcode() == IrOpcode::JSLoadNamed || op->opcode() == IrOpcode::JSLoadNamedFromSuper ||
//     op->opcode() == IrOpcode::JSSetNamedProperty);
pub unsafe fn named_access_of(op: Ptr<Operator>) -> Ptr<NamedAccess> {
    op_parameter::<NamedAccess, OpEqualTo<NamedAccess>, OpHash<NamedAccess>>(op)
}

pub unsafe fn print_property_access(os: Ptr<ostream>, p: Ptr<PropertyAccess>) -> Ptr<ostream> {
    print_feedback_source(print_str(print_language_mode(os, p.language_mode()), c", ".p()), p.feedback())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<PropertyAccess>>: op_shl(os: Self, p: Ptr<PropertyAccess>) -> Self = print_property_access);

pub unsafe fn eq_property_access(lhs: Ptr<PropertyAccess>, rhs: Ptr<PropertyAccess>) -> bool {
    lhs.language_mode() == rhs.language_mode() && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(Ptr<PropertyAccess> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_property_access);

pub unsafe fn ne_property_access(lhs: Ptr<PropertyAccess>, rhs: Ptr<PropertyAccess>) -> bool {
    !eq_property_access(lhs, rhs)
}

// DCHECK(op->opcode() == IrOpcode::JSHasProperty || op->opcode() == IrOpcode::JSLoadProperty || op->opcode()
//     == IrOpcode::JSSetKeyedProperty || op->opcode() == IrOpcode::JSDefineKeyedOwnProperty);
pub unsafe fn property_access_of(op: Ptr<Operator>) -> Ptr<PropertyAccess> {
    op_parameter::<PropertyAccess, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(op)
}

pub unsafe fn hash_value_property_access(p: Ptr<PropertyAccess>) -> usize {
    hash_combine_with_2_args_2(p.language_mode(), rt::zeroed!(FeedbackSourceHash).call(p.feedback()))
}

rt::forward!(Ptr<PropertyAccess> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_property_access);

pub unsafe fn eq_create_generator_object_parameters(
    lhs: Ptr<CreateGeneratorObjectParameters>,
    rhs: Ptr<CreateGeneratorObjectParameters>,
) -> bool {
    lhs.bytecode_array.base.location() == rhs.bytecode_array.base.location()
}

rt::forward!(Ptr<CreateGeneratorObjectParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_create_generator_object_parameters);

pub unsafe fn ne_create_generator_object_parameters(
    lhs: Ptr<CreateGeneratorObjectParameters>,
    rhs: Ptr<CreateGeneratorObjectParameters>,
) -> bool {
    !eq_create_generator_object_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_generator_object_parameters(p: Ptr<CreateGeneratorObjectParameters>) -> usize {
    hash_combine_with_arg(p.bytecode_array.base.location())
}

rt::forward!(Ptr<CreateGeneratorObjectParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_create_generator_object_parameters);

pub unsafe fn print_create_generator_object_parameters(
    os: Ptr<ostream>,
    p: Ptr<CreateGeneratorObjectParameters>,
) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(p.bytecode_array.deref().base.base)))
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CreateGeneratorObjectParameters>>: op_shl(os: Self, p: Ptr<CreateGeneratorObjectParameters>) -> Self = print_create_generator_object_parameters);

// DCHECK_EQ(IrOpcode::JSCreateGeneratorObject, op->opcode());
pub unsafe fn create_generator_object_parameters_of(op: Ptr<Operator>) -> Ptr<CreateGeneratorObjectParameters> {
    op_parameter::<
        CreateGeneratorObjectParameters,
        OpEqualTo<CreateGeneratorObjectParameters>,
        OpHash<CreateGeneratorObjectParameters>,
    >(op)
}

pub unsafe fn eq_load_global_parameters(lhs: Ptr<LoadGlobalParameters>, rhs: Ptr<LoadGlobalParameters>) -> bool {
    lhs.name.object().base.location() == rhs.name.object().base.location()
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
        && lhs.typeof_mode() == rhs.typeof_mode()
}

rt::forward!(Ptr<LoadGlobalParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_load_global_parameters);

pub unsafe fn ne_load_global_parameters(lhs: Ptr<LoadGlobalParameters>, rhs: Ptr<LoadGlobalParameters>) -> bool {
    !eq_load_global_parameters(lhs, rhs)
}

pub unsafe fn hash_value_load_global_parameters(p: Ptr<LoadGlobalParameters>) -> usize {
    hash_combine(p.name.object().base.location(), Ptr::to(&mut (p.typeof_mode() as i32)))
}

rt::forward!(Ptr<LoadGlobalParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_load_global_parameters);

pub unsafe fn print_load_global_parameters(os: Ptr<ostream>, p: Ptr<LoadGlobalParameters>) -> Ptr<ostream> {
    print_str(print_brief(os, Ptr::to(&mut Brief::new(p.name.object().deref().base.base))), c", ".p())
        .shl_i32(p.typeof_mode() as i32)
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<LoadGlobalParameters>>: op_shl(os: Self, p: Ptr<LoadGlobalParameters>) -> Self = print_load_global_parameters);

// DCHECK_EQ(IrOpcode::JSLoadGlobal, op->opcode());
pub unsafe fn load_global_parameters_of(op: Ptr<Operator>) -> Ptr<LoadGlobalParameters> {
    op_parameter::<LoadGlobalParameters, OpEqualTo<LoadGlobalParameters>, OpHash<LoadGlobalParameters>>(op)
}

pub unsafe fn eq_store_global_parameters(lhs: Ptr<StoreGlobalParameters>, rhs: Ptr<StoreGlobalParameters>) -> bool {
    lhs.language_mode() == rhs.language_mode()
        && lhs.name.object().base.location() == rhs.name.object().base.location()
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(Ptr<StoreGlobalParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_store_global_parameters);

pub unsafe fn ne_store_global_parameters(lhs: Ptr<StoreGlobalParameters>, rhs: Ptr<StoreGlobalParameters>) -> bool {
    !eq_store_global_parameters(lhs, rhs)
}

pub unsafe fn hash_value_store_global_parameters(p: Ptr<StoreGlobalParameters>) -> usize {
    hash_combine_usize(
        p.language_mode(),
        p.name.object().base.location(),
        Ptr::to(&mut rt::zeroed!(FeedbackSourceHash).call(p.feedback())),
    )
}

rt::forward!(Ptr<StoreGlobalParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_store_global_parameters);

pub unsafe fn print_store_global_parameters(os: Ptr<ostream>, p: Ptr<StoreGlobalParameters>) -> Ptr<ostream> {
    print_brief(
        print_str(print_language_mode(os, p.language_mode()), c", ".p()),
        Ptr::to(&mut Brief::new(p.name.object().deref().base.base)),
    )
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<StoreGlobalParameters>>: op_shl(os: Self, p: Ptr<StoreGlobalParameters>) -> Self = print_store_global_parameters);

// DCHECK_EQ(IrOpcode::JSStoreGlobal, op->opcode());
pub unsafe fn store_global_parameters_of(op: Ptr<Operator>) -> Ptr<StoreGlobalParameters> {
    op_parameter::<StoreGlobalParameters, OpEqualTo<StoreGlobalParameters>, OpHash<StoreGlobalParameters>>(op)
}

/// CreateArgumentsType is used as parameter to JSCreateArguments nodes.
// DCHECK_EQ(IrOpcode::JSCreateArguments, op->opcode());
pub unsafe fn create_arguments_type_of(op: Ptr<Operator>) -> Ptr<CreateArgumentsType> {
    op_parameter::<CreateArgumentsType, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>>(op)
}

pub unsafe fn eq_create_array_parameters(lhs: Ptr<CreateArrayParameters>, rhs: Ptr<CreateArrayParameters>) -> bool {
    lhs.arity() == rhs.arity()
        && address_or_null(lhs.site) == address_or_null(rhs.site)
        && feedback_source::eq(*lhs.call_feedback(), *rhs.call_feedback())
}

rt::forward!(Ptr<CreateArrayParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_create_array_parameters);

pub unsafe fn ne_create_array_parameters(lhs: Ptr<CreateArrayParameters>, rhs: Ptr<CreateArrayParameters>) -> bool {
    !eq_create_array_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_array_parameters(p: Ptr<CreateArrayParameters>) -> usize {
    hash_combine_with_3_args(
        p.arity(),
        Ptr::to(&mut address_or_null(p.site)),
        Ptr::to(&mut rt::zeroed!(FeedbackSourceHash).call(p.feedback.p())),
    )
}

rt::forward!(Ptr<CreateArrayParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_create_array_parameters);

pub unsafe fn print_create_array_parameters(os: Ptr<ostream>, p: Ptr<CreateArrayParameters>) -> Ptr<ostream> {
    os.shl_usize(p.arity());
    if p.site.has_value() {
        print_brief(
            print_str(os, c", ".p()),
            Ptr::to(&mut Brief::new(Ptr::to(&mut p.site.arrow()).arrow().object().deref().base.base)),
        );
    }
    print_feedback_source(print_str(os, c", ".p()), p.call_feedback());
    os
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CreateArrayParameters>>: op_shl(os: Self, p: Ptr<CreateArrayParameters>) -> Self = print_create_array_parameters);

// DCHECK_EQ(IrOpcode::JSCreateArray, op->opcode());
pub unsafe fn create_array_parameters_of(op: Ptr<Operator>) -> Ptr<CreateArrayParameters> {
    op_parameter::<CreateArrayParameters, OpEqualTo<CreateArrayParameters>, OpHash<CreateArrayParameters>>(op)
}

pub unsafe fn eq_create_array_iterator_parameters(
    lhs: Ptr<CreateArrayIteratorParameters>,
    rhs: Ptr<CreateArrayIteratorParameters>,
) -> bool {
    lhs.kind() == rhs.kind()
}

rt::forward!(Ptr<CreateArrayIteratorParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_create_array_iterator_parameters);

pub unsafe fn ne_create_array_iterator_parameters(
    lhs: Ptr<CreateArrayIteratorParameters>,
    rhs: Ptr<CreateArrayIteratorParameters>,
) -> bool {
    !eq_create_array_iterator_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_array_iterator_parameters(p: Ptr<CreateArrayIteratorParameters>) -> usize {
    p.kind() as usize
}

rt::forward!(Ptr<CreateArrayIteratorParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_create_array_iterator_parameters);

pub unsafe fn print_create_array_iterator_parameters(
    os: Ptr<ostream>,
    p: Ptr<CreateArrayIteratorParameters>,
) -> Ptr<ostream> {
    print_iteration_kind(os, p.kind())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CreateArrayIteratorParameters>>: op_shl(os: Self, p: Ptr<CreateArrayIteratorParameters>) -> Self = print_create_array_iterator_parameters);

// DCHECK_EQ(IrOpcode::JSCreateArrayIterator, op->opcode());
pub unsafe fn create_array_iterator_parameters_of(op: Ptr<Operator>) -> Ptr<CreateArrayIteratorParameters> {
    op_parameter::<
        CreateArrayIteratorParameters,
        OpEqualTo<CreateArrayIteratorParameters>,
        OpHash<CreateArrayIteratorParameters>,
    >(op)
}

pub unsafe fn eq_create_collection_iterator_parameters(
    lhs: Ptr<CreateCollectionIteratorParameters>,
    rhs: Ptr<CreateCollectionIteratorParameters>,
) -> bool {
    lhs.collection_kind() == rhs.collection_kind() && lhs.iteration_kind() == rhs.iteration_kind()
}

rt::forward!(Ptr<CreateCollectionIteratorParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_create_collection_iterator_parameters);

pub unsafe fn ne_create_collection_iterator_parameters(
    lhs: Ptr<CreateCollectionIteratorParameters>,
    rhs: Ptr<CreateCollectionIteratorParameters>,
) -> bool {
    !eq_create_collection_iterator_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_collection_iterator_parameters(p: Ptr<CreateCollectionIteratorParameters>) -> usize {
    hash_combine_usize_2(p.collection_kind() as usize, p.iteration_kind() as usize)
}

rt::forward!(Ptr<CreateCollectionIteratorParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_create_collection_iterator_parameters);

pub unsafe fn print_create_collection_iterator_parameters(
    os: Ptr<ostream>,
    p: Ptr<CreateCollectionIteratorParameters>,
) -> Ptr<ostream> {
    print_iteration_kind(print_str(print_collection_kind(os, p.collection_kind()), c", ".p()), p.iteration_kind())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CreateCollectionIteratorParameters>>: op_shl(os: Self, p: Ptr<CreateCollectionIteratorParameters>) -> Self = print_create_collection_iterator_parameters);

// DCHECK_EQ(IrOpcode::JSCreateCollectionIterator, op->opcode());
pub unsafe fn create_collection_iterator_parameters_of(op: Ptr<Operator>) -> Ptr<CreateCollectionIteratorParameters> {
    op_parameter::<
        CreateCollectionIteratorParameters,
        OpEqualTo<CreateCollectionIteratorParameters>,
        OpHash<CreateCollectionIteratorParameters>,
    >(op)
}

pub unsafe fn eq_create_bound_function_parameters(
    lhs: Ptr<CreateBoundFunctionParameters>,
    rhs: Ptr<CreateBoundFunctionParameters>,
) -> bool {
    lhs.arity() == rhs.arity() && lhs.map.object().base.location() == rhs.map.object().base.location()
}

rt::forward!(Ptr<CreateBoundFunctionParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_create_bound_function_parameters);

pub unsafe fn ne_create_bound_function_parameters(
    lhs: Ptr<CreateBoundFunctionParameters>,
    rhs: Ptr<CreateBoundFunctionParameters>,
) -> bool {
    !eq_create_bound_function_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_bound_function_parameters(p: Ptr<CreateBoundFunctionParameters>) -> usize {
    hash_combine_with_2_args(p.arity(), Ptr::to(&mut p.map.object().base.location()))
}

rt::forward!(Ptr<CreateBoundFunctionParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_create_bound_function_parameters);

pub unsafe fn print_create_bound_function_parameters(
    os: Ptr<ostream>,
    p: Ptr<CreateBoundFunctionParameters>,
) -> Ptr<ostream> {
    os.shl_usize(p.arity());
    if !p.map.object().base.is_null() {
        print_brief(print_str(os, c", ".p()), Ptr::to(&mut Brief::new(p.map.object().deref().base.base)));
    }
    os
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CreateBoundFunctionParameters>>: op_shl(os: Self, p: Ptr<CreateBoundFunctionParameters>) -> Self = print_create_bound_function_parameters);

// DCHECK_EQ(IrOpcode::JSCreateBoundFunction, op->opcode());
pub unsafe fn create_bound_function_parameters_of(op: Ptr<Operator>) -> Ptr<CreateBoundFunctionParameters> {
    op_parameter::<
        CreateBoundFunctionParameters,
        OpEqualTo<CreateBoundFunctionParameters>,
        OpHash<CreateBoundFunctionParameters>,
    >(op)
}

pub unsafe fn eq_get_template_object_parameters(
    lhs: Ptr<GetTemplateObjectParameters>,
    rhs: Ptr<GetTemplateObjectParameters>,
) -> bool {
    lhs.description.object().base.location() == rhs.description.object().base.location()
        && lhs.shared.object().base.location() == rhs.shared.object().base.location()
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
}

rt::forward!(Ptr<GetTemplateObjectParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_get_template_object_parameters);

pub unsafe fn ne_get_template_object_parameters(
    lhs: Ptr<GetTemplateObjectParameters>,
    rhs: Ptr<GetTemplateObjectParameters>,
) -> bool {
    !eq_get_template_object_parameters(lhs, rhs)
}

pub unsafe fn hash_value_get_template_object_parameters(p: Ptr<GetTemplateObjectParameters>) -> usize {
    hash_combine_with_3_args(
        p.description.object().base.location(),
        Ptr::to(&mut p.shared.object().base.location()),
        Ptr::to(&mut rt::zeroed!(FeedbackSourceHash).call(p.feedback())),
    )
}

rt::forward!(Ptr<GetTemplateObjectParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_get_template_object_parameters);

pub unsafe fn print_get_template_object_parameters(
    os: Ptr<ostream>,
    p: Ptr<GetTemplateObjectParameters>,
) -> Ptr<ostream> {
    print_brief(
        print_str(print_brief(os, Ptr::to(&mut Brief::new(p.description.object().deref().base.base))), c", ".p()),
        Ptr::to(&mut Brief::new(p.shared.object().deref().base.base)),
    )
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<GetTemplateObjectParameters>>: op_shl(os: Self, p: Ptr<GetTemplateObjectParameters>) -> Self = print_get_template_object_parameters);

// DCHECK(op->opcode() == IrOpcode::JSGetTemplateObject);
pub unsafe fn get_template_object_parameters_of(op: Ptr<Operator>) -> Ptr<GetTemplateObjectParameters> {
    op_parameter::<
        GetTemplateObjectParameters,
        OpEqualTo<GetTemplateObjectParameters>,
        OpHash<GetTemplateObjectParameters>,
    >(op)
}

pub unsafe fn eq_create_literal_parameters(
    lhs: Ptr<CreateLiteralParameters>,
    rhs: Ptr<CreateLiteralParameters>,
) -> bool {
    lhs.constant.object().base.location() == rhs.constant.object().base.location()
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
        && lhs.length() == rhs.length()
        && lhs.flags() == rhs.flags()
}

rt::forward!(Ptr<CreateLiteralParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_create_literal_parameters);

pub unsafe fn ne_create_literal_parameters(
    lhs: Ptr<CreateLiteralParameters>,
    rhs: Ptr<CreateLiteralParameters>,
) -> bool {
    !eq_create_literal_parameters(lhs, rhs)
}

pub unsafe fn hash_value_create_literal_parameters(p: Ptr<CreateLiteralParameters>) -> usize {
    hash_combine_usize_ptr(
        p.constant.object().base.location(),
        Ptr::to(&mut rt::zeroed!(FeedbackSourceHash).call(p.feedback())),
        Ptr::to(&mut p.length()),
        Ptr::to(&mut p.flags()),
    )
}

rt::forward!(Ptr<CreateLiteralParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_create_literal_parameters);

pub unsafe fn print_create_literal_parameters(os: Ptr<ostream>, p: Ptr<CreateLiteralParameters>) -> Ptr<ostream> {
    print_str(
        print_str(print_brief(os, Ptr::to(&mut Brief::new(p.constant.object().deref_heap_object().base))), c", ".p())
            .shl_i32(p.length()),
        c", ".p(),
    )
    .shl_i32(p.flags())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CreateLiteralParameters>>: op_shl(os: Self, p: Ptr<CreateLiteralParameters>) -> Self = print_create_literal_parameters);

pub unsafe fn eq_set_prototype_properties_parameters(
    lhs: Ptr<SetPrototypePropertiesParameters>,
    rhs: Ptr<SetPrototypePropertiesParameters>,
) -> bool {
    lhs.constant.object().base.location() == rhs.constant.object().base.location()
        && feedback_source::eq(lhs.source, rhs.source)
}

rt::forward!(Ptr<SetPrototypePropertiesParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_set_prototype_properties_parameters);

pub unsafe fn ne_set_prototype_properties_parameters(
    lhs: Ptr<SetPrototypePropertiesParameters>,
    rhs: Ptr<SetPrototypePropertiesParameters>,
) -> bool {
    !eq_set_prototype_properties_parameters(lhs, rhs)
}

pub unsafe fn hash_value_set_prototype_properties_parameters(p: Ptr<SetPrototypePropertiesParameters>) -> usize {
    hash_combine_with_2_args_2::<_, FeedbackSource, _, _>(p.constant.object().base.location(), p.source.p())
}

rt::forward!(Ptr<SetPrototypePropertiesParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_set_prototype_properties_parameters);

pub unsafe fn print_set_prototype_properties_parameters(
    os: Ptr<ostream>,
    p: Ptr<SetPrototypePropertiesParameters>,
) -> Ptr<ostream> {
    print_feedback_source(
        print_str(print_brief(os, Ptr::to(&mut Brief::new(p.constant.object().deref().base.base))), c"\nslot: ".p()),
        p.source.p(),
    )
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<SetPrototypePropertiesParameters>>: op_shl(os: Self, p: Ptr<SetPrototypePropertiesParameters>) -> Self = print_set_prototype_properties_parameters);

// DCHECK_EQ(IrOpcode::JSSetPrototypeProperties, op->opcode());
pub unsafe fn set_prototype_properties_parameters_of(op: Ptr<Operator>) -> SetPrototypePropertiesParameters {
    *op_parameter::<
        SetPrototypePropertiesParameters,
        OpEqualTo<SetPrototypePropertiesParameters>,
        OpHash<SetPrototypePropertiesParameters>,
    >(op)
}

// DCHECK(op->opcode() == IrOpcode::JSCreateLiteralArray || op->opcode() == IrOpcode::JSCreateLiteralObject
//     || op->opcode() == IrOpcode::JSCreateLiteralRegExp);
pub unsafe fn create_literal_parameters_of(op: Ptr<Operator>) -> Ptr<CreateLiteralParameters> {
    op_parameter::<CreateLiteralParameters, OpEqualTo<CreateLiteralParameters>, OpHash<CreateLiteralParameters>>(op)
}

pub unsafe fn eq_clone_object_parameters(lhs: Ptr<CloneObjectParameters>, rhs: Ptr<CloneObjectParameters>) -> bool {
    feedback_source::eq(*lhs.feedback(), *rhs.feedback()) && lhs.flags() == rhs.flags()
}

rt::forward!(Ptr<CloneObjectParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_clone_object_parameters);

pub unsafe fn ne_clone_object_parameters(lhs: Ptr<CloneObjectParameters>, rhs: Ptr<CloneObjectParameters>) -> bool {
    !eq_clone_object_parameters(lhs, rhs)
}

pub unsafe fn hash_value_clone_object_parameters(p: Ptr<CloneObjectParameters>) -> usize {
    hash_combine(rt::zeroed!(FeedbackSourceHash).call(p.feedback()), Ptr::to(&mut p.flags()))
}

rt::forward!(Ptr<CloneObjectParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_clone_object_parameters);

pub unsafe fn print_clone_object_parameters(os: Ptr<ostream>, p: Ptr<CloneObjectParameters>) -> Ptr<ostream> {
    os.shl_i32(p.flags())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<CloneObjectParameters>>: op_shl(os: Self, p: Ptr<CloneObjectParameters>) -> Self = print_clone_object_parameters);

// DCHECK(op->opcode() == IrOpcode::JSCloneObject);
pub unsafe fn clone_object_parameters_of(op: Ptr<Operator>) -> Ptr<CloneObjectParameters> {
    op_parameter::<CloneObjectParameters, OpEqualTo<CloneObjectParameters>, OpHash<CloneObjectParameters>>(op)
}

pub unsafe fn print_get_iterator_parameters(os: Ptr<ostream>, p: Ptr<GetIteratorParameters>) -> Ptr<ostream> {
    print_feedback_source(print_str(print_feedback_source(os, p.load_feedback()), c", ".p()), p.call_feedback())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<GetIteratorParameters>>: op_shl(os: Self, p: Ptr<GetIteratorParameters>) -> Self = print_get_iterator_parameters);

pub unsafe fn eq_get_iterator_parameters(lhs: Ptr<GetIteratorParameters>, rhs: Ptr<GetIteratorParameters>) -> bool {
    feedback_source::eq(*lhs.load_feedback(), *rhs.load_feedback())
        && feedback_source::eq(*lhs.call_feedback(), *rhs.call_feedback())
}

rt::forward!(Ptr<GetIteratorParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_get_iterator_parameters);

pub unsafe fn ne_get_iterator_parameters(lhs: Ptr<GetIteratorParameters>, rhs: Ptr<GetIteratorParameters>) -> bool {
    !eq_get_iterator_parameters(lhs, rhs)
}

// DCHECK(op->opcode() == IrOpcode::JSGetIterator);
pub unsafe fn get_iterator_parameters_of(op: Ptr<Operator>) -> Ptr<GetIteratorParameters> {
    op_parameter::<GetIteratorParameters, OpEqualTo<GetIteratorParameters>, OpHash<GetIteratorParameters>>(op)
}

pub unsafe fn hash_value_get_iterator_parameters(p: Ptr<GetIteratorParameters>) -> usize {
    hash_combine_usize_2(
        rt::zeroed!(FeedbackSourceHash).call(p.load_feedback()),
        rt::zeroed!(FeedbackSourceHash).call(p.call_feedback()),
    )
}

rt::forward!(Ptr<GetIteratorParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_get_iterator_parameters);

pub unsafe fn print_for_of_next_parameters(os: Ptr<ostream>, p: Ptr<ForOfNextParameters>) -> Ptr<ostream> {
    print_feedback_source(os, p.call_feedback())
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<ForOfNextParameters>>: op_shl(os: Self, p: Ptr<ForOfNextParameters>) -> Self = print_for_of_next_parameters);

pub unsafe fn eq_for_of_next_parameters(lhs: Ptr<ForOfNextParameters>, rhs: Ptr<ForOfNextParameters>) -> bool {
    feedback_source::eq(*lhs.call_feedback(), *rhs.call_feedback())
}

rt::forward!(Ptr<ForOfNextParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_for_of_next_parameters);

pub unsafe fn ne_for_of_next_parameters(lhs: Ptr<ForOfNextParameters>, rhs: Ptr<ForOfNextParameters>) -> bool {
    !eq_for_of_next_parameters(lhs, rhs)
}

// DCHECK(op->opcode() == IrOpcode::JSForOfNext);
pub unsafe fn for_of_next_parameters_of(op: Ptr<Operator>) -> Ptr<ForOfNextParameters> {
    op_parameter::<ForOfNextParameters, OpEqualTo<ForOfNextParameters>, OpHash<ForOfNextParameters>>(op)
}

pub unsafe fn hash_value_for_of_next_parameters(p: Ptr<ForOfNextParameters>) -> usize {
    rt::zeroed!(FeedbackSourceHash).call(p.call_feedback())
}

rt::forward!(Ptr<ForOfNextParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_for_of_next_parameters);

pub unsafe fn hash_value_to_object_mode(mode: ToObjectMode) -> usize { mode as usize }

rt::forward!(ToObjectMode as HashValueWithId: hash_value(mode: Self) -> usize = hash_value_to_object_mode);

pub unsafe fn print_to_object_mode(os: Ptr<ostream>, mode: ToObjectMode) -> Ptr<ostream> {
    match mode {
        ToObjectMode::Explicit => print_str(os, c"Explicit".p()),
        ToObjectMode::ForInOrWith => print_str(os, c"ForInOrWith".p()),
    }
}

rt::forward!(Ptr<ostream> as operator::OpShl<ToObjectMode>: op_shl(os: Self, mode: ToObjectMode) -> Self = print_to_object_mode);

// DCHECK_EQ(IrOpcode::JSToObject, op->opcode());
pub unsafe fn to_object_mode_of(op: Ptr<Operator>) -> ToObjectMode {
    *op_parameter::<ToObjectMode, OpEqualTo<ToObjectMode>, OpHash<ToObjectMode>>(op)
}

pub unsafe fn hash_value_for_in_mode(mode: Ptr<ForInMode>) -> usize { *mode as usize }

rt::forward!(Ptr<ForInMode> as HashValueWithValue: hash_value(mode: Self) -> usize = hash_value_for_in_mode);

pub unsafe fn print_for_in_mode(os: Ptr<ostream>, mode: Ptr<ForInMode>) -> Ptr<ostream> {
    match *mode {
        ForInMode::UseEnumCacheKeysAndIndices => print_str(os, c"UseEnumCacheKeysAndIndices".p()),
        ForInMode::UseEnumCacheKeys => print_str(os, c"UseEnumCacheKeys".p()),
        ForInMode::Generic => print_str(os, c"Generic".p()),
    }
}

pub unsafe fn eq_for_in_parameters(lhs: Ptr<ForInParameters>, rhs: Ptr<ForInParameters>) -> bool {
    feedback_source::eq(*lhs.feedback(), *rhs.feedback()) && lhs.mode() == rhs.mode()
}

rt::forward!(Ptr<ForInParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_for_in_parameters);

pub unsafe fn ne_for_in_parameters(lhs: Ptr<ForInParameters>, rhs: Ptr<ForInParameters>) -> bool {
    !eq_for_in_parameters(lhs, rhs)
}

pub unsafe fn hash_value_for_in_parameters(p: Ptr<ForInParameters>) -> usize {
    hash_combine_with_2_args_2::<_, ForInMode, _, Ptr<ForInMode>>(
        rt::zeroed!(FeedbackSourceHash).call(p.feedback()),
        Ptr::to(&mut p.mode()),
    )
}

rt::forward!(Ptr<ForInParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_for_in_parameters);

pub unsafe fn print_for_in_parameters(os: Ptr<ostream>, p: Ptr<ForInParameters>) -> Ptr<ostream> {
    print_for_in_mode(print_str(print_feedback_source(os, p.feedback()), c", ".p()), Ptr::to(&mut p.mode()))
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<ForInParameters>>: op_shl(os: Self, p: Ptr<ForInParameters>) -> Self = print_for_in_parameters);

// DCHECK(op->opcode() == IrOpcode::JSForInNext || op->opcode() == IrOpcode::JSForInPrepare);
pub unsafe fn for_in_parameters_of(op: Ptr<Operator>) -> Ptr<ForInParameters> {
    op_parameter::<ForInParameters, OpEqualTo<ForInParameters>, OpHash<ForInParameters>>(op)
}

impl JSWasmCallParameters {
    pub unsafe fn construct(
        &self,
        native_module: Ptr<NativeModule>,
        function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: Ptr<FeedbackSource>,
        internal_function: Handle_2<WasmInternalFunction>,
    ) {
        self.m().native_module = native_module;
        self.m().function_index = function_index;
        self.m().shared_fct_info = shared_fct_info;
        self.m().feedback = *feedback;
        self.m().internal_function = internal_function;
        rt::dcheck!(!self.internal_function.base.is_null());
    }
}

// DCHECK_EQ(IrOpcode::JSWasmCall, op->opcode());
pub unsafe fn js_wasm_call_parameters_of(op: Ptr<Operator>) -> Ptr<JSWasmCallParameters> {
    op_parameter::<JSWasmCallParameters, OpEqualTo<JSWasmCallParameters>, OpHash<JSWasmCallParameters>>(op)
}

pub unsafe fn print_js_wasm_call_parameters(os: Ptr<ostream>, p: Ptr<JSWasmCallParameters>) -> Ptr<ostream> {
    print_feedback_source(
        print_str(
            print_brief(
                print_str(
                    print_str(os.shl_void(p.native_module().cast()), c", ".p()).shl_i32(p.function_index()),
                    c", ".p(),
                ),
                Ptr::to(&mut Brief::new(p.shared_fct_info().object().deref().base.base)),
            ),
            c", ".p(),
        ),
        p.feedback(),
    )
}

rt::forward!(Ptr<ostream> as operator::OpShl<Ptr<JSWasmCallParameters>>: op_shl(os: Self, p: Ptr<JSWasmCallParameters>) -> Self = print_js_wasm_call_parameters);

pub unsafe fn hash_value_js_wasm_call_parameters(p: Ptr<JSWasmCallParameters>) -> usize {
    hash_combine_with_5_args(
        p.native_module(),
        Ptr::to(&mut p.function_index()),
        Ptr::to(&mut p.shared_fct_info().object().base.location()),
        Ptr::to(&mut rt::zeroed!(FeedbackSourceHash).call(p.feedback())),
        Ptr::to(&mut p.internal_function().base.location()),
    )
}

rt::forward!(Ptr<JSWasmCallParameters> as HashValueWithValue: hash_value(p: Self) -> usize = hash_value_js_wasm_call_parameters);

pub unsafe fn eq_js_wasm_call_parameters(lhs: Ptr<JSWasmCallParameters>, rhs: Ptr<JSWasmCallParameters>) -> bool {
    lhs.native_module() == rhs.native_module()
        && lhs.function_index() == rhs.function_index()
        && lhs.shared_fct_info().object().base.location() == rhs.shared_fct_info().object().base.location()
        && feedback_source::eq(*lhs.feedback(), *rhs.feedback())
        && lhs.internal_function().base.location() == rhs.internal_function().base.location()
}

rt::forward!(Ptr<JSWasmCallParameters> as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_js_wasm_call_parameters);

impl JSWasmCallParameters {
    pub unsafe fn arity_without_implicit_args(&self) -> i32 {
        let module = self.native_module.module();
        let sig = module.functions.index(self.function_index as usize).sig;
        sig.parameter_count() as i32
    }

    pub unsafe fn input_count(&self) -> i32 {
        self.arity_without_implicit_args().wrapping_add(JSCallOrConstructNode::EXTRA_INPUT_COUNT)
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
    pub unsafe fn construct(&self) {
        self.to_length_operator.construct();
        self.to_name_operator.construct();
        self.to_number_operator.construct();
        self.to_number_convert_bigint_operator.construct();
        self.to_bigint_operator.construct();
        self.to_bigint_convert_number_operator.construct();
        self.to_numeric_operator.construct();
        self.to_string_operator.construct();
        self.create_operator.construct();
        self.create_iter_result_object_operator.construct();
        self.create_string_iterator_operator.construct();
        self.create_key_value_array_operator.construct();
        self.create_promise_operator.construct();
        self.create_typed_array_operator.construct();
        self.create_object_operator.construct();
        self.create_string_wrapper_operator.construct();
        self.object_is_array_operator.construct();
        self.has_in_prototype_chain_operator.construct();
        self.ordinary_has_instance_operator.construct();
        self.for_in_enumerate_operator.construct();
        self.async_function_await_operator.construct();
        self.async_function_enter_operator.construct();
        self.async_function_reject_operator.construct();
        self.async_function_resolve_operator.construct();
        self.load_message_operator.construct();
        self.store_message_operator.construct();
        self.generator_restore_continuation_operator.construct();
        self.generator_restore_context_no_cell_operator.construct();
        self.generator_restore_input_or_debug_pos_operator.construct();
        self.debugger_operator.construct();
        self.fulfill_promise_operator.construct();
        self.perform_promise_then_operator.construct();
        self.promise_resolve_operator.construct();
        self.reject_promise_operator.construct();
        self.resolve_promise_operator.construct();
        self.get_super_constructor_operator.construct();
        self.find_non_default_constructor_or_construct_operator.construct();
        self.parse_int_operator.construct();
        self.regexp_test_operator.construct();
        self.to_object_explicit_operator.construct(ToObjectMode::Explicit);
        self.to_object_for_in_or_with_operator.construct(ToObjectMode::ForInOrWith);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionAwaitOperator {
    pub base: Operator,
}

rt::derives!(AsyncFunctionAwaitOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionEnterOperator {
    pub base: Operator,
}

rt::derives!(AsyncFunctionEnterOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionRejectOperator {
    pub base: Operator,
}

rt::derives!(AsyncFunctionRejectOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsyncFunctionResolveOperator {
    pub base: Operator,
}

rt::derives!(AsyncFunctionResolveOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateIterResultObjectOperator {
    pub base: Operator,
}

rt::derives!(CreateIterResultObjectOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateKeyValueArrayOperator {
    pub base: Operator,
}

rt::derives!(CreateKeyValueArrayOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateObjectOperator {
    pub base: Operator,
}

rt::derives!(CreateObjectOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateOperator {
    pub base: Operator,
}

rt::derives!(CreateOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreatePromiseOperator {
    pub base: Operator,
}

rt::derives!(CreatePromiseOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateStringIteratorOperator {
    pub base: Operator,
}

rt::derives!(CreateStringIteratorOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateStringWrapperOperator {
    pub base: Operator,
}

rt::derives!(CreateStringWrapperOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateTypedArrayOperator {
    pub base: Operator,
}

rt::derives!(CreateTypedArrayOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerOperator {
    pub base: Operator,
}

rt::derives!(DebuggerOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNonDefaultConstructorOrConstructOperator {
    pub base: Operator,
}

rt::derives!(FindNonDefaultConstructorOrConstructOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumerateOperator {
    pub base: Operator,
}

rt::derives!(ForInEnumerateOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FulfillPromiseOperator {
    pub base: Operator,
}

rt::derives!(FulfillPromiseOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreContextNoCellOperator {
    pub base: Operator,
}

rt::derives!(GeneratorRestoreContextNoCellOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreContinuationOperator {
    pub base: Operator,
}

rt::derives!(GeneratorRestoreContinuationOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratorRestoreInputOrDebugPosOperator {
    pub base: Operator,
}

rt::derives!(GeneratorRestoreInputOrDebugPosOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetSuperConstructorOperator {
    pub base: Operator,
}

rt::derives!(GetSuperConstructorOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasInPrototypeChainOperator {
    pub base: Operator,
}

rt::derives!(HasInPrototypeChainOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadMessageOperator {
    pub base: Operator,
}

rt::derives!(LoadMessageOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectIsArrayOperator {
    pub base: Operator,
}

rt::derives!(ObjectIsArrayOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrdinaryHasInstanceOperator {
    pub base: Operator,
}

rt::derives!(OrdinaryHasInstanceOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseIntOperator {
    pub base: Operator,
}

rt::derives!(ParseIntOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PerformPromiseThenOperator {
    pub base: Operator,
}

rt::derives!(PerformPromiseThenOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PromiseResolveOperator {
    pub base: Operator,
}

rt::derives!(PromiseResolveOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpTestOperator {
    pub base: Operator,
}

rt::derives!(RegExpTestOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RejectPromiseOperator {
    pub base: Operator,
}

rt::derives!(RejectPromiseOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResolvePromiseOperator {
    pub base: Operator,
}

rt::derives!(ResolvePromiseOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreMessageOperator {
    pub base: Operator,
}

rt::derives!(StoreMessageOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntConvertNumberOperator {
    pub base: Operator,
}

rt::derives!(ToBigIntConvertNumberOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToBigIntOperator {
    pub base: Operator,
}

rt::derives!(ToBigIntOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToLengthOperator {
    pub base: Operator,
}

rt::derives!(ToLengthOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNameOperator {
    pub base: Operator,
}

rt::derives!(ToNameOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberConvertBigIntOperator {
    pub base: Operator,
}

rt::derives!(ToNumberConvertBigIntOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumberOperator {
    pub base: Operator,
}

rt::derives!(ToNumberOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToNumericOperator {
    pub base: Operator,
}

rt::derives!(ToNumericOperator, base: Operator);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ToStringOperator {
    pub base: Operator,
}

rt::derives!(ToStringOperator, base: Operator);

impl AsyncFunctionAwaitOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSAsyncFunctionAwait as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoDeopt),
            c"JSAsyncFunctionAwait".p(),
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
        self.m().vptr = Ptr::new(rt::table!(ASYNC_FUNCTION_AWAIT_OPERATOR_VTABLE));
    }
}

impl AsyncFunctionEnterOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSAsyncFunctionEnter as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSAsyncFunctionEnter".p(),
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
        self.m().vptr = Ptr::new(rt::table!(ASYNC_FUNCTION_ENTER_OPERATOR_VTABLE));
    }
}

impl AsyncFunctionRejectOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSAsyncFunctionReject as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSAsyncFunctionReject".p(),
            2,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        self.m().vptr = Ptr::new(rt::table!(ASYNC_FUNCTION_REJECT_OPERATOR_VTABLE));
    }
}

impl AsyncFunctionResolveOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSAsyncFunctionResolve as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSAsyncFunctionResolve".p(),
            2,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        self.m().vptr = Ptr::new(rt::table!(ASYNC_FUNCTION_RESOLVE_OPERATOR_VTABLE));
    }
}

impl CreateIterResultObjectOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSCreateIterResultObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateIterResultObject".p(),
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
        self.m().vptr = Ptr::new(rt::table!(CREATE_ITER_RESULT_OBJECT_OPERATOR_VTABLE));
    }
}

impl CreateKeyValueArrayOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSCreateKeyValueArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateKeyValueArray".p(),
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
        self.m().vptr = Ptr::new(rt::table!(CREATE_KEY_VALUE_ARRAY_OPERATOR_VTABLE));
    }
}

impl CreateObjectOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSCreateObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSCreateObject".p(),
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
        self.m().vptr = Ptr::new(rt::table!(CREATE_OBJECT_OPERATOR_VTABLE));
    }
}

impl CreateOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSCreate as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSCreate".p(),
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
        self.m().vptr = Ptr::new(rt::table!(CREATE_OPERATOR_VTABLE));
    }
}

impl CreatePromiseOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSCreatePromise as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreatePromise".p(),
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
        self.m().vptr = Ptr::new(rt::table!(CREATE_PROMISE_OPERATOR_VTABLE));
    }
}

impl CreateStringIteratorOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSCreateStringIterator as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateStringIterator".p(),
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
        self.m().vptr = Ptr::new(rt::table!(CREATE_STRING_ITERATOR_OPERATOR_VTABLE));
    }
}

impl CreateStringWrapperOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSCreateStringWrapper as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable),
            c"JSCreateStringWrapper".p(),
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
        self.m().vptr = Ptr::new(rt::table!(CREATE_STRING_WRAPPER_OPERATOR_VTABLE));
    }
}

impl CreateTypedArrayOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSCreateTypedArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSCreateTypedArray".p(),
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
        self.m().vptr = Ptr::new(rt::table!(CREATE_TYPED_ARRAY_OPERATOR_VTABLE));
    }
}

impl DebuggerOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSDebugger as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSDebugger".p(),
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
        self.m().vptr = Ptr::new(rt::table!(DEBUGGER_OPERATOR_VTABLE));
    }
}

impl FindNonDefaultConstructorOrConstructOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSFindNonDefaultConstructorOrConstruct as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSFindNonDefaultConstructorOrConstruct".p(),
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
        self.m().vptr = Ptr::new(rt::table!(FIND_NON_DEFAULT_CONSTRUCTOR_OR_CONSTRUCT_OPERATOR_VTABLE));
    }
}

impl ForInEnumerateOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSForInEnumerate as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSForInEnumerate".p(),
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
        self.m().vptr = Ptr::new(rt::table!(FOR_IN_ENUMERATE_OPERATOR_VTABLE));
    }
}

impl FulfillPromiseOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSFulfillPromise as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSFulfillPromise".p(),
            2,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        self.m().vptr = Ptr::new(rt::table!(FULFILL_PROMISE_OPERATOR_VTABLE));
    }
}

impl GeneratorRestoreContextNoCellOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSGeneratorRestoreContextNoCell as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            c"JSGeneratorRestoreContextNoCell".p(),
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
        self.m().vptr = Ptr::new(rt::table!(GENERATOR_RESTORE_CONTEXT_NO_CELL_OPERATOR_VTABLE));
    }
}

impl GeneratorRestoreContinuationOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSGeneratorRestoreContinuation as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            c"JSGeneratorRestoreContinuation".p(),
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
        self.m().vptr = Ptr::new(rt::table!(GENERATOR_RESTORE_CONTINUATION_OPERATOR_VTABLE));
    }
}

impl GeneratorRestoreInputOrDebugPosOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSGeneratorRestoreInputOrDebugPos as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoThrow),
            c"JSGeneratorRestoreInputOrDebugPos".p(),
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
        self.m().vptr = Ptr::new(rt::table!(GENERATOR_RESTORE_INPUT_OR_DEBUG_POS_OPERATOR_VTABLE));
    }
}

impl GetSuperConstructorOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSGetSuperConstructor as u16,
            bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow),
            c"JSGetSuperConstructor".p(),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoWrite, OperatorProperty::NoThrow)),
        );
        self.m().vptr = Ptr::new(rt::table!(GET_SUPER_CONSTRUCTOR_OPERATOR_VTABLE));
    }
}

impl HasInPrototypeChainOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSHasInPrototypeChain as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSHasInPrototypeChain".p(),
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
        self.m().vptr = Ptr::new(rt::table!(HAS_IN_PROTOTYPE_CHAIN_OPERATOR_VTABLE));
    }
}

impl LoadMessageOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSLoadMessage as u16,
            bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite),
            c"JSLoadMessage".p(),
            0,
            Operator::zero_if_pure(bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoThrow, OperatorProperty::NoWrite)),
        );
        self.m().vptr = Ptr::new(rt::table!(LOAD_MESSAGE_OPERATOR_VTABLE));
    }
}

impl ObjectIsArrayOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSObjectIsArray as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSObjectIsArray".p(),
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
        self.m().vptr = Ptr::new(rt::table!(OBJECT_IS_ARRAY_OPERATOR_VTABLE));
    }
}

impl OrdinaryHasInstanceOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSOrdinaryHasInstance as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSOrdinaryHasInstance".p(),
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
        self.m().vptr = Ptr::new(rt::table!(ORDINARY_HAS_INSTANCE_OPERATOR_VTABLE));
    }
}

impl ParseIntOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSParseInt as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSParseInt".p(),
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
        self.m().vptr = Ptr::new(rt::table!(PARSE_INT_OPERATOR_VTABLE));
    }
}

impl PerformPromiseThenOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSPerformPromiseThen as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSPerformPromiseThen".p(),
            4,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        self.m().vptr = Ptr::new(rt::table!(PERFORM_PROMISE_THEN_OPERATOR_VTABLE));
    }
}

impl PromiseResolveOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSPromiseResolve as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSPromiseResolve".p(),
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
        self.m().vptr = Ptr::new(rt::table!(PROMISE_RESOLVE_OPERATOR_VTABLE));
    }
}

impl RegExpTestOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSRegExpTest as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSRegExpTest".p(),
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
        self.m().vptr = Ptr::new(rt::table!(REGEXP_TEST_OPERATOR_VTABLE));
    }
}

impl RejectPromiseOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSRejectPromise as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSRejectPromise".p(),
            3,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        self.m().vptr = Ptr::new(rt::table!(REJECT_PROMISE_OPERATOR_VTABLE));
    }
}

impl ResolvePromiseOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSResolvePromise as u16,
            bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow),
            c"JSResolvePromise".p(),
            2,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoDeopt, OperatorProperty::NoThrow)),
        );
        self.m().vptr = Ptr::new(rt::table!(RESOLVE_PROMISE_OPERATOR_VTABLE));
    }
}

impl StoreMessageOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSStoreMessage as u16,
            bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow),
            c"JSStoreMessage".p(),
            1,
            Operator::zero_if_pure(bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow)),
            Operator::zero_if_eliminatable(bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow)),
            0,
            Operator::zero_if_pure(bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow)),
            Operator::zero_if_no_throw(bitor(OperatorProperty::NoRead, OperatorProperty::NoThrow)),
        );
        self.m().vptr = Ptr::new(rt::table!(STORE_MESSAGE_OPERATOR_VTABLE));
    }
}

impl ToBigIntConvertNumberOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSToBigIntConvertNumber as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToBigIntConvertNumber".p(),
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
        self.m().vptr = Ptr::new(rt::table!(TO_BIGINT_CONVERT_NUMBER_OPERATOR_VTABLE));
    }
}

impl ToBigIntOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSToBigInt as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToBigInt".p(),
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
        self.m().vptr = Ptr::new(rt::table!(TO_BIGINT_OPERATOR_VTABLE));
    }
}

impl ToLengthOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSToLength as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToLength".p(),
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
        self.m().vptr = Ptr::new(rt::table!(TO_LENGTH_OPERATOR_VTABLE));
    }
}

impl ToNameOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSToName as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToName".p(),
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
        self.m().vptr = Ptr::new(rt::table!(TO_NAME_OPERATOR_VTABLE));
    }
}

impl ToNumberConvertBigIntOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSToNumberConvertBigInt as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToNumberConvertBigInt".p(),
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
        self.m().vptr = Ptr::new(rt::table!(TO_NUMBER_CONVERT_BIGINT_OPERATOR_VTABLE));
    }
}

impl ToNumberOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSToNumber as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToNumber".p(),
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
        self.m().vptr = Ptr::new(rt::table!(TO_NUMBER_OPERATOR_VTABLE));
    }
}

impl ToNumericOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSToNumeric as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToNumeric".p(),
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
        self.m().vptr = Ptr::new(rt::table!(TO_NUMERIC_OPERATOR_VTABLE));
    }
}

impl ToStringOperator {
    #[inline]
    pub unsafe fn construct(&self) {
        Operator::construct(
            self,
            IrOpcodeValue::JSToString as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
            c"JSToString".p(),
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
        self.m().vptr = Ptr::new(rt::table!(TO_STRING_OPERATOR_VTABLE));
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

rt::derives!(ToObjectOperator, base: Operator1<ToObjectMode>);

impl ToObjectOperator {
    #[inline]
    pub unsafe fn construct(&self, mode: ToObjectMode) {
        <Operator1<ToObjectMode>>::construct_to_object_mode(
            self,
            IrOpcodeValue::JSToObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Foldable),
            c"JSToObject".p(),
            1,
            1,
            1,
            1,
            1,
            2,
            mode,
        );
        self.m().vptr = Ptr::new(rt::table!(TO_OBJECT_OPERATOR_VTABLE));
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
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl AsyncFunctionEnterOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl AsyncFunctionRejectOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl AsyncFunctionResolveOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl CreateIterResultObjectOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl CreateKeyValueArrayOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl CreateObjectOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl CreateOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl CreatePromiseOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl CreateStringIteratorOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl CreateStringWrapperOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl CreateTypedArrayOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl DebuggerOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl FindNonDefaultConstructorOrConstructOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ForInEnumerateOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl FulfillPromiseOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl GeneratorRestoreContextNoCellOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl GeneratorRestoreContinuationOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl GeneratorRestoreInputOrDebugPosOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl GetSuperConstructorOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl HasInPrototypeChainOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl LoadMessageOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ObjectIsArrayOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl OrdinaryHasInstanceOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ParseIntOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl PerformPromiseThenOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl PromiseResolveOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl RegExpTestOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl RejectPromiseOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ResolvePromiseOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl StoreMessageOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ToBigIntConvertNumberOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ToBigIntOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ToLengthOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ToNameOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ToNumberConvertBigIntOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ToNumberOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ToNumericOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

impl ToStringOperator {
    #[inline]
    pub unsafe fn destroy(&self) { Operator::destroy(self); }
}

pub static ASYNC_FUNCTION_AWAIT_OPERATOR_VTABLE: rt::Const<(rt::VTable<AsyncFunctionAwaitOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncFunctionAwaitOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<AsyncFunctionAwaitOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static ASYNC_FUNCTION_ENTER_OPERATOR_VTABLE: rt::Const<(rt::VTable<AsyncFunctionEnterOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncFunctionEnterOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<AsyncFunctionEnterOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static ASYNC_FUNCTION_REJECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<AsyncFunctionRejectOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncFunctionRejectOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<AsyncFunctionRejectOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static ASYNC_FUNCTION_RESOLVE_OPERATOR_VTABLE: rt::Const<(rt::VTable<AsyncFunctionResolveOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: AsyncFunctionResolveOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<AsyncFunctionResolveOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_ITER_RESULT_OBJECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateIterResultObjectOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateIterResultObjectOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<CreateIterResultObjectOperator>(),
                );
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_KEY_VALUE_ARRAY_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateKeyValueArrayOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateKeyValueArrayOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CreateKeyValueArrayOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_OBJECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateObjectOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateObjectOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CreateObjectOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CreateOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CreateOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static CREATE_PROMISE_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreatePromiseOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreatePromiseOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CreatePromiseOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_STRING_ITERATOR_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateStringIteratorOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateStringIteratorOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CreateStringIteratorOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_STRING_WRAPPER_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateStringWrapperOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateStringWrapperOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CreateStringWrapperOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static CREATE_TYPED_ARRAY_OPERATOR_VTABLE: rt::Const<(rt::VTable<CreateTypedArrayOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: CreateTypedArrayOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<CreateTypedArrayOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static DEBUGGER_OPERATOR_VTABLE: rt::Const<(rt::VTable<DebuggerOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DebuggerOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<DebuggerOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static FIND_NON_DEFAULT_CONSTRUCTOR_OR_CONSTRUCT_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<FindNonDefaultConstructorOrConstructOperatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FindNonDefaultConstructorOrConstructOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<FindNonDefaultConstructorOrConstructOperator>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static FOR_IN_ENUMERATE_OPERATOR_VTABLE: rt::Const<(rt::VTable<ForInEnumerateOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ForInEnumerateOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ForInEnumerateOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static FULFILL_PROMISE_OPERATOR_VTABLE: rt::Const<(rt::VTable<FulfillPromiseOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FulfillPromiseOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<FulfillPromiseOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static GENERATOR_RESTORE_CONTEXT_NO_CELL_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<GeneratorRestoreContextNoCellOperatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GeneratorRestoreContextNoCellOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<GeneratorRestoreContextNoCellOperator>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static GENERATOR_RESTORE_CONTINUATION_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<GeneratorRestoreContinuationOperatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GeneratorRestoreContinuationOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<GeneratorRestoreContinuationOperator>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static GENERATOR_RESTORE_INPUT_OR_DEBUG_POS_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<GeneratorRestoreInputOrDebugPosOperatorVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: GeneratorRestoreInputOrDebugPosOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(
                Ptr::new(p0 as *mut rt::c_void),
                size_of::<GeneratorRestoreInputOrDebugPosOperator>(),
            );
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static GET_SUPER_CONSTRUCTOR_OPERATOR_VTABLE: rt::Const<(rt::VTable<GetSuperConstructorOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: GetSuperConstructorOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<GetSuperConstructorOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static HAS_IN_PROTOTYPE_CHAIN_OPERATOR_VTABLE: rt::Const<(rt::VTable<HasInPrototypeChainOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: HasInPrototypeChainOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<HasInPrototypeChainOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static LOAD_MESSAGE_OPERATOR_VTABLE: rt::Const<(rt::VTable<LoadMessageOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LoadMessageOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<LoadMessageOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static OBJECT_IS_ARRAY_OPERATOR_VTABLE: rt::Const<(rt::VTable<ObjectIsArrayOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ObjectIsArrayOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ObjectIsArrayOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static ORDINARY_HAS_INSTANCE_OPERATOR_VTABLE: rt::Const<(rt::VTable<OrdinaryHasInstanceOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OrdinaryHasInstanceOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<OrdinaryHasInstanceOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PARSE_INT_OPERATOR_VTABLE: rt::Const<(rt::VTable<ParseIntOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ParseIntOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ParseIntOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static PERFORM_PROMISE_THEN_OPERATOR_VTABLE: rt::Const<(rt::VTable<PerformPromiseThenOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PerformPromiseThenOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<PerformPromiseThenOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static PROMISE_RESOLVE_OPERATOR_VTABLE: rt::Const<(rt::VTable<PromiseResolveOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: PromiseResolveOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<PromiseResolveOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static REGEXP_TEST_OPERATOR_VTABLE: rt::Const<(rt::VTable<RegExpTestOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RegExpTestOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<RegExpTestOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static REJECT_PROMISE_OPERATOR_VTABLE: rt::Const<(rt::VTable<RejectPromiseOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RejectPromiseOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<RejectPromiseOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static RESOLVE_PROMISE_OPERATOR_VTABLE: rt::Const<(rt::VTable<ResolvePromiseOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ResolvePromiseOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ResolvePromiseOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static STORE_MESSAGE_OPERATOR_VTABLE: rt::Const<(rt::VTable<StoreMessageOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StoreMessageOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<StoreMessageOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static TO_BIGINT_CONVERT_NUMBER_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToBigIntConvertNumberOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ToBigIntConvertNumberOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<ToBigIntConvertNumberOperator>(),
                );
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static TO_BIGINT_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToBigIntOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToBigIntOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ToBigIntOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TO_LENGTH_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToLengthOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToLengthOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ToLengthOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TO_NAME_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToNameOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToNameOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ToNameOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TO_NUMBER_CONVERT_BIGINT_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToNumberConvertBigIntOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ToNumberConvertBigIntOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(
                    Ptr::new(p0 as *mut rt::c_void),
                    size_of::<ToNumberConvertBigIntOperator>(),
                );
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static TO_NUMBER_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToNumberOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToNumberOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ToNumberOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub static TO_NUMERIC_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToNumericOperatorVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ToNumericOperatorVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ToNumericOperator>());
            },
            equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
            hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
            print_to_impl: |p0, p1, p2| unsafe {
                Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
            },
        },
    },));

pub static TO_STRING_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToStringOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToStringOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ToStringOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

impl ToObjectOperator {
    #[inline]
    pub unsafe fn destroy(&self) { <Operator1<ToObjectMode>>::destroy(self); }
}

pub static TO_OBJECT_OPERATOR_VTABLE: rt::Const<(rt::VTable<ToObjectOperatorVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: ToObjectOperatorVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            ZoneObject::operator_delete(Ptr::new(p0 as *mut rt::c_void), size_of::<ToObjectOperator>());
        },
        equals: |p0, p1| unsafe { Ptr::new(p0 as *mut Operator1<ToObjectMode>).equals(Ptr::new(p1)) },
        hash_code: |p0| unsafe { Ptr::new(p0 as *mut Operator1<ToObjectMode>).hash_code() },
        print_to_impl: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<ToObjectMode>).print_to_impl(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
        print_parameter: |p0, p1, p2| unsafe {
            Ptr::new(p0 as *mut Operator1<ToObjectMode>).print_parameter(Ptr::new(p1), PrintVerbosity::from_raw(p2))
        },
    },
},));

pub unsafe fn get_js_operator_global_cache() -> Ptr<JSOperatorGlobalCache> {
    if GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD.begin() {
        GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT.p().construct_js_operator_global_cache();
        GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD.end();
    }
    GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT.p().get()
}

pub static GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT: rt::Global<LeakyObject<JSOperatorGlobalCache>> = rt::Global::zeroed();

pub static GET_JS_OPERATOR_GLOBAL_CACHE_OBJECT_GUARD: rt::StaticGuard = rt::StaticGuard::new();

impl JSOperatorBuilder {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().cache = get_js_operator_global_cache();
        self.m().zone = zone;
    }

    pub unsafe fn async_function_await(&self) -> Ptr<Operator> { self.cache.async_function_await_operator.p().cast() }

    pub unsafe fn async_function_enter(&self) -> Ptr<Operator> { self.cache.async_function_enter_operator.p().cast() }

    pub unsafe fn async_function_reject(&self) -> Ptr<Operator> { self.cache.async_function_reject_operator.p().cast() }

    pub unsafe fn async_function_resolve(&self) -> Ptr<Operator> {
        self.cache.async_function_resolve_operator.p().cast()
    }

    pub unsafe fn create(&self) -> Ptr<Operator> { self.cache.create_operator.p().cast() }

    pub unsafe fn create_iter_result_object(&self) -> Ptr<Operator> {
        self.cache.create_iter_result_object_operator.p().cast()
    }

    pub unsafe fn create_key_value_array(&self) -> Ptr<Operator> {
        self.cache.create_key_value_array_operator.p().cast()
    }

    pub unsafe fn create_object(&self) -> Ptr<Operator> { self.cache.create_object_operator.p().cast() }

    pub unsafe fn create_promise(&self) -> Ptr<Operator> { self.cache.create_promise_operator.p().cast() }

    pub unsafe fn create_string_iterator(&self) -> Ptr<Operator> {
        self.cache.create_string_iterator_operator.p().cast()
    }

    pub unsafe fn create_string_wrapper(&self) -> Ptr<Operator> { self.cache.create_string_wrapper_operator.p().cast() }

    pub unsafe fn create_typed_array(&self) -> Ptr<Operator> { self.cache.create_typed_array_operator.p().cast() }

    pub unsafe fn debugger(&self) -> Ptr<Operator> { self.cache.debugger_operator.p().cast() }

    pub unsafe fn find_non_default_constructor_or_construct(&self) -> Ptr<Operator> {
        self.cache.find_non_default_constructor_or_construct_operator.p().cast()
    }

    pub unsafe fn for_in_enumerate(&self) -> Ptr<Operator> { self.cache.for_in_enumerate_operator.p().cast() }

    pub unsafe fn fulfill_promise(&self) -> Ptr<Operator> { self.cache.fulfill_promise_operator.p().cast() }

    pub unsafe fn generator_restore_context_no_cell(&self) -> Ptr<Operator> {
        self.cache.generator_restore_context_no_cell_operator.p().cast()
    }

    /// Used to implement Ignition's switch_on_generator_state bytecode.
    pub unsafe fn generator_restore_continuation(&self) -> Ptr<Operator> {
        self.cache.generator_restore_continuation_operator.p().cast()
    }

    pub unsafe fn generator_restore_input_or_debug_pos(&self) -> Ptr<Operator> {
        self.cache.generator_restore_input_or_debug_pos_operator.p().cast()
    }

    pub unsafe fn get_super_constructor(&self) -> Ptr<Operator> { self.cache.get_super_constructor_operator.p().cast() }

    pub unsafe fn has_in_prototype_chain(&self) -> Ptr<Operator> {
        self.cache.has_in_prototype_chain_operator.p().cast()
    }

    pub unsafe fn load_message(&self) -> Ptr<Operator> { self.cache.load_message_operator.p().cast() }

    pub unsafe fn object_is_array(&self) -> Ptr<Operator> { self.cache.object_is_array_operator.p().cast() }

    pub unsafe fn ordinary_has_instance(&self) -> Ptr<Operator> { self.cache.ordinary_has_instance_operator.p().cast() }

    pub unsafe fn parse_int(&self) -> Ptr<Operator> { self.cache.parse_int_operator.p().cast() }

    pub unsafe fn perform_promise_then(&self) -> Ptr<Operator> { self.cache.perform_promise_then_operator.p().cast() }

    pub unsafe fn promise_resolve(&self) -> Ptr<Operator> { self.cache.promise_resolve_operator.p().cast() }

    pub unsafe fn regexp_test(&self) -> Ptr<Operator> { self.cache.regexp_test_operator.p().cast() }

    pub unsafe fn reject_promise(&self) -> Ptr<Operator> { self.cache.reject_promise_operator.p().cast() }

    pub unsafe fn resolve_promise(&self) -> Ptr<Operator> { self.cache.resolve_promise_operator.p().cast() }

    pub unsafe fn store_message(&self) -> Ptr<Operator> { self.cache.store_message_operator.p().cast() }

    pub unsafe fn to_bigint(&self) -> Ptr<Operator> { self.cache.to_bigint_operator.p().cast() }

    pub unsafe fn to_bigint_convert_number(&self) -> Ptr<Operator> {
        self.cache.to_bigint_convert_number_operator.p().cast()
    }

    pub unsafe fn to_length(&self) -> Ptr<Operator> { self.cache.to_length_operator.p().cast() }

    pub unsafe fn to_name(&self) -> Ptr<Operator> { self.cache.to_name_operator.p().cast() }

    pub unsafe fn to_number(&self) -> Ptr<Operator> { self.cache.to_number_operator.p().cast() }

    pub unsafe fn to_number_convert_bigint(&self) -> Ptr<Operator> {
        self.cache.to_number_convert_bigint_operator.p().cast()
    }

    pub unsafe fn to_numeric(&self) -> Ptr<Operator> { self.cache.to_numeric_operator.p().cast() }

    pub unsafe fn to_string(&self) -> Ptr<Operator> { self.cache.to_string_operator.p().cast() }

    pub unsafe fn to_object_with_mode(&self, mode: ToObjectMode) -> Ptr<Operator> {
        match mode {
            ToObjectMode::Explicit => self.cache.to_object_explicit_operator.base.base.p(),
            ToObjectMode::ForInOrWith => self.cache.to_object_for_in_or_with_operator.base.base.p(),
        }
    }

    pub unsafe fn bitwise_not(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSBitwiseNot as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"JSBitwiseNot".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn decrement(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSDecrement as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"JSDecrement".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn increment(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSIncrement as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"JSIncrement".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn negate(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSNegate as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
                c"JSNegate".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn add(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSAdd as u16,
                ADD_PROPERTIES,
                c"JSAdd".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(ADD_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn bitwise_and(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSBitwiseAnd as u16,
                BITWISE_AND_PROPERTIES,
                c"JSBitwiseAnd".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(BITWISE_AND_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn bitwise_or(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSBitwiseOr as u16,
                BITWISE_OR_PROPERTIES,
                c"JSBitwiseOr".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(BITWISE_OR_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn bitwise_xor(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSBitwiseXor as u16,
                BITWISE_XOR_PROPERTIES,
                c"JSBitwiseXor".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(BITWISE_XOR_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn divide(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSDivide as u16,
                DIVIDE_PROPERTIES,
                c"JSDivide".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(DIVIDE_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn exponentiate(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSExponentiate as u16,
                EXPONENTIATE_PROPERTIES,
                c"JSExponentiate".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(EXPONENTIATE_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn instance_of(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSInstanceOf as u16,
                INSTANCE_OF_PROPERTIES,
                c"JSInstanceOf".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(INSTANCE_OF_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn modulus(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSModulus as u16,
                MODULUS_PROPERTIES,
                c"JSModulus".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(MODULUS_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn multiply(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSMultiply as u16,
                MULTIPLY_PROPERTIES,
                c"JSMultiply".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(MULTIPLY_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn shift_left(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSShiftLeft as u16,
                SHIFT_LEFT_PROPERTIES,
                c"JSShiftLeft".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(SHIFT_LEFT_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn shift_right(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSShiftRight as u16,
                SHIFT_RIGHT_PROPERTIES,
                c"JSShiftRight".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(SHIFT_RIGHT_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn shift_right_logical(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSShiftRightLogical as u16,
                SHIFT_RIGHT_LOGICAL_PROPERTIES,
                c"JSShiftRightLogical".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(SHIFT_RIGHT_LOGICAL_PROPERTIES),
                parameters,
            )
            .cast()
    }

    pub unsafe fn subtract(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSSubtract as u16,
                SUBTRACT_PROPERTIES,
                c"JSSubtract".p(),
                3,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(SUBTRACT_PROPERTIES),
                parameters,
            )
            .cast()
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
    pub unsafe fn equal(&self, feedback: CompareOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSEqual as u16,
                EQUAL_PROPERTIES,
                c"JSEqual".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(EQUAL_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn greater_than(&self, feedback: CompareOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSGreaterThan as u16,
                GREATER_THAN_PROPERTIES,
                c"JSGreaterThan".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(GREATER_THAN_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn greater_than_or_equal(&self, feedback: CompareOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSGreaterThanOrEqual as u16,
                GREATER_THAN_OR_EQUAL_PROPERTIES,
                c"JSGreaterThanOrEqual".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(GREATER_THAN_OR_EQUAL_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn less_than(&self, feedback: CompareOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSLessThan as u16,
                LESS_THAN_PROPERTIES,
                c"JSLessThan".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(LESS_THAN_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn less_than_or_equal(&self, feedback: CompareOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSLessThanOrEqual as u16,
                LESS_THAN_OR_EQUAL_PROPERTIES,
                c"JSLessThanOrEqual".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(LESS_THAN_OR_EQUAL_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn strict_equal(&self, feedback: CompareOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint(feedback);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSStrictEqual as u16,
                STRICT_EQUAL_PROPERTIES,
                c"JSStrictEqual".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(STRICT_EQUAL_PROPERTIES),
                hint_parameter,
            )
            .cast()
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
    pub unsafe fn add_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSAdd as u16,
                JS_OPERATOR_BUILDER_ADD_PROPERTIES,
                c"JSAdd".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_ADD_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn divide_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSDivide as u16,
                JS_OPERATOR_BUILDER_DIVIDE_PROPERTIES,
                c"JSDivide".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_DIVIDE_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn exponentiate_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSExponentiate as u16,
                JS_OPERATOR_BUILDER_EXPONENTIATE_PROPERTIES,
                c"JSExponentiate".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_EXPONENTIATE_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn modulus_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSModulus as u16,
                JS_OPERATOR_BUILDER_MODULUS_PROPERTIES,
                c"JSModulus".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_MODULUS_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn multiply_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSMultiply as u16,
                JS_OPERATOR_BUILDER_MULTIPLY_PROPERTIES,
                c"JSMultiply".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_MULTIPLY_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn subtract_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSSubtract as u16,
                JS_OPERATOR_BUILDER_SUBTRACT_PROPERTIES,
                c"JSSubtract".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_SUBTRACT_PROPERTIES),
                hint_parameter,
            )
            .cast()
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
    pub unsafe fn bitwise_and_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSBitwiseAnd as u16,
                JS_OPERATOR_BUILDER_BITWISE_AND_PROPERTIES,
                c"JSBitwiseAnd".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_BITWISE_AND_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn bitwise_or_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSBitwiseOr as u16,
                JS_OPERATOR_BUILDER_BITWISE_OR_PROPERTIES,
                c"JSBitwiseOr".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_BITWISE_OR_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn bitwise_xor_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSBitwiseXor as u16,
                JS_OPERATOR_BUILDER_BITWISE_XOR_PROPERTIES,
                c"JSBitwiseXor".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_BITWISE_XOR_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn shift_left_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSShiftLeft as u16,
                JS_OPERATOR_BUILDER_SHIFT_LEFT_PROPERTIES,
                c"JSShiftLeft".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_SHIFT_LEFT_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn shift_right_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSShiftRight as u16,
                JS_OPERATOR_BUILDER_SHIFT_RIGHT_PROPERTIES,
                c"JSShiftRight".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_SHIFT_RIGHT_PROPERTIES),
                hint_parameter,
            )
            .cast()
    }

    pub unsafe fn shift_right_logical_binary_operation_hint(&self, hint: BinaryOperationHint) -> Ptr<Operator> {
        let hint_parameter = EmbeddedHintParameter::with_hint_binary_operation_hint(hint);
        self.zone()
            .make_operator1::<_, OpEqualTo<EmbeddedHintParameter>, OpHash<EmbeddedHintParameter>>(
                IrOpcodeValue::JSShiftRightLogical as u16,
                JS_OPERATOR_BUILDER_SHIFT_RIGHT_LOGICAL_PROPERTIES,
                c"JSShiftRightLogical".p(),
                2,
                1,
                1,
                1,
                1,
                Operator::zero_if_no_throw(JS_OPERATOR_BUILDER_SHIFT_RIGHT_LOGICAL_PROPERTIES),
                hint_parameter,
            )
            .cast()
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
    pub unsafe fn define_keyed_own_property_in_literal(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSDefineKeyedOwnPropertyInLiteral as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
                c"JSDefineKeyedOwnPropertyInLiteral".p(),
                DEFINE_KEYED_OWN_PROPERTY_IN_LITERAL_ARITY as usize,
                1,
                1,
                0,
                1,
                1,
                parameters,
            )
            .cast()
    }
}

pub const DEFINE_KEYED_OWN_PROPERTY_IN_LITERAL_ARITY: i32 = 1 + 1 + 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn store_in_array_literal(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSStoreInArrayLiteral as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
                c"JSStoreInArrayLiteral".p(),
                STORE_IN_ARRAY_LITERAL_ARITY as usize,
                1,
                1,
                0,
                1,
                1,
                parameters,
            )
            .cast()
    }
}

pub const STORE_IN_ARRAY_LITERAL_ARITY: i32 = 1 + 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn call_forward_varargs(&self, arity: usize, start_index: u32) -> Ptr<Operator> {
        let parameters = CallForwardVarargsParameters::new(arity, start_index);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CallForwardVarargsParameters>, OpHash<CallForwardVarargsParameters>>(
                IrOpcodeValue::JSCallForwardVarargs as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCallForwardVarargs".p(),
                parameters.arity(),
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn call(
        &self,
        arity: usize,
        frequency: Ptr<CallFrequency>,
        feedback: Ptr<FeedbackSource>,
        convert_mode: ConvertReceiverMode,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> Ptr<Operator> {
        let parameters =
            CallParameters::new(arity, *frequency, *feedback, convert_mode, speculation_mode, feedback_relation);
        // --
        // name
        // inputs/outputs
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CallParameters>, OpHash<CallParameters>>(
                IrOpcodeValue::JSCall as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCall".p(),
                parameters.arity(),
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn call_with_array_like(
        &self,
        frequency: Ptr<CallFrequency>,
        feedback: Ptr<FeedbackSource>,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> Ptr<Operator> {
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
        self.zone()
            .make_operator1::<_, OpEqualTo<CallParameters>, OpHash<CallParameters>>(
                IrOpcodeValue::JSCallWithArrayLike as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCallWithArrayLike".p(),
                parameters.arity(),
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }
}

pub const THE_ARRAY_LIKE_OBJECT: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn call_with_spread(
        &self,
        arity: u32,
        frequency: Ptr<CallFrequency>,
        feedback: Ptr<FeedbackSource>,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> Ptr<Operator> {
        rt::dcheck!(!matches!(speculation_mode, SpeculationMode::AllowSpeculation) || feedback.is_valid());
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
        self.zone()
            .make_operator1::<_, OpEqualTo<CallParameters>, OpHash<CallParameters>>(
                IrOpcodeValue::JSCallWithSpread as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCallWithSpread".p(),
                parameters.arity(),
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn call_runtime(&self, id: FunctionId) -> Ptr<Operator> {
        let f = Runtime::function_for_id(id);
        self.call_runtime_runtime_function(
            f,
            f.nargs as usize,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::NoProperties),
        )
    }

    pub unsafe fn call_runtime_with_arity(
        &self,
        id: FunctionId,
        arity: usize,
        properties: Flags<OperatorProperty, u8>,
    ) -> Ptr<Operator> {
        let f = Runtime::function_for_id(id);
        self.call_runtime_runtime_function(f, arity, properties)
    }

    pub unsafe fn call_runtime_runtime_function(
        &self,
        f: Ptr<RuntimeFunction>,
        arity: usize,
        properties: Flags<OperatorProperty, u8>,
    ) -> Ptr<Operator> {
        let parameters = CallRuntimeParameters::new(f.function_id, arity);
        rt::dcheck!(f.nargs == -1 || f.nargs as i32 == parameters.arity() as i32);
        // --
        // opcode
        // name
        // inputs/outputs
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CallRuntimeParameters>, OpHash<CallRuntimeParameters>>(
                IrOpcodeValue::JSCallRuntime as u16,
                properties,
                c"JSCallRuntime".p(),
                parameters.arity(),
                1,
                1,
                f.result_size as usize,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn call_wasm(
        &self,
        native_module: Ptr<NativeModule>,
        wasm_function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: Ptr<FeedbackSource>,
        internal_function: Handle_2<WasmInternalFunction>,
    ) -> Ptr<Operator> {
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
        let object = self.zone();
        let a = parameters.input_count();
        object
            .make_operator1::<_, OpEqualTo<JSWasmCallParameters>, OpHash<JSWasmCallParameters>>(
                IrOpcodeValue::JSWasmCall as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSWasmCall".p(),
                a as usize,
                1,
                1,
                1,
                1,
                2,
                *parameters,
            )
            .cast()
    }

    pub unsafe fn construct_forward_varargs(&self, arity: usize, start_index: u32) -> Ptr<Operator> {
        let parameters = ConstructForwardVarargsParameters::new(arity, start_index);
        // --
        // name
        // counts
        // parameter
        self.zone().make_operator1::<_, OpEqualTo<ConstructForwardVarargsParameters>, OpHash<ConstructForwardVarargsParameters>>(IrOpcodeValue::JSConstructForwardVarargs as u16, <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoProperties), c"JSConstructForwardVarargs".p(), parameters.arity(), 1, 1, 1, 1, 2, parameters).cast()
    }

    /// Note: frequency is taken by reference to work around a GCC bug
    /// on AIX (v8:8193).
    pub unsafe fn construct_u32(
        &self,
        arity: u32,
        frequency: Ptr<CallFrequency>,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let parameters = ConstructParameters::new(arity, *frequency, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(
                IrOpcodeValue::JSConstruct as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSConstruct".p(),
                parameters.arity() as usize,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn construct_with_array_like(
        &self,
        frequency: Ptr<CallFrequency>,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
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
        self.zone()
            .make_operator1::<_, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(
                IrOpcodeValue::JSConstructWithArrayLike as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                c"JSConstructWithArrayLike".p(),
                parameters.arity() as usize,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }
}

pub const CONSTRUCT_WITH_ARRAY_LIKE_THE_ARRAY_LIKE_OBJECT: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn construct_with_spread(
        &self,
        arity: u32,
        frequency: Ptr<CallFrequency>,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let parameters = ConstructParameters::new(arity, *frequency, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(
                IrOpcodeValue::JSConstructWithSpread as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSConstructWithSpread".p(),
                parameters.arity() as usize,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn construct_forward_all_args(
        &self,
        frequency: Ptr<CallFrequency>,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        // Use 0 as a fake arity. This operator will be reduced away to either a call
        // to Builtin::ConstructForwardAllArgs or an ordinary
        // JSConstruct.
        let parameters =
            ConstructParameters::new(JSCallOrConstructNode::arity_for_argc(0) as u32, *frequency, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ConstructParameters>, OpHash<ConstructParameters>>(
                IrOpcodeValue::JSConstructForwardAllArgs as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSConstructForwardAllArgs".p(),
                parameters.arity() as usize,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn load_named(&self, name: NameRef, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let access = NamedAccess::new(LanguageMode::Sloppy, name, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<NamedAccess>, OpHash<NamedAccess>>(
                IrOpcodeValue::JSLoadNamed as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSLoadNamed".p(),
                LOAD_NAMED_ARITY as usize,
                1,
                1,
                1,
                1,
                2,
                access,
            )
            .cast()
    }
}

pub const LOAD_NAMED_ARITY: i32 = 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn load_named_from_super(&self, name: NameRef, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let access = NamedAccess::new(LanguageMode::Sloppy, name, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<NamedAccess>, OpHash<NamedAccess>>(
                IrOpcodeValue::JSLoadNamedFromSuper as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSLoadNamedFromSuper".p(),
                LOAD_NAMED_FROM_SUPER_ARITY as usize,
                1,
                1,
                1,
                1,
                2,
                access,
            )
            .cast()
    }
}

pub const LOAD_NAMED_FROM_SUPER_ARITY: i32 = 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn load_property(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let access = PropertyAccess::new(LanguageMode::Sloppy, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(
                IrOpcodeValue::JSLoadProperty as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSLoadProperty".p(),
                3,
                1,
                1,
                1,
                1,
                2,
                access,
            )
            .cast()
    }

    pub unsafe fn get_iterator(
        &self,
        load_feedback: Ptr<FeedbackSource>,
        call_feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let access = GetIteratorParameters::new(*load_feedback, *call_feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<GetIteratorParameters>, OpHash<GetIteratorParameters>>(
                IrOpcodeValue::JSGetIterator as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSGetIterator".p(),
                2,
                1,
                1,
                1,
                1,
                2,
                access,
            )
            .cast()
    }

    pub unsafe fn for_of_next(&self, call_feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let access = ForOfNextParameters::new(*call_feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ForOfNextParameters>, OpHash<ForOfNextParameters>>(
                IrOpcodeValue::JSForOfNext as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSForOfNext".p(),
                3,
                1,
                1,
                1,
                1,
                2,
                access,
            )
            .cast()
    }

    pub unsafe fn has_property(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let access = PropertyAccess::new(LanguageMode::Sloppy, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(
                IrOpcodeValue::JSHasProperty as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSHasProperty".p(),
                3,
                1,
                1,
                1,
                1,
                2,
                access,
            )
            .cast()
    }

    pub unsafe fn for_in_next(&self, mode: ForInMode, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ForInParameters>, OpHash<ForInParameters>>(
                IrOpcodeValue::JSForInNext as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSForInNext".p(),
                5,
                1,
                1,
                1,
                1,
                2,
                ForInParameters::new(*feedback, mode),
            )
            .cast()
    }

    pub unsafe fn for_in_prepare(&self, mode: ForInMode, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ForInParameters>, OpHash<ForInParameters>>(
                IrOpcodeValue::JSForInPrepare as u16,
                bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
                c"JSForInPrepare".p(),
                2,
                1,
                1,
                3,
                1,
                1,
                ForInParameters::new(*feedback, mode),
            )
            .cast()
    }

    /// Used to implement Ignition's suspend_generator bytecode.
    pub unsafe fn generator_store(&self, register_count: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::JSGeneratorStore as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
                c"JSGeneratorStore".p(),
                3i32.wrapping_add(register_count) as usize,
                1,
                1,
                0,
                1,
                0,
                register_count,
            )
            .cast()
    }

    pub unsafe fn detach_context_cell(&self, index: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::JSDetachContextCell as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
                c"JSDetachContextCell".p(),
                2,
                1,
                1,
                0,
                1,
                0,
                index,
            )
            .cast()
    }
}

// DCHECK_EQ(IrOpcode::JSCreateAsyncFunctionObject, op->opcode());
pub unsafe fn register_count_of(op: Ptr<Operator>) -> i32 { *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op) }

// DCHECK_EQ(IrOpcode::JSGeneratorStore, op->opcode());
pub unsafe fn generator_store_value_count_of(op: Ptr<Operator>) -> i32 {
    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op)
}

impl JSOperatorBuilder {
    /// Used to implement Ignition's resume_generator bytecode.
    pub unsafe fn generator_restore_register(&self, index: i32) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::JSGeneratorRestoreRegister as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
                c"JSGeneratorRestoreRegister".p(),
                1,
                1,
                1,
                1,
                1,
                0,
                index,
            )
            .cast()
    }
}

// DCHECK_EQ(IrOpcode::JSGeneratorRestoreRegister, op->opcode());
pub unsafe fn restore_register_index_of(op: Ptr<Operator>) -> i32 {
    *op_parameter::<i32, OpEqualTo<i32>, OpHash<i32>>(op)
}

impl JSOperatorBuilder {
    pub unsafe fn set_named_property(
        &self,
        language_mode: LanguageMode,
        name: NameRef,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let access = NamedAccess::new(language_mode, name, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<NamedAccess>, OpHash<NamedAccess>>(
                IrOpcodeValue::JSSetNamedProperty as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSSetNamedProperty".p(),
                SET_NAMED_PROPERTY_ARITY as usize,
                1,
                1,
                0,
                1,
                2,
                access,
            )
            .cast()
    }
}

pub const SET_NAMED_PROPERTY_ARITY: i32 = 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn set_keyed_property(
        &self,
        language_mode: LanguageMode,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let access = PropertyAccess::new(language_mode, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(
                IrOpcodeValue::JSSetKeyedProperty as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSSetKeyedProperty".p(),
                4,
                1,
                1,
                0,
                1,
                2,
                access,
            )
            .cast()
    }

    pub unsafe fn define_keyed_own_property(
        &self,
        language_mode: LanguageMode,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let access = PropertyAccess::new(language_mode, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<PropertyAccess>, OpHash<PropertyAccess>>(
                IrOpcodeValue::JSDefineKeyedOwnProperty as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSDefineKeyedOwnProperty".p(),
                5,
                1,
                1,
                0,
                1,
                2,
                access,
            )
            .cast()
    }

    pub unsafe fn define_named_own_property(
        &self,
        in_literal: bool,
        name: NameRef,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let parameters = DefineNamedOwnPropertyParameters::new(in_literal, name, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<DefineNamedOwnPropertyParameters>, OpHash<DefineNamedOwnPropertyParameters>>(
                IrOpcodeValue::JSDefineNamedOwnProperty as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSDefineNamedOwnProperty".p(),
                DEFINE_NAMED_OWN_PROPERTY_ARITY as usize,
                1,
                1,
                0,
                1,
                2,
                parameters,
            )
            .cast()
    }
}

pub const DEFINE_NAMED_OWN_PROPERTY_ARITY: i32 = 1 + 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn delete_property(&self) -> Ptr<Operator> {
        // --
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::JSDeleteProperty as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* opcode */ OperatorProperty::NoProperties,
            ),
            c"JSDeleteProperty".p(),
            3,
            1,
            1,
            1,
            1,
            2,
        )
    }

    pub unsafe fn create_generator_object(&self, bytecode_array: Handle_2<BytecodeArray>) -> Ptr<Operator> {
        let parameters = CreateGeneratorObjectParameters::new(bytecode_array);
        // --
        // name
        // counts
        // parameters
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateGeneratorObjectParameters>, OpHash<CreateGeneratorObjectParameters>>(
                IrOpcodeValue::JSCreateGeneratorObject as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* opcode */ OperatorProperty::NoThrow),
                c"JSCreateGeneratorObject".p(),
                2,
                1,
                1,
                1,
                1,
                0,
                parameters,
            )
            .cast()
    }

    pub unsafe fn load_global(
        &self,
        name: NameRef,
        feedback: Ptr<FeedbackSource>,
        typeof_mode: TypeofMode,
    ) -> Ptr<Operator> {
        let parameters = LoadGlobalParameters::new(name, *feedback, typeof_mode);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<LoadGlobalParameters>, OpHash<LoadGlobalParameters>>(
                IrOpcodeValue::JSLoadGlobal as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSLoadGlobal".p(),
                LOAD_GLOBAL_ARITY as usize,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }
}

pub const LOAD_GLOBAL_ARITY: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn store_global(
        &self,
        language_mode: LanguageMode,
        name: NameRef,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let parameters = StoreGlobalParameters::new(language_mode, *feedback, name);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<StoreGlobalParameters>, OpHash<StoreGlobalParameters>>(
                IrOpcodeValue::JSStoreGlobal as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSStoreGlobal".p(),
                STORE_GLOBAL_ARITY as usize,
                1,
                1,
                0,
                1,
                2,
                parameters,
            )
            .cast()
    }
}

pub const STORE_GLOBAL_ARITY: i32 = 1 + 1;

impl JSOperatorBuilder {
    pub unsafe fn has_context_extension(&self, depth: usize) -> Ptr<Operator> {
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<usize>, OpHash<usize>>(
                IrOpcodeValue::JSHasContextExtension as u16,
                bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
                c"JSHasContextExtension".p(),
                0,
                1,
                1,
                1,
                1,
                0,
                depth,
            )
            .cast()
    }

    pub unsafe fn load_context_no_cell(&self, depth: usize, index: usize, immutable: bool) -> Ptr<Operator> {
        rt::local!(access = ContextAccess::construct(depth, index, immutable));
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(
                IrOpcodeValue::JSLoadContextNoCell as u16,
                bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
                c"JSLoadContextNoCell".p(),
                0,
                1,
                1,
                1,
                1,
                0,
                *access,
            )
            .cast()
    }

    pub unsafe fn load_context(&self, depth: usize, index: usize) -> Ptr<Operator> {
        rt::local!(access = ContextAccess::construct(depth, index, false));
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(
                IrOpcodeValue::JSLoadContext as u16,
                bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
                c"JSLoadContext".p(),
                0,
                1,
                1,
                1,
                1,
                1,
                *access,
            )
            .cast()
    }

    pub unsafe fn store_context_no_cell(&self, depth: usize, index: usize) -> Ptr<Operator> {
        rt::local!(access = ContextAccess::construct(depth, index, false));
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(
                IrOpcodeValue::JSStoreContextNoCell as u16,
                bitor(OperatorProperty::NoRead, /* flags */ OperatorProperty::NoThrow),
                c"JSStoreContextNoCell".p(),
                1,
                1,
                1,
                0,
                1,
                0,
                *access,
            )
            .cast()
    }

    pub unsafe fn store_context(&self, depth: usize, index: usize) -> Ptr<Operator> {
        rt::local!(access = ContextAccess::construct(depth, index, false));
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ContextAccess>, OpHash<ContextAccess>>(
                IrOpcodeValue::JSStoreContext as u16,
                bitor(OperatorProperty::NoRead, /* flags */ OperatorProperty::NoThrow),
                c"JSStoreContext".p(),
                1,
                1,
                1,
                0,
                1,
                1,
                *access,
            )
            .cast()
    }

    pub unsafe fn load_module(&self, cell_index: i32) -> Ptr<Operator> {
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::JSLoadModule as u16,
                bitor(OperatorProperty::NoWrite, /* flags */ OperatorProperty::NoThrow),
                c"JSLoadModule".p(),
                1,
                1,
                1,
                1,
                1,
                0,
                cell_index,
            )
            .cast()
    }

    pub unsafe fn get_import_meta(&self) -> Ptr<Operator> {
        // --
        // opcode
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::JSGetImportMeta as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(/* flags */ OperatorProperty::NoProperties),
            c"JSGetImportMeta".p(),
            0,
            1,
            1,
            1,
            1,
            2,
        )
    }

    pub unsafe fn store_module(&self, cell_index: i32) -> Ptr<Operator> {
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::JSStoreModule as u16,
                bitor(OperatorProperty::NoRead, /* flags */ OperatorProperty::NoThrow),
                c"JSStoreModule".p(),
                2,
                1,
                1,
                0,
                1,
                0,
                cell_index,
            )
            .cast()
    }

    pub unsafe fn create_arguments(&self, type_: CreateArgumentsType) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateArgumentsType>, OpHash<CreateArgumentsType>>(
                IrOpcodeValue::JSCreateArguments as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::Eliminatable,
                ),
                c"JSCreateArguments".p(),
                1,
                1,
                0,
                1,
                1,
                0,
                type_,
            )
            .cast()
    }

    pub unsafe fn create_array(
        &self,
        arity: usize,
        site: OptionalAllocationSiteRef,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        // constructor, new_target, arg1, ..., argN
        let value_input_count = (arity as i32).wrapping_add(2);
        let parameters = CreateArrayParameters::new(arity, site, *feedback);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateArrayParameters>, OpHash<CreateArrayParameters>>(
                IrOpcodeValue::JSCreateArray as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCreateArray".p(),
                value_input_count as usize,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn create_array_iterator(&self, kind: IterationKind) -> Ptr<Operator> {
        let parameters = CreateArrayIteratorParameters::new(kind);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateArrayIteratorParameters>, OpHash<CreateArrayIteratorParameters>>(
                IrOpcodeValue::JSCreateArrayIterator as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::Eliminatable,
                ),
                c"JSCreateArrayIterator".p(),
                1,
                1,
                1,
                1,
                1,
                0,
                parameters,
            )
            .cast()
    }

    pub unsafe fn create_async_function_object(&self, register_count: i32) -> Ptr<Operator> {
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<i32>, OpHash<i32>>(
                IrOpcodeValue::JSCreateAsyncFunctionObject as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* flags */ OperatorProperty::Eliminatable,
                ),
                c"JSCreateAsyncFunctionObject".p(),
                3,
                1,
                1,
                1,
                1,
                0,
                register_count,
            )
            .cast()
    }

    pub unsafe fn create_collection_iterator(
        &self,
        collection_kind: CollectionKind,
        iteration_kind: IterationKind,
    ) -> Ptr<Operator> {
        let parameters = CreateCollectionIteratorParameters::new(collection_kind, iteration_kind);
        self.zone().make_operator1::<_, OpEqualTo<CreateCollectionIteratorParameters>, OpHash<CreateCollectionIteratorParameters>>(IrOpcodeValue::JSCreateCollectionIterator as u16, <Flags<OperatorProperty, u8>>::from_flag_operator_property(OperatorProperty::Eliminatable), c"JSCreateCollectionIterator".p(), 1, 1, 1, 1, 1, 0, parameters).cast()
    }

    pub unsafe fn create_bound_function(&self, arity: usize, map: MapRef) -> Ptr<Operator> {
        // bound_target_function, bound_this, arg1, ..., argN
        let value_input_count = (arity as i32).wrapping_add(2);
        let parameters = CreateBoundFunctionParameters::new(arity, map);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateBoundFunctionParameters>, OpHash<CreateBoundFunctionParameters>>(
                IrOpcodeValue::JSCreateBoundFunction as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::Eliminatable,
                ),
                c"JSCreateBoundFunction".p(),
                value_input_count as usize,
                1,
                1,
                1,
                1,
                0,
                parameters,
            )
            .cast()
    }

    pub unsafe fn create_closure(&self, shared_info: SharedFunctionInfoRef) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<SharedFunctionInfoRef>, OpHash<SharedFunctionInfoRef>>(
                IrOpcodeValue::JSCreateClosure as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::Eliminatable,
                ),
                c"JSCreateClosure".p(),
                CREATE_CLOSURE_ARITY as usize,
                1,
                1,
                1,
                1,
                0,
                shared_info,
            )
            .cast()
    }
}

pub const CREATE_CLOSURE_ARITY: i32 = 1;

// DCHECK_EQ(IrOpcode::JSCreateClosure, op->opcode());
pub unsafe fn shared_function_info_of(op: Ptr<Operator>) -> SharedFunctionInfoRef {
    *op_parameter::<SharedFunctionInfoRef, OpEqualTo<SharedFunctionInfoRef>, OpHash<SharedFunctionInfoRef>>(op)
}

impl JSOperatorBuilder {
    pub unsafe fn create_literal_array(
        &self,
        description: ArrayBoilerplateDescriptionRef,
        feedback: Ptr<FeedbackSource>,
        literal_flags: i32,
        number_of_elements: i32,
    ) -> Ptr<Operator> {
        let parameters = CreateLiteralParameters::new(description.base, *feedback, number_of_elements, literal_flags);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateLiteralParameters>, OpHash<CreateLiteralParameters>>(
                IrOpcodeValue::JSCreateLiteralArray as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                c"JSCreateLiteralArray".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn create_empty_literal_array(&self, feedback: Ptr<FeedbackSource>) -> Ptr<Operator> {
        let parameters = FeedbackParameter::new(*feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<FeedbackParameter>, OpHash<FeedbackParameter>>(
                IrOpcodeValue::JSCreateEmptyLiteralArray as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::Eliminatable,
                ),
                c"JSCreateEmptyLiteralArray".p(),
                CREATE_EMPTY_LITERAL_ARRAY_ARITY as usize,
                1,
                1,
                1,
                1,
                0,
                parameters,
            )
            .cast()
    }
}

pub const CREATE_EMPTY_LITERAL_ARRAY_ARITY: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn create_array_from_iterable(&self) -> Ptr<Operator> {
        // --
        // opcode
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::JSCreateArrayFromIterable as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSCreateArrayFromIterable".p(),
            1,
            1,
            1,
            1,
            1,
            2,
        )
    }

    pub unsafe fn create_literal_object(
        &self,
        constant_properties: ObjectBoilerplateDescriptionRef,
        feedback: Ptr<FeedbackSource>,
        literal_flags: i32,
        number_of_properties: i32,
    ) -> Ptr<Operator> {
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
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateLiteralParameters>, OpHash<CreateLiteralParameters>>(
                IrOpcodeValue::JSCreateLiteralObject as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                c"JSCreateLiteralObject".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn set_prototype_properties(
        &self,
        constant_properties: ObjectBoilerplateDescriptionRef,
        source: FeedbackSource,
    ) -> Ptr<Operator> {
        let parameters = SetPrototypePropertiesParameters::new(constant_properties, source);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<SetPrototypePropertiesParameters>, OpHash<SetPrototypePropertiesParameters>>(
                IrOpcodeValue::JSSetPrototypeProperties as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                c"JSSetPrototypeProperties".p(),
                1,
                1,
                1,
                0,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn get_template_object(
        &self,
        description: TemplateObjectDescriptionRef,
        shared: SharedFunctionInfoRef,
        feedback: Ptr<FeedbackSource>,
    ) -> Ptr<Operator> {
        let parameters = GetTemplateObjectParameters::new(description, shared, *feedback);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<GetTemplateObjectParameters>, OpHash<GetTemplateObjectParameters>>(
                IrOpcodeValue::JSGetTemplateObject as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoThrow,
                ),
                c"JSGetTemplateObject".p(),
                1,
                1,
                1,
                1,
                1,
                0,
                parameters,
            )
            .cast()
    }

    pub unsafe fn clone_object(&self, feedback: Ptr<FeedbackSource>, literal_flags: i32) -> Ptr<Operator> {
        let parameters = CloneObjectParameters::new(*feedback, literal_flags);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CloneObjectParameters>, OpHash<CloneObjectParameters>>(
                IrOpcodeValue::JSCloneObject as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                c"JSCloneObject".p(),
                2,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn stack_check(&self, kind: StackCheckKind) -> Ptr<Operator> {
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
        self.zone()
            .make_operator1::<_, OpEqualTo<StackCheckKind>, OpHash<StackCheckKind>>(
                IrOpcodeValue::JSStackCheck as u16,
                properties,
                c"JSStackCheck".p(),
                0,
                1,
                1,
                0,
                1,
                2,
                kind,
            )
            .cast()
    }

    pub unsafe fn create_empty_literal_object(&self) -> Ptr<Operator> {
        // --
        // opcode
        // name
        // counts
        self.zone().make_operator(
            IrOpcodeValue::JSCreateEmptyLiteralObject as u16,
            <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                /* properties */ OperatorProperty::NoProperties,
            ),
            c"JSCreateEmptyLiteralObject".p(),
            0,
            1,
            1,
            1,
            1,
            2,
        )
    }

    pub unsafe fn create_literal_regexp(
        &self,
        constant_pattern: StringRef,
        feedback: Ptr<FeedbackSource>,
        literal_flags: i32,
    ) -> Ptr<Operator> {
        let parameters = CreateLiteralParameters::new(constant_pattern.base.base, *feedback, -1, literal_flags);
        // --
        // opcode
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateLiteralParameters>, OpHash<CreateLiteralParameters>>(
                IrOpcodeValue::JSCreateLiteralRegExp as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* properties */ OperatorProperty::NoProperties,
                ),
                c"JSCreateLiteralRegExp".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn create_function_context(
        &self,
        scope_info: ScopeInfoRef,
        slot_count: i32,
        scope_type: ScopeType,
    ) -> Ptr<Operator> {
        let parameters = CreateFunctionContextParameters::new(scope_info, slot_count, scope_type);
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<CreateFunctionContextParameters>, OpHash<CreateFunctionContextParameters>>(
                IrOpcodeValue::JSCreateFunctionContext as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCreateFunctionContext".p(),
                0,
                1,
                1,
                1,
                1,
                2,
                parameters,
            )
            .cast()
    }

    pub unsafe fn create_catch_context(&self, scope_info: ScopeInfoRef) -> Ptr<Operator> {
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>>(
                IrOpcodeValue::JSCreateCatchContext as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCreateCatchContext".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                scope_info,
            )
            .cast()
    }

    pub unsafe fn create_with_context(&self, scope_info: ScopeInfoRef) -> Ptr<Operator> {
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>>(
                IrOpcodeValue::JSCreateWithContext as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCreateWithContext".p(),
                1,
                1,
                1,
                1,
                1,
                2,
                scope_info,
            )
            .cast()
    }

    pub unsafe fn create_block_context(&self, scope_info: ScopeInfoRef) -> Ptr<Operator> {
        // --
        // name
        // counts
        // parameter
        self.zone()
            .make_operator1::<_, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>>(
                IrOpcodeValue::JSCreateBlockContext as u16,
                <Flags<OperatorProperty, u8>>::from_flag_operator_property(
                    /* opcode */ OperatorProperty::NoProperties,
                ),
                c"JSCreateBlockContext".p(),
                0,
                1,
                1,
                1,
                1,
                2,
                scope_info,
            )
            .cast()
    }
}

// DCHECK(IrOpcode::JSCreateBlockContext == op->opcode() || IrOpcode::JSCreateWithContext == op->opcode() ||
//     IrOpcode::JSCreateCatchContext == op->opcode());
pub unsafe fn scope_info_of(op: Ptr<Operator>) -> ScopeInfoRef {
    *op_parameter::<ScopeInfoRef, OpEqualTo<ScopeInfoRef>, OpHash<ScopeInfoRef>>(op)
}

pub unsafe fn eq_scope_info_ref(lhs: ScopeInfoRef, rhs: ScopeInfoRef) -> bool {
    lhs.object().base.location() == rhs.object().base.location()
}

rt::forward!(ScopeInfoRef as EqWithLhs: eq(lhs: Self, rhs: Self) -> bool = eq_scope_info_ref);

pub unsafe fn ne_scope_info_ref(lhs: ScopeInfoRef, rhs: ScopeInfoRef) -> bool { !eq_scope_info_ref(lhs, rhs) }

pub unsafe fn hash_value_scope_info_ref(ref_: ScopeInfoRef) -> usize { ref_.object().base.location().raw() as usize }

rt::forward!(ScopeInfoRef as HashValueWithId: hash_value(ref_: Self) -> usize = hash_value_scope_info_ref);

pub unsafe fn print_scope_info_ref(os: Ptr<ostream>, ref_: ScopeInfoRef) -> Ptr<ostream> {
    print_brief(os, Ptr::to(&mut Brief::new(ref_.object().deref().base.base)))
}

rt::forward!(Ptr<ostream> as operator::OpShl<ScopeInfoRef>: op_shl(os: Self, ref_: ScopeInfoRef) -> Self = print_scope_info_ref);
