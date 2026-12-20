// Copyright 2013 the V8 project authors. All rights reserved.
// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/js-operator.cc, src/compiler/js-operator.h

use crate::include::v8_internal::kNullAddress;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__math::traits::isnan;
use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__variant::monostate::monostate;
use crate::lib::variant::{
    holds_alternative_monostate_2c3a, op_eq_monostate_4c9c, variant_monostate_1e5d, visit_Lambda_1422,
    visit_Lambda_84fe,
};
use crate::src::base::bit_field::{
    BitField_CallFeedbackRelation_26_2, BitField_ConvertReceiverMode_30_2, BitField_SpeculationMode_28_2,
    BitField_bool_0_1, BitField_u32_15_15, BitField_u32_16_16, BitField_u32_1_31, BitField_usize_0_15,
    BitField_usize_0_16, BitField_usize_0_26,
};
use crate::src::base::hashing::hash_combine;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::signature::FunctionSig;
use crate::src::codegen::tnode::{TNode_FeedbackCell, TNode_HeapObject, TNode_Object, TNode_Oddball, TNode_Smi};
use crate::src::common::globals::{
    CollectionKind, ConvertReceiverMode, CreateArgumentsType, IterationKind, LanguageMode, ScopeType, SpeculationMode,
    TypeofMode, collection_kind, convert_receiver_mode, iteration_kind, language_mode, op_shl_CollectionKind,
    op_shl_ConvertReceiverMode, op_shl_IterationKind, op_shl_LanguageMode, op_shl_SpeculationMode,
};
use crate::src::compiler::common_operator::FrameState;
use crate::src::compiler::feedback_source::{FeedbackSource, FeedbackSource_Hash};
use crate::src::compiler::globals::{CallFeedbackRelation, StackCheckKind, op_shl_CallFeedbackRelation, stack_check_kind};
use crate::src::compiler::heap_refs::{
    AllocationSiteRef, ArrayBoilerplateDescriptionRef, FeedbackCellRef, HeapObjectRef, MapRef, NameRef,
    ObjectBoilerplateDescriptionRef, OptionalAllocationSiteRef, OptionalAllocationSiteRef_ArrowOperatorHelper,
    ScopeInfoRef, SharedFunctionInfoRef, StringRef, TemplateObjectDescriptionRef,
};
use crate::src::compiler::js_graph::JSGraph;
use crate::src::compiler::js_heap_broker::{JSHeapBroker, MakeRef_FeedbackCell};
use crate::src::compiler::node::{Control, Effect, Node, NodeWrapper};
use crate::src::compiler::node_matchers::{HeapObjectMatcher, ValueMatcher_Handle_HeapObject_25};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::{
    OpParameter_CallForwardVarargsParameters, OpParameter_CallParameters, OpParameter_CallRuntimeParameters,
    OpParameter_CloneObjectParameters, OpParameter_ConstructParameters, OpParameter_ContextAccess,
    OpParameter_CreateArgumentsType, OpParameter_CreateArrayIteratorParameters, OpParameter_CreateArrayParameters,
    OpParameter_CreateBoundFunctionParameters, OpParameter_CreateFunctionContextParameters,
    OpParameter_CreateGeneratorObjectParameters, OpParameter_CreateLiteralParameters,
    OpParameter_DefineNamedOwnPropertyParameters, OpParameter_EmbeddedHintParameter, OpParameter_FeedbackParameter,
    OpParameter_ForInParameters, OpParameter_ForOfNextParameters, OpParameter_GetIteratorParameters,
    OpParameter_GetTemplateObjectParameters, OpParameter_JSWasmCallParameters, OpParameter_LoadGlobalParameters,
    OpParameter_NamedAccess, OpParameter_PropertyAccess, OpParameter_ScopeInfoRef,
    OpParameter_SetPrototypePropertiesParameters, OpParameter_SharedFunctionInfoRef, OpParameter_StoreGlobalParameters,
    OpParameter_ToObjectMode, OpParameter_ce44, OpParameter_e2f6, OpParameter_i32, Operator, Operator1_ToObjectMode,
    Operator_PrintVerbosity, op_or,
};
use crate::src::compiler::turbofan_types::Type;
use crate::src::copies::base::flags::Flags_Property_u8;
use crate::src::copies::base::hashing::{
    hash_combine_FunctionId_usize, hash_combine_LanguageMode_usize, hash_combine_LanguageMode_usize_ptr_usize,
    hash_combine_NativeModule_ptr_9720, hash_combine_bool_usize_ptr_usize, hash_combine_u32_CallFrequency_usize,
    hash_combine_usize_ForInMode, hash_combine_usize_i32, hash_combine_usize_ptr,
    hash_combine_usize_ptr_FeedbackSource, hash_combine_usize_ptr_LanguageMode_usize, hash_combine_usize_ptr_i32,
    hash_combine_usize_ptr_i32_i32, hash_combine_usize_ptr_usize_i32_i32, hash_combine_usize_ptr_usize_ptr_usize,
    hash_combine_usize_usize_bool, hash_combine_usize_usize_ptr, hash_combine_usize_usize_usize,
};
use crate::src::copies::base::lazy_instance::LeakyObject_JSOperatorGlobalCache;
use crate::src::copies::base::logging::CmpEQImpl_usize_u32;
use crate::src::copies::base::macros::bit_cast_u32_f32;
use crate::src::copies::lib::__vector::vector::vector_WasmFunction;
use crate::src::handles::handles::{Handle_BytecodeArray, Handle_WasmInternalFunction};
use crate::src::objects::casting::Cast_FeedbackCell_HeapObject_Handle;
use crate::src::objects::objects::Brief;
use crate::src::objects::type_hints::{
    BinaryOperationHint, CompareOperationHint, op_shl_BinaryOperationHint, op_shl_CompareOperationHint,
};
use crate::src::runtime::runtime::{Runtime, Runtime_Function, Runtime_FunctionId};
use crate::src::wasm::value_type::{ValueKind, kF32, kF64, kI32, kI64, kRef, kRefNull};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::zone::zone::{Zone, ZoneObject};

pub unsafe fn AddressOrNull_AllocationSiteRef(ref_: OptionalAllocationSiteRef) -> usize {
    if !ref_.has_value() {
        return kNullAddress;
    }
    AllocationSiteRef::object(OptionalAllocationSiteRef_ArrowOperatorHelper::op_arrow(&mut ref_.op_arrow()))
        .base
        .address()
}

pub unsafe fn UndefinedConstant(jsgraph: *mut JSGraph) -> TNode_Oddball {
    TNode_Oddball::UncheckedCast(JSGraph::UndefinedConstant(jsgraph).to_Node_ptr())
}

impl JSCreateClosureNode {
    pub unsafe fn GetFeedbackCellRefChecked(this: *const Self, broker: *mut JSHeapBroker) -> FeedbackCellRef {
        let m = HeapObjectMatcher::new((*this).feedback_cell().to_Node_ptr());
        rt::check!(
            ValueMatcher_Handle_HeapObject_25::HasResolvedValue(&raw const m.base),
            V8_Fatal,
            c"m.HasResolvedValue()"
        );
        MakeRef_FeedbackCell(
            broker,
            Cast_FeedbackCell_HeapObject_Handle(
                *ValueMatcher_Handle_HeapObject_25::ResolvedValue(&raw const m.base),
                SourceLocation::CurrentIfDebug(),
            ),
        )
    }
}

pub unsafe fn op_shl_CallFrequency_ref(os: *mut ostream, f: *const CallFrequency) -> *mut ostream {
    if (*f).IsUnknown() {
        return op_shl_char_traits_i8_i8_ptr(os, c"unknown".as_ptr());
    }
    ostream::op_shl_f32(os, (*f).value())
}

pub unsafe fn op_shl_ConstructForwardVarargsParameters_ref(
    os: *mut ostream,
    p: *const ConstructForwardVarargsParameters,
) -> *mut ostream {
    ostream::op_shl_u32(
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(os, (*p).arity()), c", ".as_ptr()),
        (*p).start_index(),
    )
}

pub unsafe fn ConstructForwardVarargsParametersOf(op: *const Operator) -> *const ConstructForwardVarargsParameters {
    OpParameter_e2f6(op)
}

pub unsafe fn op_eq_ConstructParameters_ref(lhs: *const ConstructParameters, rhs: *const ConstructParameters) -> bool {
    ConstructParameters::arity(lhs) == ConstructParameters::arity(rhs)
        && CallFrequency::op_eq(ConstructParameters::frequency(lhs), ConstructParameters::frequency(rhs))
        && crate::src::compiler::feedback_source::op_eq(
            *ConstructParameters::feedback(lhs),
            *ConstructParameters::feedback(rhs),
        )
}

pub unsafe fn op_ne_ConstructParameters_ref(lhs: *const ConstructParameters, rhs: *const ConstructParameters) -> bool {
    !op_eq_ConstructParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_ConstructParameters_ref(p: *const ConstructParameters) -> usize {
    hash_combine_u32_CallFrequency_usize(
        ConstructParameters::arity(p),
        ConstructParameters::frequency(p),
        &rt::zeroed!(FeedbackSource_Hash).call(ConstructParameters::feedback(p)),
    )
}

pub unsafe fn op_shl_ConstructParameters_ref(os: *mut ostream, p: *const ConstructParameters) -> *mut ostream {
    op_shl_CallFrequency_ref(
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_u32(os, ConstructParameters::arity(p)), c", ".as_ptr()),
        ConstructParameters::frequency(p),
    )
}

pub unsafe fn ConstructParametersOf(op: *const Operator) -> *const ConstructParameters {
    OpParameter_ConstructParameters(op)
}

pub unsafe fn op_shl_CallParameters_ref(os: *mut ostream, p: *const CallParameters) -> *mut ostream {
    op_shl_CallFeedbackRelation(
        op_shl_char_traits_i8_i8_ptr(
            op_shl_SpeculationMode(
                op_shl_char_traits_i8_i8_ptr(
                    op_shl_ConvertReceiverMode(
                        op_shl_char_traits_i8_i8_ptr(
                            op_shl_CallFrequency_ref(
                                op_shl_char_traits_i8_i8_ptr(
                                    ostream::op_shl_usize(os, CallParameters::arity(p)),
                                    c", ".as_ptr(),
                                ),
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

pub unsafe fn CallParametersOf(op: *const Operator) -> *const CallParameters { OpParameter_CallParameters(op) }

pub unsafe fn op_shl_CallForwardVarargsParameters_ref(
    os: *mut ostream,
    p: *const CallForwardVarargsParameters,
) -> *mut ostream {
    ostream::op_shl_u32(
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(os, (*p).arity()), c", ".as_ptr()),
        (*p).start_index(),
    )
}

pub unsafe fn CallForwardVarargsParametersOf(op: *const Operator) -> *const CallForwardVarargsParameters {
    OpParameter_CallForwardVarargsParameters(op)
}

pub unsafe fn op_eq_CallRuntimeParameters_ref(
    lhs: *const CallRuntimeParameters,
    rhs: *const CallRuntimeParameters,
) -> bool {
    (*lhs).id() == (*rhs).id() && (*lhs).arity() == (*rhs).arity()
}

pub unsafe fn op_ne_CallRuntimeParameters_ref(
    lhs: *const CallRuntimeParameters,
    rhs: *const CallRuntimeParameters,
) -> bool {
    !op_eq_CallRuntimeParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CallRuntimeParameters_ref(p: *const CallRuntimeParameters) -> usize {
    hash_combine_FunctionId_usize((*p).id(), &(*p).arity())
}

pub unsafe fn op_shl_CallRuntimeParameters_ref(os: *mut ostream, p: *const CallRuntimeParameters) -> *mut ostream {
    ostream::op_shl_usize(
        op_shl_char_traits_i8_i8_ptr(crate::src::runtime::runtime::op_shl(os, (*p).id()), c", ".as_ptr()),
        (*p).arity(),
    )
}

pub unsafe fn CallRuntimeParametersOf(op: *const Operator) -> *const CallRuntimeParameters {
    OpParameter_CallRuntimeParameters(op)
}

impl ContextAccess {
    pub unsafe fn ctor(this: *mut Self, depth: usize, index: usize, immutable: bool) {
        (*this).immutable_and_depth_ = BitField_bool_0_1::encode(immutable) | BitField_u32_1_31::encode(depth as u32);
        (*this).index_ = index as u32;
        let _cmp = CmpEQImpl_usize_u32(depth, BitField_u32_1_31::decode((*this).immutable_and_depth_));
        rt::check!(_cmp, V8_Fatal, c"depth == DepthField::decode(immutable_and_depth_)");
    }
}

pub unsafe fn op_eq_ContextAccess_ref(lhs: *const ContextAccess, rhs: *const ContextAccess) -> bool {
    (*lhs).depth() == (*rhs).depth() && (*lhs).index() == (*rhs).index() && (*lhs).immutable() == (*rhs).immutable()
}

pub unsafe fn op_ne_ContextAccess_ref(lhs: *const ContextAccess, rhs: *const ContextAccess) -> bool {
    !op_eq_ContextAccess_ref(lhs, rhs)
}

pub unsafe fn hash_value_ContextAccess_ref(access: *const ContextAccess) -> usize {
    hash_combine_usize_usize_bool((*access).depth(), &(*access).index(), &(*access).immutable())
}

pub unsafe fn op_shl_ContextAccess_ref(os: *mut ostream, access: *const ContextAccess) -> *mut ostream {
    ostream::op_shl_bool(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_usize(
                op_shl_char_traits_i8_i8_ptr(ostream::op_shl_usize(os, (*access).depth()), c", ".as_ptr()),
                (*access).index(),
            ),
            c", ".as_ptr(),
        ),
        (*access).immutable(),
    )
}

pub unsafe fn ContextAccessOf(op: *const Operator) -> *const ContextAccess { OpParameter_ContextAccess(op) }

pub unsafe fn op_eq_CreateFunctionContextParameters_ref(
    lhs: *const CreateFunctionContextParameters,
    rhs: *const CreateFunctionContextParameters,
) -> bool {
    ScopeInfoRef::object(&raw const (*lhs).scope_info_).base.location()
        == ScopeInfoRef::object(&raw const (*rhs).scope_info_).base.location()
        && (*lhs).slot_count() == (*rhs).slot_count()
        && (*lhs).scope_type() == (*rhs).scope_type()
}

pub unsafe fn op_ne_CreateFunctionContextParameters_ref(
    lhs: *const CreateFunctionContextParameters,
    rhs: *const CreateFunctionContextParameters,
) -> bool {
    !op_eq_CreateFunctionContextParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CreateFunctionContextParameters_ref(
    parameters: *const CreateFunctionContextParameters,
) -> usize {
    hash_combine_usize_ptr_i32_i32(
        ScopeInfoRef::object(&raw const (*parameters).scope_info_).base.location(),
        &(*parameters).slot_count(),
        &((*parameters).scope_type() as i32),
    )
}

pub unsafe fn op_shl_CreateFunctionContextParameters_ref(
    os: *mut ostream,
    parameters: *const CreateFunctionContextParameters,
) -> *mut ostream {
    crate::src::objects::scope_info::op_shl(
        op_shl_char_traits_i8_i8_ptr(ostream::op_shl_i32(os, (*parameters).slot_count()), c", ".as_ptr()),
        (*parameters).scope_type(),
    )
}

pub unsafe fn CreateFunctionContextParametersOf(op: *const Operator) -> *const CreateFunctionContextParameters {
    OpParameter_CreateFunctionContextParameters(op)
}

pub unsafe fn op_eq_DefineNamedOwnPropertyParameters_ref(
    lhs: *const DefineNamedOwnPropertyParameters,
    rhs: *const DefineNamedOwnPropertyParameters,
) -> bool {
    DefineNamedOwnPropertyParameters::in_literal(lhs) == DefineNamedOwnPropertyParameters::in_literal(rhs)
        && NameRef::object(&raw const (*lhs).name_).base.location()
            == NameRef::object(&raw const (*rhs).name_).base.location()
        && crate::src::compiler::feedback_source::op_eq(
            *DefineNamedOwnPropertyParameters::feedback(lhs),
            *DefineNamedOwnPropertyParameters::feedback(rhs),
        )
}

pub unsafe fn op_ne_DefineNamedOwnPropertyParameters_ref(
    lhs: *const DefineNamedOwnPropertyParameters,
    rhs: *const DefineNamedOwnPropertyParameters,
) -> bool {
    !op_eq_DefineNamedOwnPropertyParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_DefineNamedOwnPropertyParameters_ref(p: *const DefineNamedOwnPropertyParameters) -> usize {
    hash_combine_bool_usize_ptr_usize(
        DefineNamedOwnPropertyParameters::in_literal(p),
        NameRef::object(&raw const (*p).name_).base.location(),
        &rt::zeroed!(FeedbackSource_Hash).call(DefineNamedOwnPropertyParameters::feedback(p)),
    )
}

pub unsafe fn op_shl_DefineNamedOwnPropertyParameters_ref(
    os: *mut ostream,
    p: *const DefineNamedOwnPropertyParameters,
) -> *mut ostream {
    crate::src::objects::objects::op_shl(os, &Brief::new_1(NameRef::object(&raw const (*p).name_).op_deref().base.base))
}

pub unsafe fn DefineNamedOwnPropertyParametersOf(op: *const Operator) -> *const DefineNamedOwnPropertyParameters {
    OpParameter_DefineNamedOwnPropertyParameters(op)
}

pub unsafe fn op_eq_FeedbackParameter_ref(lhs: *const FeedbackParameter, rhs: *const FeedbackParameter) -> bool {
    crate::src::compiler::feedback_source::op_eq(*FeedbackParameter::feedback(lhs), *FeedbackParameter::feedback(rhs))
}

pub unsafe fn op_ne_FeedbackParameter_ref(lhs: *const FeedbackParameter, rhs: *const FeedbackParameter) -> bool {
    !op_eq_FeedbackParameter_ref(lhs, rhs)
}

pub unsafe fn hash_value_FeedbackParameter_ref(p: *const FeedbackParameter) -> usize {
    rt::zeroed!(FeedbackSource_Hash).call(FeedbackParameter::feedback(p))
}

pub unsafe fn op_shl_FeedbackParameter_ref(os: *mut ostream, p: *const FeedbackParameter) -> *mut ostream {
    crate::src::compiler::feedback_source::op_shl(os, FeedbackParameter::feedback(p))
}

pub unsafe fn FeedbackParameterOf(op: *const Operator) -> *const FeedbackParameter { OpParameter_FeedbackParameter(op) }

pub unsafe fn op_eq_EmbeddedHintParameter_ref(
    lhs: *const EmbeddedHintParameter,
    rhs: *const EmbeddedHintParameter,
) -> bool {
    op_eq_monostate_4c9c(EmbeddedHintParameter::hint(lhs), EmbeddedHintParameter::hint(rhs))
}

pub unsafe fn op_ne_EmbeddedHintParameter_ref(
    lhs: *const EmbeddedHintParameter,
    rhs: *const EmbeddedHintParameter,
) -> bool {
    !op_eq_EmbeddedHintParameter_ref(lhs, rhs)
}

pub unsafe fn hash_value_EmbeddedHintParameter_ref(p: *const EmbeddedHintParameter) -> usize {
    visit_Lambda_1422(&mut hash_value_Lambda { _empty: 0 }, EmbeddedHintParameter::hint(p))
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct hash_value_Lambda {
    pub _empty: u8,
}

impl hash_value_Lambda {
    #[inline]
    pub unsafe fn call_monostate(this: *const Self, hint: monostate) -> usize { 0 }

    #[inline]
    pub unsafe fn call_BinaryOperationHint(this: *const Self, hint: BinaryOperationHint) -> usize { hint as usize }

    #[inline]
    pub unsafe fn call_CompareOperationHint(this: *const Self, hint: CompareOperationHint) -> usize { hint as usize }
}

pub unsafe fn op_shl_EmbeddedHintParameter_ref(os: *mut ostream, p: *const EmbeddedHintParameter) -> *mut ostream {
    visit_Lambda_84fe(&mut op_shl_Lambda { os }, EmbeddedHintParameter::hint(p));
    os
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct op_shl_Lambda {
    pub os: *mut ostream,
}

impl op_shl_Lambda {
    #[inline]
    pub unsafe fn call_monostate(this: *const Self, hint: monostate) {
        op_shl_char_traits_i8_i8_ptr((*this).os, c"Invalid".as_ptr());
    }

    #[inline]
    pub unsafe fn call_BinaryOperationHint(this: *const Self, hint: BinaryOperationHint) {
        op_shl_BinaryOperationHint((*this).os, hint);
    }

    #[inline]
    pub unsafe fn call_CompareOperationHint(this: *const Self, hint: CompareOperationHint) {
        op_shl_CompareOperationHint((*this).os, hint);
    }
}

pub unsafe fn EmbeddedHintParameterOf(op: *const Operator) -> *const EmbeddedHintParameter {
    OpParameter_EmbeddedHintParameter(op)
}

pub unsafe fn op_eq_NamedAccess_ref(lhs: *const NamedAccess, rhs: *const NamedAccess) -> bool {
    NameRef::object(&raw const (*lhs).name_).base.location() == NameRef::object(&raw const (*rhs).name_).base.location()
        && NamedAccess::language_mode(lhs) == NamedAccess::language_mode(rhs)
        && crate::src::compiler::feedback_source::op_eq(*NamedAccess::feedback(lhs), *NamedAccess::feedback(rhs))
}

pub unsafe fn op_ne_NamedAccess_ref(lhs: *const NamedAccess, rhs: *const NamedAccess) -> bool {
    !op_eq_NamedAccess_ref(lhs, rhs)
}

pub unsafe fn hash_value_NamedAccess_ref(p: *const NamedAccess) -> usize {
    hash_combine_usize_ptr_LanguageMode_usize(
        NameRef::object(&raw const (*p).name_).base.location(),
        &NamedAccess::language_mode(p),
        &rt::zeroed!(FeedbackSource_Hash).call(NamedAccess::feedback(p)),
    )
}

pub unsafe fn op_shl_NamedAccess_ref(os: *mut ostream, p: *const NamedAccess) -> *mut ostream {
    op_shl_LanguageMode(
        op_shl_char_traits_i8_i8_ptr(
            crate::src::objects::objects::op_shl(
                os,
                &Brief::new_1(NameRef::object(&raw const (*p).name_).op_deref().base.base),
            ),
            c", ".as_ptr(),
        ),
        NamedAccess::language_mode(p),
    )
}

pub unsafe fn NamedAccessOf(op: *const Operator) -> *const NamedAccess { OpParameter_NamedAccess(op) }

pub unsafe fn op_shl_PropertyAccess_ref(os: *mut ostream, p: *const PropertyAccess) -> *mut ostream {
    crate::src::compiler::feedback_source::op_shl(
        op_shl_char_traits_i8_i8_ptr(op_shl_LanguageMode(os, PropertyAccess::language_mode(p)), c", ".as_ptr()),
        PropertyAccess::feedback(p),
    )
}

pub unsafe fn op_eq_PropertyAccess_ref(lhs: *const PropertyAccess, rhs: *const PropertyAccess) -> bool {
    PropertyAccess::language_mode(lhs) == PropertyAccess::language_mode(rhs)
        && crate::src::compiler::feedback_source::op_eq(*PropertyAccess::feedback(lhs), *PropertyAccess::feedback(rhs))
}

pub unsafe fn op_ne_PropertyAccess_ref(lhs: *const PropertyAccess, rhs: *const PropertyAccess) -> bool {
    !op_eq_PropertyAccess_ref(lhs, rhs)
}

pub unsafe fn PropertyAccessOf(op: *const Operator) -> *const PropertyAccess { OpParameter_PropertyAccess(op) }

pub unsafe fn hash_value_PropertyAccess_ref(p: *const PropertyAccess) -> usize {
    hash_combine_LanguageMode_usize(
        PropertyAccess::language_mode(p),
        rt::zeroed!(FeedbackSource_Hash).call(PropertyAccess::feedback(p)),
    )
}

pub unsafe fn op_eq_CreateGeneratorObjectParameters_ref(
    lhs: *const CreateGeneratorObjectParameters,
    rhs: *const CreateGeneratorObjectParameters,
) -> bool {
    (*lhs).bytecode_array.base.location() == (*rhs).bytecode_array.base.location()
}

pub unsafe fn op_ne_CreateGeneratorObjectParameters_ref(
    lhs: *const CreateGeneratorObjectParameters,
    rhs: *const CreateGeneratorObjectParameters,
) -> bool {
    !op_eq_CreateGeneratorObjectParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CreateGeneratorObjectParameters_ref(p: *const CreateGeneratorObjectParameters) -> usize {
    hash_combine_usize_ptr((*p).bytecode_array.base.location())
}

pub unsafe fn op_shl_CreateGeneratorObjectParameters_ref(
    os: *mut ostream,
    p: *const CreateGeneratorObjectParameters,
) -> *mut ostream {
    crate::src::objects::objects::op_shl(os, &Brief::new_1((*p).bytecode_array.op_deref().base.base))
}

pub unsafe fn CreateGeneratorObjectParametersOf(op: *const Operator) -> *const CreateGeneratorObjectParameters {
    OpParameter_CreateGeneratorObjectParameters(op)
}

pub unsafe fn op_eq_LoadGlobalParameters_ref(
    lhs: *const LoadGlobalParameters,
    rhs: *const LoadGlobalParameters,
) -> bool {
    NameRef::object(&raw const (*lhs).name_).base.location() == NameRef::object(&raw const (*rhs).name_).base.location()
        && crate::src::compiler::feedback_source::op_eq(
            *LoadGlobalParameters::feedback(lhs),
            *LoadGlobalParameters::feedback(rhs),
        )
        && LoadGlobalParameters::typeof_mode(lhs) == LoadGlobalParameters::typeof_mode(rhs)
}

pub unsafe fn op_ne_LoadGlobalParameters_ref(
    lhs: *const LoadGlobalParameters,
    rhs: *const LoadGlobalParameters,
) -> bool {
    !op_eq_LoadGlobalParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_LoadGlobalParameters_ref(p: *const LoadGlobalParameters) -> usize {
    hash_combine_usize_ptr_i32(
        NameRef::object(&raw const (*p).name_).base.location(),
        &LoadGlobalParameters::typeof_mode(p),
    )
}

pub unsafe fn op_shl_LoadGlobalParameters_ref(os: *mut ostream, p: *const LoadGlobalParameters) -> *mut ostream {
    ostream::op_shl_i32(
        op_shl_char_traits_i8_i8_ptr(
            crate::src::objects::objects::op_shl(
                os,
                &Brief::new_1(NameRef::object(&raw const (*p).name_).op_deref().base.base),
            ),
            c", ".as_ptr(),
        ),
        LoadGlobalParameters::typeof_mode(p),
    )
}

pub unsafe fn LoadGlobalParametersOf(op: *const Operator) -> *const LoadGlobalParameters {
    OpParameter_LoadGlobalParameters(op)
}

pub unsafe fn op_eq_StoreGlobalParameters_ref(
    lhs: *const StoreGlobalParameters,
    rhs: *const StoreGlobalParameters,
) -> bool {
    StoreGlobalParameters::language_mode(lhs) == StoreGlobalParameters::language_mode(rhs)
        && NameRef::object(&raw const (*lhs).name_).base.location()
            == NameRef::object(&raw const (*rhs).name_).base.location()
        && crate::src::compiler::feedback_source::op_eq(
            *StoreGlobalParameters::feedback(lhs),
            *StoreGlobalParameters::feedback(rhs),
        )
}

pub unsafe fn op_ne_StoreGlobalParameters_ref(
    lhs: *const StoreGlobalParameters,
    rhs: *const StoreGlobalParameters,
) -> bool {
    !op_eq_StoreGlobalParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_StoreGlobalParameters_ref(p: *const StoreGlobalParameters) -> usize {
    hash_combine_LanguageMode_usize_ptr_usize(
        StoreGlobalParameters::language_mode(p),
        NameRef::object(&raw const (*p).name_).base.location(),
        &rt::zeroed!(FeedbackSource_Hash).call(StoreGlobalParameters::feedback(p)),
    )
}

pub unsafe fn op_shl_StoreGlobalParameters_ref(os: *mut ostream, p: *const StoreGlobalParameters) -> *mut ostream {
    crate::src::objects::objects::op_shl(
        op_shl_char_traits_i8_i8_ptr(op_shl_LanguageMode(os, StoreGlobalParameters::language_mode(p)), c", ".as_ptr()),
        &Brief::new_1(NameRef::object(&raw const (*p).name_).op_deref().base.base),
    )
}

pub unsafe fn StoreGlobalParametersOf(op: *const Operator) -> *const StoreGlobalParameters {
    OpParameter_StoreGlobalParameters(op)
}

pub unsafe fn CreateArgumentsTypeOf(op: *const Operator) -> *const CreateArgumentsType {
    OpParameter_CreateArgumentsType(op)
}

pub unsafe fn op_eq_CreateArrayParameters_ref(
    lhs: *const CreateArrayParameters,
    rhs: *const CreateArrayParameters,
) -> bool {
    CreateArrayParameters::arity(lhs) == CreateArrayParameters::arity(rhs)
        && AddressOrNull_AllocationSiteRef((*lhs).site_) == AddressOrNull_AllocationSiteRef((*rhs).site_)
        && crate::src::compiler::feedback_source::op_eq(
            *CreateArrayParameters::call_feedback(lhs),
            *CreateArrayParameters::call_feedback(rhs),
        )
}

pub unsafe fn op_ne_CreateArrayParameters_ref(
    lhs: *const CreateArrayParameters,
    rhs: *const CreateArrayParameters,
) -> bool {
    !op_eq_CreateArrayParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CreateArrayParameters_ref(p: *const CreateArrayParameters) -> usize {
    hash_combine_usize_usize_usize(
        CreateArrayParameters::arity(p),
        &AddressOrNull_AllocationSiteRef((*p).site_),
        &rt::zeroed!(FeedbackSource_Hash).call(&raw const (*p).feedback_),
    )
}

pub unsafe fn op_shl_CreateArrayParameters_ref(os: *mut ostream, p: *const CreateArrayParameters) -> *mut ostream {
    ostream::op_shl_usize(os, CreateArrayParameters::arity(p));
    if (*p).site_.has_value() {
        crate::src::objects::objects::op_shl(
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
            &Brief::new_1(
                AllocationSiteRef::object(OptionalAllocationSiteRef_ArrowOperatorHelper::op_arrow(
                    &mut (*p).site_.op_arrow(),
                ))
                .op_deref()
                .base
                .base,
            ),
        );
    }
    crate::src::compiler::feedback_source::op_shl(
        op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
        CreateArrayParameters::call_feedback(p),
    );
    os
}

pub unsafe fn CreateArrayParametersOf(op: *const Operator) -> *const CreateArrayParameters {
    OpParameter_CreateArrayParameters(op)
}

pub unsafe fn op_eq_CreateArrayIteratorParameters_ref(
    lhs: *const CreateArrayIteratorParameters,
    rhs: *const CreateArrayIteratorParameters,
) -> bool {
    (*lhs).kind() == (*rhs).kind()
}

pub unsafe fn op_ne_CreateArrayIteratorParameters_ref(
    lhs: *const CreateArrayIteratorParameters,
    rhs: *const CreateArrayIteratorParameters,
) -> bool {
    !op_eq_CreateArrayIteratorParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CreateArrayIteratorParameters_ref(p: *const CreateArrayIteratorParameters) -> usize {
    (*p).kind() as usize
}

pub unsafe fn op_shl_CreateArrayIteratorParameters_ref(
    os: *mut ostream,
    p: *const CreateArrayIteratorParameters,
) -> *mut ostream {
    op_shl_IterationKind(os, (*p).kind())
}

pub unsafe fn CreateArrayIteratorParametersOf(op: *const Operator) -> *const CreateArrayIteratorParameters {
    OpParameter_CreateArrayIteratorParameters(op)
}

pub unsafe fn op_eq_CreateCollectionIteratorParameters_ref(
    lhs: *const CreateCollectionIteratorParameters,
    rhs: *const CreateCollectionIteratorParameters,
) -> bool {
    (*lhs).collection_kind() == (*rhs).collection_kind() && (*lhs).iteration_kind() == (*rhs).iteration_kind()
}

pub unsafe fn op_ne_CreateCollectionIteratorParameters_ref(
    lhs: *const CreateCollectionIteratorParameters,
    rhs: *const CreateCollectionIteratorParameters,
) -> bool {
    !op_eq_CreateCollectionIteratorParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CreateCollectionIteratorParameters_ref(p: *const CreateCollectionIteratorParameters) -> usize {
    hash_combine((*p).collection_kind() as usize, (*p).iteration_kind() as usize)
}

pub unsafe fn op_shl_CreateCollectionIteratorParameters_ref(
    os: *mut ostream,
    p: *const CreateCollectionIteratorParameters,
) -> *mut ostream {
    op_shl_IterationKind(
        op_shl_char_traits_i8_i8_ptr(op_shl_CollectionKind(os, (*p).collection_kind()), c", ".as_ptr()),
        (*p).iteration_kind(),
    )
}

pub unsafe fn CreateCollectionIteratorParametersOf(op: *const Operator) -> *const CreateCollectionIteratorParameters {
    OpParameter_ce44(op)
}

pub unsafe fn op_eq_CreateBoundFunctionParameters_ref(
    lhs: *const CreateBoundFunctionParameters,
    rhs: *const CreateBoundFunctionParameters,
) -> bool {
    (*lhs).arity() == (*rhs).arity()
        && MapRef::object(&raw const (*lhs).map_).base.location()
            == MapRef::object(&raw const (*rhs).map_).base.location()
}

pub unsafe fn op_ne_CreateBoundFunctionParameters_ref(
    lhs: *const CreateBoundFunctionParameters,
    rhs: *const CreateBoundFunctionParameters,
) -> bool {
    !op_eq_CreateBoundFunctionParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CreateBoundFunctionParameters_ref(p: *const CreateBoundFunctionParameters) -> usize {
    hash_combine_usize_usize_ptr((*p).arity(), &MapRef::object(&raw const (*p).map_).base.location())
}

pub unsafe fn op_shl_CreateBoundFunctionParameters_ref(
    os: *mut ostream,
    p: *const CreateBoundFunctionParameters,
) -> *mut ostream {
    ostream::op_shl_usize(os, (*p).arity());
    if !MapRef::object(&raw const (*p).map_).base.is_null() {
        crate::src::objects::objects::op_shl(
            op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()),
            &Brief::new_1(MapRef::object(&raw const (*p).map_).op_deref().base.base),
        );
    }
    os
}

pub unsafe fn CreateBoundFunctionParametersOf(op: *const Operator) -> *const CreateBoundFunctionParameters {
    OpParameter_CreateBoundFunctionParameters(op)
}

pub unsafe fn op_eq_GetTemplateObjectParameters_ref(
    lhs: *const GetTemplateObjectParameters,
    rhs: *const GetTemplateObjectParameters,
) -> bool {
    TemplateObjectDescriptionRef::object(&raw const (*lhs).description_).base.location()
        == TemplateObjectDescriptionRef::object(&raw const (*rhs).description_).base.location()
        && SharedFunctionInfoRef::object(&raw const (*lhs).shared_).base.location()
            == SharedFunctionInfoRef::object(&raw const (*rhs).shared_).base.location()
        && crate::src::compiler::feedback_source::op_eq(
            *GetTemplateObjectParameters::feedback(lhs),
            *GetTemplateObjectParameters::feedback(rhs),
        )
}

pub unsafe fn op_ne_GetTemplateObjectParameters_ref(
    lhs: *const GetTemplateObjectParameters,
    rhs: *const GetTemplateObjectParameters,
) -> bool {
    !op_eq_GetTemplateObjectParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_GetTemplateObjectParameters_ref(p: *const GetTemplateObjectParameters) -> usize {
    hash_combine_usize_ptr_usize_ptr_usize(
        TemplateObjectDescriptionRef::object(&raw const (*p).description_).base.location(),
        &SharedFunctionInfoRef::object(&raw const (*p).shared_).base.location(),
        &rt::zeroed!(FeedbackSource_Hash).call(GetTemplateObjectParameters::feedback(p)),
    )
}

pub unsafe fn op_shl_GetTemplateObjectParameters_ref(
    os: *mut ostream,
    p: *const GetTemplateObjectParameters,
) -> *mut ostream {
    crate::src::objects::objects::op_shl(
        op_shl_char_traits_i8_i8_ptr(
            crate::src::objects::objects::op_shl(
                os,
                &Brief::new_1(TemplateObjectDescriptionRef::object(&raw const (*p).description_).op_deref().base.base),
            ),
            c", ".as_ptr(),
        ),
        &Brief::new_1(SharedFunctionInfoRef::object(&raw const (*p).shared_).op_deref().base.base),
    )
}

pub unsafe fn GetTemplateObjectParametersOf(op: *const Operator) -> *const GetTemplateObjectParameters {
    OpParameter_GetTemplateObjectParameters(op)
}

pub unsafe fn op_eq_CreateLiteralParameters_ref(
    lhs: *const CreateLiteralParameters,
    rhs: *const CreateLiteralParameters,
) -> bool {
    HeapObjectRef::object(&raw const (*lhs).constant_).base.location()
        == HeapObjectRef::object(&raw const (*rhs).constant_).base.location()
        && crate::src::compiler::feedback_source::op_eq(
            *CreateLiteralParameters::feedback(lhs),
            *CreateLiteralParameters::feedback(rhs),
        )
        && CreateLiteralParameters::length(lhs) == CreateLiteralParameters::length(rhs)
        && CreateLiteralParameters::flags(lhs) == CreateLiteralParameters::flags(rhs)
}

pub unsafe fn op_ne_CreateLiteralParameters_ref(
    lhs: *const CreateLiteralParameters,
    rhs: *const CreateLiteralParameters,
) -> bool {
    !op_eq_CreateLiteralParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CreateLiteralParameters_ref(p: *const CreateLiteralParameters) -> usize {
    hash_combine_usize_ptr_usize_i32_i32(
        HeapObjectRef::object(&raw const (*p).constant_).base.location(),
        &rt::zeroed!(FeedbackSource_Hash).call(CreateLiteralParameters::feedback(p)),
        &CreateLiteralParameters::length(p),
        &CreateLiteralParameters::flags(p),
    )
}

pub unsafe fn op_shl_CreateLiteralParameters_ref(os: *mut ostream, p: *const CreateLiteralParameters) -> *mut ostream {
    ostream::op_shl_i32(
        op_shl_char_traits_i8_i8_ptr(
            ostream::op_shl_i32(
                op_shl_char_traits_i8_i8_ptr(
                    crate::src::objects::objects::op_shl(
                        os,
                        &Brief::new_1(HeapObjectRef::object(&raw const (*p).constant_).op_deref().base),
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

pub unsafe fn op_eq_SetPrototypePropertiesParameters_ref(
    lhs: *const SetPrototypePropertiesParameters,
    rhs: *const SetPrototypePropertiesParameters,
) -> bool {
    ObjectBoilerplateDescriptionRef::object(&raw const (*lhs).constant).base.location()
        == ObjectBoilerplateDescriptionRef::object(&raw const (*rhs).constant).base.location()
        && crate::src::compiler::feedback_source::op_eq((*lhs).source, (*rhs).source)
}

pub unsafe fn op_ne_SetPrototypePropertiesParameters_ref(
    lhs: *const SetPrototypePropertiesParameters,
    rhs: *const SetPrototypePropertiesParameters,
) -> bool {
    !op_eq_SetPrototypePropertiesParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_SetPrototypePropertiesParameters_ref(p: *const SetPrototypePropertiesParameters) -> usize {
    hash_combine_usize_ptr_FeedbackSource(
        ObjectBoilerplateDescriptionRef::object(&raw const (*p).constant).base.location(),
        &raw const (*p).source,
    )
}

pub unsafe fn op_shl_SetPrototypePropertiesParameters_ref(
    os: *mut ostream,
    p: *const SetPrototypePropertiesParameters,
) -> *mut ostream {
    crate::src::compiler::feedback_source::op_shl(
        op_shl_char_traits_i8_i8_ptr(
            crate::src::objects::objects::op_shl(
                os,
                &Brief::new_1(ObjectBoilerplateDescriptionRef::object(&raw const (*p).constant).op_deref().base.base),
            ),
            c"\nslot: ".as_ptr(),
        ),
        &raw const (*p).source,
    )
}

pub unsafe fn SetPrototypePropertiesParametersOf(op: *const Operator) -> SetPrototypePropertiesParameters {
    *OpParameter_SetPrototypePropertiesParameters(op)
}

pub unsafe fn CreateLiteralParametersOf(op: *const Operator) -> *const CreateLiteralParameters {
    OpParameter_CreateLiteralParameters(op)
}

pub unsafe fn op_eq_CloneObjectParameters_ref(
    lhs: *const CloneObjectParameters,
    rhs: *const CloneObjectParameters,
) -> bool {
    crate::src::compiler::feedback_source::op_eq(
        *CloneObjectParameters::feedback(lhs),
        *CloneObjectParameters::feedback(rhs),
    ) && CloneObjectParameters::flags(lhs) == CloneObjectParameters::flags(rhs)
}

pub unsafe fn op_ne_CloneObjectParameters_ref(
    lhs: *const CloneObjectParameters,
    rhs: *const CloneObjectParameters,
) -> bool {
    !op_eq_CloneObjectParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_CloneObjectParameters_ref(p: *const CloneObjectParameters) -> usize {
    hash_combine_usize_i32(
        rt::zeroed!(FeedbackSource_Hash).call(CloneObjectParameters::feedback(p)),
        &CloneObjectParameters::flags(p),
    )
}

pub unsafe fn op_shl_CloneObjectParameters_ref(os: *mut ostream, p: *const CloneObjectParameters) -> *mut ostream {
    ostream::op_shl_i32(os, CloneObjectParameters::flags(p))
}

pub unsafe fn CloneObjectParametersOf(op: *const Operator) -> *const CloneObjectParameters {
    OpParameter_CloneObjectParameters(op)
}

pub unsafe fn op_shl_GetIteratorParameters_ref(os: *mut ostream, p: *const GetIteratorParameters) -> *mut ostream {
    crate::src::compiler::feedback_source::op_shl(
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::feedback_source::op_shl(os, GetIteratorParameters::loadFeedback(p)),
            c", ".as_ptr(),
        ),
        GetIteratorParameters::callFeedback(p),
    )
}

pub unsafe fn op_eq_GetIteratorParameters_ref(
    lhs: *const GetIteratorParameters,
    rhs: *const GetIteratorParameters,
) -> bool {
    crate::src::compiler::feedback_source::op_eq(
        *GetIteratorParameters::loadFeedback(lhs),
        *GetIteratorParameters::loadFeedback(rhs),
    ) && crate::src::compiler::feedback_source::op_eq(
        *GetIteratorParameters::callFeedback(lhs),
        *GetIteratorParameters::callFeedback(rhs),
    )
}

pub unsafe fn op_ne_GetIteratorParameters_ref(
    lhs: *const GetIteratorParameters,
    rhs: *const GetIteratorParameters,
) -> bool {
    !op_eq_GetIteratorParameters_ref(lhs, rhs)
}

pub unsafe fn GetIteratorParametersOf(op: *const Operator) -> *const GetIteratorParameters {
    OpParameter_GetIteratorParameters(op)
}

pub unsafe fn hash_value_GetIteratorParameters_ref(p: *const GetIteratorParameters) -> usize {
    hash_combine(
        rt::zeroed!(FeedbackSource_Hash).call(GetIteratorParameters::loadFeedback(p)),
        rt::zeroed!(FeedbackSource_Hash).call(GetIteratorParameters::callFeedback(p)),
    )
}

pub unsafe fn op_shl_ForOfNextParameters_ref(os: *mut ostream, p: *const ForOfNextParameters) -> *mut ostream {
    crate::src::compiler::feedback_source::op_shl(os, ForOfNextParameters::callFeedback(p))
}

pub unsafe fn op_eq_ForOfNextParameters_ref(lhs: *const ForOfNextParameters, rhs: *const ForOfNextParameters) -> bool {
    crate::src::compiler::feedback_source::op_eq(
        *ForOfNextParameters::callFeedback(lhs),
        *ForOfNextParameters::callFeedback(rhs),
    )
}

pub unsafe fn op_ne_ForOfNextParameters_ref(lhs: *const ForOfNextParameters, rhs: *const ForOfNextParameters) -> bool {
    !op_eq_ForOfNextParameters_ref(lhs, rhs)
}

pub unsafe fn ForOfNextParametersOf(op: *const Operator) -> *const ForOfNextParameters {
    OpParameter_ForOfNextParameters(op)
}

pub unsafe fn hash_value_ForOfNextParameters_ref(p: *const ForOfNextParameters) -> usize {
    rt::zeroed!(FeedbackSource_Hash).call(ForOfNextParameters::callFeedback(p))
}

pub unsafe fn hash_value_ToObjectMode(mode: ToObjectMode) -> usize { mode as usize }

pub unsafe fn op_shl_ToObjectMode(os: *mut ostream, mode: ToObjectMode) -> *mut ostream {
    match mode {
        to_object_mode::kExplicit => return op_shl_char_traits_i8_i8_ptr(os, c"Explicit".as_ptr()),
        to_object_mode::kForInOrWith => return op_shl_char_traits_i8_i8_ptr(os, c"ForInOrWith".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn ToObjectModeOf(op: *const Operator) -> ToObjectMode { *OpParameter_ToObjectMode(op) }

pub unsafe fn hash_value_ForInMode_ref(mode: *const ForInMode) -> usize { *mode as usize }

pub unsafe fn op_shl_ForInMode_ref(os: *mut ostream, mode: *const ForInMode) -> *mut ostream {
    match *mode {
        for_in_mode::kUseEnumCacheKeysAndIndices => {
            return op_shl_char_traits_i8_i8_ptr(os, c"UseEnumCacheKeysAndIndices".as_ptr());
        }
        for_in_mode::kUseEnumCacheKeys => return op_shl_char_traits_i8_i8_ptr(os, c"UseEnumCacheKeys".as_ptr()),
        for_in_mode::kGeneric => return op_shl_char_traits_i8_i8_ptr(os, c"Generic".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn op_eq_ForInParameters_ref(lhs: *const ForInParameters, rhs: *const ForInParameters) -> bool {
    crate::src::compiler::feedback_source::op_eq(*ForInParameters::feedback(lhs), *ForInParameters::feedback(rhs))
        && ForInParameters::mode(lhs) == ForInParameters::mode(rhs)
}

pub unsafe fn op_ne_ForInParameters_ref(lhs: *const ForInParameters, rhs: *const ForInParameters) -> bool {
    !op_eq_ForInParameters_ref(lhs, rhs)
}

pub unsafe fn hash_value_ForInParameters_ref(p: *const ForInParameters) -> usize {
    hash_combine_usize_ForInMode(
        rt::zeroed!(FeedbackSource_Hash).call(ForInParameters::feedback(p)),
        &ForInParameters::mode(p),
    )
}

pub unsafe fn op_shl_ForInParameters_ref(os: *mut ostream, p: *const ForInParameters) -> *mut ostream {
    op_shl_ForInMode_ref(
        op_shl_char_traits_i8_i8_ptr(
            crate::src::compiler::feedback_source::op_shl(os, ForInParameters::feedback(p)),
            c", ".as_ptr(),
        ),
        &ForInParameters::mode(p),
    )
}

pub unsafe fn ForInParametersOf(op: *const Operator) -> *const ForInParameters { OpParameter_ForInParameters(op) }

impl JSWasmCallParameters {
    pub unsafe fn ctor(
        this: *mut Self,
        native_module: *mut NativeModule,
        function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: *const FeedbackSource,
        internal_function: Handle_WasmInternalFunction,
    ) {
        (*this).native_module_ = native_module;
        (*this).function_index_ = function_index;
        (*this).shared_fct_info_ = shared_fct_info;
        (*this).feedback_ = *feedback;
        (*this).internal_function_ = internal_function;
    }
}

pub unsafe fn JSWasmCallParametersOf(op: *const Operator) -> *const JSWasmCallParameters {
    OpParameter_JSWasmCallParameters(op)
}

pub unsafe fn op_shl_JSWasmCallParameters_ref(os: *mut ostream, p: *const JSWasmCallParameters) -> *mut ostream {
    crate::src::compiler::feedback_source::op_shl(
        op_shl_char_traits_i8_i8_ptr(
            crate::src::objects::objects::op_shl(
                op_shl_char_traits_i8_i8_ptr(
                    ostream::op_shl_i32(
                        op_shl_char_traits_i8_i8_ptr(
                            ostream::op_shl_void_ptr(os, JSWasmCallParameters::native_module(p) as *const rt::c_void),
                            c", ".as_ptr(),
                        ),
                        JSWasmCallParameters::function_index(p),
                    ),
                    c", ".as_ptr(),
                ),
                &Brief::new_1(
                    SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(p)).op_deref().base.base,
                ),
            ),
            c", ".as_ptr(),
        ),
        JSWasmCallParameters::feedback(p),
    )
}

pub unsafe fn hash_value_JSWasmCallParameters_ref(p: *const JSWasmCallParameters) -> usize {
    hash_combine_NativeModule_ptr_9720(
        JSWasmCallParameters::native_module(p),
        &JSWasmCallParameters::function_index(p),
        &SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(p)).base.location(),
        &rt::zeroed!(FeedbackSource_Hash).call(JSWasmCallParameters::feedback(p)),
        &JSWasmCallParameters::internal_function(p).base.location(),
    )
}

pub unsafe fn op_eq_JSWasmCallParameters_ref(
    lhs: *const JSWasmCallParameters,
    rhs: *const JSWasmCallParameters,
) -> bool {
    JSWasmCallParameters::native_module(lhs) == JSWasmCallParameters::native_module(rhs)
        && JSWasmCallParameters::function_index(lhs) == JSWasmCallParameters::function_index(rhs)
        && SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(lhs)).base.location()
            == SharedFunctionInfoRef::object(&JSWasmCallParameters::shared_fct_info(rhs)).base.location()
        && crate::src::compiler::feedback_source::op_eq(
            *JSWasmCallParameters::feedback(lhs),
            *JSWasmCallParameters::feedback(rhs),
        )
        && JSWasmCallParameters::internal_function(lhs).base.location()
            == JSWasmCallParameters::internal_function(rhs).base.location()
}

impl JSWasmCallParameters {
    pub unsafe fn arity_without_implicit_args(this: *const Self) -> i32 {
        let module = NativeModule::module((*this).native_module_);
        let sig =
            (*vector_WasmFunction::op_index_const(&raw const (*module).functions, (*this).function_index_ as usize))
                .sig;
        FunctionSig::parameter_count(sig) as i32
    }

    pub unsafe fn input_count(this: *const Self) -> i32 {
        Self::arity_without_implicit_args(this).wrapping_add(JSCallOrConstructNode::kExtraInputCount)
    }
}

impl JSWasmCallNode {
    // static
    pub unsafe fn TypeForWasmReturnKind(kind: ValueKind) -> Type {
        match kind {
            kI32 => Type::Signed32(),
            kI64 => Type::SignedBigInt64(),
            kF32 | kF64 => Type::Number(),
            kRef | kRefNull => Type::Any(),
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache {
    pub kToLengthOperator: JSOperatorGlobalCache_ToLengthOperator,
    pub kToNameOperator: JSOperatorGlobalCache_ToNameOperator,
    pub kToNumberOperator: JSOperatorGlobalCache_ToNumberOperator,
    pub kToNumberConvertBigIntOperator: JSOperatorGlobalCache_ToNumberConvertBigIntOperator,
    pub kToBigIntOperator: JSOperatorGlobalCache_ToBigIntOperator,
    pub kToBigIntConvertNumberOperator: JSOperatorGlobalCache_ToBigIntConvertNumberOperator,
    pub kToNumericOperator: JSOperatorGlobalCache_ToNumericOperator,
    pub kToStringOperator: JSOperatorGlobalCache_ToStringOperator,
    pub kCreateOperator: JSOperatorGlobalCache_CreateOperator,
    pub kCreateIterResultObjectOperator: JSOperatorGlobalCache_CreateIterResultObjectOperator,
    pub kCreateStringIteratorOperator: JSOperatorGlobalCache_CreateStringIteratorOperator,
    pub kCreateKeyValueArrayOperator: JSOperatorGlobalCache_CreateKeyValueArrayOperator,
    pub kCreatePromiseOperator: JSOperatorGlobalCache_CreatePromiseOperator,
    pub kCreateTypedArrayOperator: JSOperatorGlobalCache_CreateTypedArrayOperator,
    pub kCreateObjectOperator: JSOperatorGlobalCache_CreateObjectOperator,
    pub kCreateStringWrapperOperator: JSOperatorGlobalCache_CreateStringWrapperOperator,
    pub kObjectIsArrayOperator: JSOperatorGlobalCache_ObjectIsArrayOperator,
    pub kHasInPrototypeChainOperator: JSOperatorGlobalCache_HasInPrototypeChainOperator,
    pub kOrdinaryHasInstanceOperator: JSOperatorGlobalCache_OrdinaryHasInstanceOperator,
    pub kForInEnumerateOperator: JSOperatorGlobalCache_ForInEnumerateOperator,
    pub kAsyncFunctionAwaitOperator: JSOperatorGlobalCache_AsyncFunctionAwaitOperator,
    pub kAsyncFunctionEnterOperator: JSOperatorGlobalCache_AsyncFunctionEnterOperator,
    pub kAsyncFunctionRejectOperator: JSOperatorGlobalCache_AsyncFunctionRejectOperator,
    pub kAsyncFunctionResolveOperator: JSOperatorGlobalCache_AsyncFunctionResolveOperator,
    pub kLoadMessageOperator: JSOperatorGlobalCache_LoadMessageOperator,
    pub kStoreMessageOperator: JSOperatorGlobalCache_StoreMessageOperator,
    pub kGeneratorRestoreContinuationOperator: JSOperatorGlobalCache_GeneratorRestoreContinuationOperator,
    pub kGeneratorRestoreContextNoCellOperator: JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator,
    pub kGeneratorRestoreInputOrDebugPosOperator: JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator,
    pub kDebuggerOperator: JSOperatorGlobalCache_DebuggerOperator,
    pub kFulfillPromiseOperator: JSOperatorGlobalCache_FulfillPromiseOperator,
    pub kPerformPromiseThenOperator: JSOperatorGlobalCache_PerformPromiseThenOperator,
    pub kPromiseResolveOperator: JSOperatorGlobalCache_PromiseResolveOperator,
    pub kRejectPromiseOperator: JSOperatorGlobalCache_RejectPromiseOperator,
    pub kResolvePromiseOperator: JSOperatorGlobalCache_ResolvePromiseOperator,
    pub kGetSuperConstructorOperator: JSOperatorGlobalCache_GetSuperConstructorOperator,
    pub kFindNonDefaultConstructorOrConstructOperator:
        JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator,
    pub kParseIntOperator: JSOperatorGlobalCache_ParseIntOperator,
    pub kRegExpTestOperator: JSOperatorGlobalCache_RegExpTestOperator,
    pub kToObjectExplicitOperator: JSOperatorGlobalCache_ToObjectOperator,
    pub kToObjectForInOrWithOperator: JSOperatorGlobalCache_ToObjectOperator,
}

impl JSOperatorGlobalCache {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        JSOperatorGlobalCache_ToLengthOperator::ctor(&raw mut (*this).kToLengthOperator);
        JSOperatorGlobalCache_ToNameOperator::ctor(&raw mut (*this).kToNameOperator);
        JSOperatorGlobalCache_ToNumberOperator::ctor(&raw mut (*this).kToNumberOperator);
        JSOperatorGlobalCache_ToNumberConvertBigIntOperator::ctor(&raw mut (*this).kToNumberConvertBigIntOperator);
        JSOperatorGlobalCache_ToBigIntOperator::ctor(&raw mut (*this).kToBigIntOperator);
        JSOperatorGlobalCache_ToBigIntConvertNumberOperator::ctor(&raw mut (*this).kToBigIntConvertNumberOperator);
        JSOperatorGlobalCache_ToNumericOperator::ctor(&raw mut (*this).kToNumericOperator);
        JSOperatorGlobalCache_ToStringOperator::ctor(&raw mut (*this).kToStringOperator);
        JSOperatorGlobalCache_CreateOperator::ctor(&raw mut (*this).kCreateOperator);
        JSOperatorGlobalCache_CreateIterResultObjectOperator::ctor(&raw mut (*this).kCreateIterResultObjectOperator);
        JSOperatorGlobalCache_CreateStringIteratorOperator::ctor(&raw mut (*this).kCreateStringIteratorOperator);
        JSOperatorGlobalCache_CreateKeyValueArrayOperator::ctor(&raw mut (*this).kCreateKeyValueArrayOperator);
        JSOperatorGlobalCache_CreatePromiseOperator::ctor(&raw mut (*this).kCreatePromiseOperator);
        JSOperatorGlobalCache_CreateTypedArrayOperator::ctor(&raw mut (*this).kCreateTypedArrayOperator);
        JSOperatorGlobalCache_CreateObjectOperator::ctor(&raw mut (*this).kCreateObjectOperator);
        JSOperatorGlobalCache_CreateStringWrapperOperator::ctor(&raw mut (*this).kCreateStringWrapperOperator);
        JSOperatorGlobalCache_ObjectIsArrayOperator::ctor(&raw mut (*this).kObjectIsArrayOperator);
        JSOperatorGlobalCache_HasInPrototypeChainOperator::ctor(&raw mut (*this).kHasInPrototypeChainOperator);
        JSOperatorGlobalCache_OrdinaryHasInstanceOperator::ctor(&raw mut (*this).kOrdinaryHasInstanceOperator);
        JSOperatorGlobalCache_ForInEnumerateOperator::ctor(&raw mut (*this).kForInEnumerateOperator);
        JSOperatorGlobalCache_AsyncFunctionAwaitOperator::ctor(&raw mut (*this).kAsyncFunctionAwaitOperator);
        JSOperatorGlobalCache_AsyncFunctionEnterOperator::ctor(&raw mut (*this).kAsyncFunctionEnterOperator);
        JSOperatorGlobalCache_AsyncFunctionRejectOperator::ctor(&raw mut (*this).kAsyncFunctionRejectOperator);
        JSOperatorGlobalCache_AsyncFunctionResolveOperator::ctor(&raw mut (*this).kAsyncFunctionResolveOperator);
        JSOperatorGlobalCache_LoadMessageOperator::ctor(&raw mut (*this).kLoadMessageOperator);
        JSOperatorGlobalCache_StoreMessageOperator::ctor(&raw mut (*this).kStoreMessageOperator);
        JSOperatorGlobalCache_GeneratorRestoreContinuationOperator::ctor(
            &raw mut (*this).kGeneratorRestoreContinuationOperator,
        );
        JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator::ctor(
            &raw mut (*this).kGeneratorRestoreContextNoCellOperator,
        );
        JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator::ctor(
            &raw mut (*this).kGeneratorRestoreInputOrDebugPosOperator,
        );
        JSOperatorGlobalCache_DebuggerOperator::ctor(&raw mut (*this).kDebuggerOperator);
        JSOperatorGlobalCache_FulfillPromiseOperator::ctor(&raw mut (*this).kFulfillPromiseOperator);
        JSOperatorGlobalCache_PerformPromiseThenOperator::ctor(&raw mut (*this).kPerformPromiseThenOperator);
        JSOperatorGlobalCache_PromiseResolveOperator::ctor(&raw mut (*this).kPromiseResolveOperator);
        JSOperatorGlobalCache_RejectPromiseOperator::ctor(&raw mut (*this).kRejectPromiseOperator);
        JSOperatorGlobalCache_ResolvePromiseOperator::ctor(&raw mut (*this).kResolvePromiseOperator);
        JSOperatorGlobalCache_GetSuperConstructorOperator::ctor(&raw mut (*this).kGetSuperConstructorOperator);
        JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator::ctor(
            &raw mut (*this).kFindNonDefaultConstructorOrConstructOperator,
        );
        JSOperatorGlobalCache_ParseIntOperator::ctor(&raw mut (*this).kParseIntOperator);
        JSOperatorGlobalCache_RegExpTestOperator::ctor(&raw mut (*this).kRegExpTestOperator);
        JSOperatorGlobalCache_ToObjectOperator::ctor(
            &raw mut (*this).kToObjectExplicitOperator,
            to_object_mode::kExplicit,
        );
        JSOperatorGlobalCache_ToObjectOperator::ctor(
            &raw mut (*this).kToObjectForInOrWithOperator,
            to_object_mode::kForInOrWith,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_AsyncFunctionAwaitOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_AsyncFunctionAwaitOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_AsyncFunctionAwaitOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_AsyncFunctionAwaitOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionAwaitOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionAwaitOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionAwaitOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_AsyncFunctionAwaitOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_AsyncFunctionAwaitOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_AsyncFunctionAwaitOperator_vtable {
        destroy: JSOperatorGlobalCache_AsyncFunctionAwaitOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_AsyncFunctionAwaitOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_AsyncFunctionAwaitOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_AsyncFunctionAwaitOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSAsyncFunctionAwait as u16,
            Flags_Property_u8::new_Property(Operator::kNoDeopt),
            c"JSAsyncFunctionAwait".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoDeopt)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoDeopt)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoDeopt)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoDeopt)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_AsyncFunctionAwaitOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_AsyncFunctionEnterOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_AsyncFunctionEnterOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_AsyncFunctionEnterOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_AsyncFunctionEnterOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionEnterOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionEnterOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionEnterOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_AsyncFunctionEnterOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_AsyncFunctionEnterOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_AsyncFunctionEnterOperator_vtable {
        destroy: JSOperatorGlobalCache_AsyncFunctionEnterOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_AsyncFunctionEnterOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_AsyncFunctionEnterOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_AsyncFunctionEnterOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSAsyncFunctionEnter as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSAsyncFunctionEnter".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_AsyncFunctionEnterOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_AsyncFunctionRejectOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_AsyncFunctionRejectOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_AsyncFunctionRejectOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_AsyncFunctionRejectOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionRejectOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionRejectOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionRejectOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_AsyncFunctionRejectOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_AsyncFunctionRejectOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_AsyncFunctionRejectOperator_vtable {
        destroy: JSOperatorGlobalCache_AsyncFunctionRejectOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_AsyncFunctionRejectOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_AsyncFunctionRejectOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_AsyncFunctionRejectOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSAsyncFunctionReject as u16,
            op_or(Operator::kNoDeopt, Operator::kNoThrow),
            c"JSAsyncFunctionReject".as_ptr(),
            2,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_AsyncFunctionRejectOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_AsyncFunctionResolveOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_AsyncFunctionResolveOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_AsyncFunctionResolveOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_AsyncFunctionResolveOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionResolveOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionResolveOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_AsyncFunctionResolveOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_AsyncFunctionResolveOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_AsyncFunctionResolveOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_AsyncFunctionResolveOperator_vtable {
        destroy: JSOperatorGlobalCache_AsyncFunctionResolveOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_AsyncFunctionResolveOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_AsyncFunctionResolveOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_AsyncFunctionResolveOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSAsyncFunctionResolve as u16,
            op_or(Operator::kNoDeopt, Operator::kNoThrow),
            c"JSAsyncFunctionResolve".as_ptr(),
            2,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_AsyncFunctionResolveOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateIterResultObjectOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateIterResultObjectOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_CreateIterResultObjectOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_CreateIterResultObjectOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_CreateIterResultObjectOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_CreateIterResultObjectOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_CreateIterResultObjectOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_CreateIterResultObjectOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_CreateIterResultObjectOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_CreateIterResultObjectOperator_vtable {
        destroy: JSOperatorGlobalCache_CreateIterResultObjectOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_CreateIterResultObjectOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_CreateIterResultObjectOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_CreateIterResultObjectOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSCreateIterResultObject as u16,
            Flags_Property_u8::new_Property(Operator::kEliminatable),
            c"JSCreateIterResultObject".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kEliminatable)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_CreateIterResultObjectOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateKeyValueArrayOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateKeyValueArrayOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_CreateKeyValueArrayOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_CreateKeyValueArrayOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_CreateKeyValueArrayOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_CreateKeyValueArrayOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_CreateKeyValueArrayOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_CreateKeyValueArrayOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_CreateKeyValueArrayOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_CreateKeyValueArrayOperator_vtable {
        destroy: JSOperatorGlobalCache_CreateKeyValueArrayOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_CreateKeyValueArrayOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_CreateKeyValueArrayOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_CreateKeyValueArrayOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSCreateKeyValueArray as u16,
            Flags_Property_u8::new_Property(Operator::kEliminatable),
            c"JSCreateKeyValueArray".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kEliminatable)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_CreateKeyValueArrayOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateObjectOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateObjectOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_CreateObjectOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_CreateObjectOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_CreateObjectOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_CreateObjectOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_CreateObjectOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_CreateObjectOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_CreateObjectOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_CreateObjectOperator_vtable {
        destroy: JSOperatorGlobalCache_CreateObjectOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_CreateObjectOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_CreateObjectOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_CreateObjectOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSCreateObject as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSCreateObject".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_CreateObjectOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_CreateOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_CreateOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_CreateOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_CreateOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_CreateOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_CreateOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_CreateOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_CreateOperator_vtable {
        destroy: JSOperatorGlobalCache_CreateOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_CreateOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_CreateOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_CreateOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSCreate as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSCreate".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_CreateOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreatePromiseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreatePromiseOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_CreatePromiseOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_CreatePromiseOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_CreatePromiseOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_CreatePromiseOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_CreatePromiseOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_CreatePromiseOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_CreatePromiseOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_CreatePromiseOperator_vtable {
        destroy: JSOperatorGlobalCache_CreatePromiseOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_CreatePromiseOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_CreatePromiseOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_CreatePromiseOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSCreatePromise as u16,
            Flags_Property_u8::new_Property(Operator::kEliminatable),
            c"JSCreatePromise".as_ptr(),
            0,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kEliminatable)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_CreatePromiseOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateStringIteratorOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateStringIteratorOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_CreateStringIteratorOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_CreateStringIteratorOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_CreateStringIteratorOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_CreateStringIteratorOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_CreateStringIteratorOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_CreateStringIteratorOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_CreateStringIteratorOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_CreateStringIteratorOperator_vtable {
        destroy: JSOperatorGlobalCache_CreateStringIteratorOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_CreateStringIteratorOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_CreateStringIteratorOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_CreateStringIteratorOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSCreateStringIterator as u16,
            Flags_Property_u8::new_Property(Operator::kEliminatable),
            c"JSCreateStringIterator".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kEliminatable)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_CreateStringIteratorOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateStringWrapperOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateStringWrapperOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_CreateStringWrapperOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_CreateStringWrapperOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_CreateStringWrapperOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_CreateStringWrapperOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_CreateStringWrapperOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_CreateStringWrapperOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_CreateStringWrapperOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_CreateStringWrapperOperator_vtable {
        destroy: JSOperatorGlobalCache_CreateStringWrapperOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_CreateStringWrapperOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_CreateStringWrapperOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_CreateStringWrapperOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSCreateStringWrapper as u16,
            Flags_Property_u8::new_Property(Operator::kEliminatable),
            c"JSCreateStringWrapper".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kEliminatable)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kEliminatable)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_CreateStringWrapperOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateTypedArrayOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_CreateTypedArrayOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_CreateTypedArrayOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_CreateTypedArrayOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_CreateTypedArrayOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_CreateTypedArrayOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_CreateTypedArrayOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_CreateTypedArrayOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_CreateTypedArrayOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_CreateTypedArrayOperator_vtable {
        destroy: JSOperatorGlobalCache_CreateTypedArrayOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_CreateTypedArrayOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_CreateTypedArrayOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_CreateTypedArrayOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSCreateTypedArray as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSCreateTypedArray".as_ptr(),
            5,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_CreateTypedArrayOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_DebuggerOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_DebuggerOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_DebuggerOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_DebuggerOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_DebuggerOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_DebuggerOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_DebuggerOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_DebuggerOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_DebuggerOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_DebuggerOperator_vtable {
        destroy: JSOperatorGlobalCache_DebuggerOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_DebuggerOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_DebuggerOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_DebuggerOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSDebugger as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSDebugger".as_ptr(),
            0,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            0,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_DebuggerOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator),
    pub Equals:
        unsafe fn(*const JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator) -> usize,
    pub PrintToImpl: unsafe fn(
        *const JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator_vtable {
        destroy: JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSFindNonDefaultConstructorOrConstruct as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSFindNonDefaultConstructorOrConstruct".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_FindNonDefaultConstructorOrConstructOperator_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ForInEnumerateOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ForInEnumerateOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ForInEnumerateOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ForInEnumerateOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ForInEnumerateOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ForInEnumerateOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_ForInEnumerateOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ForInEnumerateOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ForInEnumerateOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ForInEnumerateOperator_vtable {
        destroy: JSOperatorGlobalCache_ForInEnumerateOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ForInEnumerateOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ForInEnumerateOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ForInEnumerateOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSForInEnumerate as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSForInEnumerate".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_ForInEnumerateOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_FulfillPromiseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_FulfillPromiseOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_FulfillPromiseOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_FulfillPromiseOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_FulfillPromiseOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_FulfillPromiseOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_FulfillPromiseOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_FulfillPromiseOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_FulfillPromiseOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_FulfillPromiseOperator_vtable {
        destroy: JSOperatorGlobalCache_FulfillPromiseOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_FulfillPromiseOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_FulfillPromiseOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_FulfillPromiseOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSFulfillPromise as u16,
            op_or(Operator::kNoDeopt, Operator::kNoThrow),
            c"JSFulfillPromise".as_ptr(),
            2,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_FulfillPromiseOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator) -> usize,
    pub PrintToImpl: unsafe fn(
        *const JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator_vtable {
        destroy: JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSGeneratorRestoreContextNoCell as u16,
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            c"JSGeneratorRestoreContextNoCell".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoThrow)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_GeneratorRestoreContextNoCellOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_GeneratorRestoreContinuationOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_GeneratorRestoreContinuationOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_GeneratorRestoreContinuationOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_GeneratorRestoreContinuationOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_GeneratorRestoreContinuationOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_GeneratorRestoreContinuationOperator) -> usize,
    pub PrintToImpl: unsafe fn(
        *const JSOperatorGlobalCache_GeneratorRestoreContinuationOperator,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static JSOperatorGlobalCache_GeneratorRestoreContinuationOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_GeneratorRestoreContinuationOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_GeneratorRestoreContinuationOperator_vtable {
        destroy: JSOperatorGlobalCache_GeneratorRestoreContinuationOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_GeneratorRestoreContinuationOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_GeneratorRestoreContinuationOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_GeneratorRestoreContinuationOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSGeneratorRestoreContinuation as u16,
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            c"JSGeneratorRestoreContinuation".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoThrow)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_GeneratorRestoreContinuationOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator),
    pub Equals:
        unsafe fn(*const JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator) -> usize,
    pub PrintToImpl: unsafe fn(
        *const JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator,
        *mut ostream,
        Operator_PrintVerbosity,
    ),
}

pub static JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator_vtable {
        destroy: JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSGeneratorRestoreInputOrDebugPos as u16,
            Flags_Property_u8::new_Property(Operator::kNoThrow),
            c"JSGeneratorRestoreInputOrDebugPos".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoThrow)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_GeneratorRestoreInputOrDebugPosOperator_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_GetSuperConstructorOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_GetSuperConstructorOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_GetSuperConstructorOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_GetSuperConstructorOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_GetSuperConstructorOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_GetSuperConstructorOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_GetSuperConstructorOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_GetSuperConstructorOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_GetSuperConstructorOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_GetSuperConstructorOperator_vtable {
        destroy: JSOperatorGlobalCache_GetSuperConstructorOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_GetSuperConstructorOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_GetSuperConstructorOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_GetSuperConstructorOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSGetSuperConstructor as u16,
            op_or(Operator::kNoWrite, Operator::kNoThrow),
            c"JSGetSuperConstructor".as_ptr(),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoWrite, Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoWrite, Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoWrite, Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoWrite, Operator::kNoThrow)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_GetSuperConstructorOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_HasInPrototypeChainOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_HasInPrototypeChainOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_HasInPrototypeChainOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_HasInPrototypeChainOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_HasInPrototypeChainOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_HasInPrototypeChainOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_HasInPrototypeChainOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_HasInPrototypeChainOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_HasInPrototypeChainOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_HasInPrototypeChainOperator_vtable {
        destroy: JSOperatorGlobalCache_HasInPrototypeChainOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_HasInPrototypeChainOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_HasInPrototypeChainOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_HasInPrototypeChainOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSHasInPrototypeChain as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSHasInPrototypeChain".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_HasInPrototypeChainOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_LoadMessageOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_LoadMessageOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_LoadMessageOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_LoadMessageOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_LoadMessageOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_LoadMessageOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_LoadMessageOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_LoadMessageOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_LoadMessageOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_LoadMessageOperator_vtable {
        destroy: JSOperatorGlobalCache_LoadMessageOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_LoadMessageOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_LoadMessageOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_LoadMessageOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSLoadMessage as u16,
            op_or(Operator::kNoThrow, Operator::kNoWrite),
            c"JSLoadMessage".as_ptr(),
            0,
            Operator::ZeroIfPure(op_or(Operator::kNoThrow, Operator::kNoWrite)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoThrow, Operator::kNoWrite)),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoThrow, Operator::kNoWrite)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoThrow, Operator::kNoWrite)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_LoadMessageOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ObjectIsArrayOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ObjectIsArrayOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ObjectIsArrayOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ObjectIsArrayOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ObjectIsArrayOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ObjectIsArrayOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_ObjectIsArrayOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ObjectIsArrayOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ObjectIsArrayOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ObjectIsArrayOperator_vtable {
        destroy: JSOperatorGlobalCache_ObjectIsArrayOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ObjectIsArrayOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ObjectIsArrayOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ObjectIsArrayOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSObjectIsArray as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSObjectIsArray".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_ObjectIsArrayOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_OrdinaryHasInstanceOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_OrdinaryHasInstanceOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_OrdinaryHasInstanceOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_OrdinaryHasInstanceOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_OrdinaryHasInstanceOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_OrdinaryHasInstanceOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_OrdinaryHasInstanceOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_OrdinaryHasInstanceOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_OrdinaryHasInstanceOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_OrdinaryHasInstanceOperator_vtable {
        destroy: JSOperatorGlobalCache_OrdinaryHasInstanceOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_OrdinaryHasInstanceOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_OrdinaryHasInstanceOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_OrdinaryHasInstanceOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSOrdinaryHasInstance as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSOrdinaryHasInstance".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_OrdinaryHasInstanceOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ParseIntOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ParseIntOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ParseIntOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ParseIntOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ParseIntOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ParseIntOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_ParseIntOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ParseIntOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ParseIntOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ParseIntOperator_vtable {
        destroy: JSOperatorGlobalCache_ParseIntOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ParseIntOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ParseIntOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ParseIntOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSParseInt as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSParseInt".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_ParseIntOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_PerformPromiseThenOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_PerformPromiseThenOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_PerformPromiseThenOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_PerformPromiseThenOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_PerformPromiseThenOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_PerformPromiseThenOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_PerformPromiseThenOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_PerformPromiseThenOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_PerformPromiseThenOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_PerformPromiseThenOperator_vtable {
        destroy: JSOperatorGlobalCache_PerformPromiseThenOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_PerformPromiseThenOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_PerformPromiseThenOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_PerformPromiseThenOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSPerformPromiseThen as u16,
            op_or(Operator::kNoDeopt, Operator::kNoThrow),
            c"JSPerformPromiseThen".as_ptr(),
            4,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_PerformPromiseThenOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_PromiseResolveOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_PromiseResolveOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_PromiseResolveOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_PromiseResolveOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_PromiseResolveOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_PromiseResolveOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_PromiseResolveOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_PromiseResolveOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_PromiseResolveOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_PromiseResolveOperator_vtable {
        destroy: JSOperatorGlobalCache_PromiseResolveOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_PromiseResolveOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_PromiseResolveOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_PromiseResolveOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSPromiseResolve as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSPromiseResolve".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_PromiseResolveOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_RegExpTestOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_RegExpTestOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_RegExpTestOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_RegExpTestOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_RegExpTestOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_RegExpTestOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_RegExpTestOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_RegExpTestOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_RegExpTestOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_RegExpTestOperator_vtable {
        destroy: JSOperatorGlobalCache_RegExpTestOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_RegExpTestOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_RegExpTestOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_RegExpTestOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSRegExpTest as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSRegExpTest".as_ptr(),
            2,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_RegExpTestOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_RejectPromiseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_RejectPromiseOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_RejectPromiseOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_RejectPromiseOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_RejectPromiseOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_RejectPromiseOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_RejectPromiseOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_RejectPromiseOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_RejectPromiseOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_RejectPromiseOperator_vtable {
        destroy: JSOperatorGlobalCache_RejectPromiseOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_RejectPromiseOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_RejectPromiseOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_RejectPromiseOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSRejectPromise as u16,
            op_or(Operator::kNoDeopt, Operator::kNoThrow),
            c"JSRejectPromise".as_ptr(),
            3,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_RejectPromiseOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ResolvePromiseOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ResolvePromiseOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ResolvePromiseOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ResolvePromiseOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ResolvePromiseOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ResolvePromiseOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_ResolvePromiseOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ResolvePromiseOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ResolvePromiseOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ResolvePromiseOperator_vtable {
        destroy: JSOperatorGlobalCache_ResolvePromiseOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ResolvePromiseOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ResolvePromiseOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ResolvePromiseOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSResolvePromise as u16,
            op_or(Operator::kNoDeopt, Operator::kNoThrow),
            c"JSResolvePromise".as_ptr(),
            2,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoDeopt, Operator::kNoThrow)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_ResolvePromiseOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_StoreMessageOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_StoreMessageOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_StoreMessageOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_StoreMessageOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_StoreMessageOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_StoreMessageOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_StoreMessageOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_StoreMessageOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_StoreMessageOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_StoreMessageOperator_vtable {
        destroy: JSOperatorGlobalCache_StoreMessageOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_StoreMessageOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_StoreMessageOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_StoreMessageOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSStoreMessage as u16,
            op_or(Operator::kNoRead, Operator::kNoThrow),
            c"JSStoreMessage".as_ptr(),
            1,
            Operator::ZeroIfPure(op_or(Operator::kNoRead, Operator::kNoThrow)),
            Operator::ZeroIfEliminatable(op_or(Operator::kNoRead, Operator::kNoThrow)),
            0,
            Operator::ZeroIfPure(op_or(Operator::kNoRead, Operator::kNoThrow)),
            Operator::ZeroIfNoThrow(op_or(Operator::kNoRead, Operator::kNoThrow)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_StoreMessageOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToBigIntConvertNumberOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToBigIntConvertNumberOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToBigIntConvertNumberOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToBigIntConvertNumberOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToBigIntConvertNumberOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToBigIntConvertNumberOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_ToBigIntConvertNumberOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToBigIntConvertNumberOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToBigIntConvertNumberOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToBigIntConvertNumberOperator_vtable {
        destroy: JSOperatorGlobalCache_ToBigIntConvertNumberOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToBigIntConvertNumberOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_ToBigIntConvertNumberOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ToBigIntConvertNumberOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSToBigIntConvertNumber as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSToBigIntConvertNumber".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_ToBigIntConvertNumberOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToBigIntOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToBigIntOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToBigIntOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToBigIntOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToBigIntOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToBigIntOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_ToBigIntOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToBigIntOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToBigIntOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToBigIntOperator_vtable {
        destroy: JSOperatorGlobalCache_ToBigIntOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToBigIntOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ToBigIntOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ToBigIntOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSToBigInt as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSToBigInt".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_ToBigIntOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToLengthOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToLengthOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToLengthOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToLengthOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToLengthOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToLengthOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_ToLengthOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToLengthOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToLengthOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToLengthOperator_vtable {
        destroy: JSOperatorGlobalCache_ToLengthOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToLengthOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ToLengthOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ToLengthOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSToLength as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSToLength".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_ToLengthOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToNameOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToNameOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToNameOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToNameOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToNameOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToNameOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_ToNameOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToNameOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToNameOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToNameOperator_vtable {
        destroy: JSOperatorGlobalCache_ToNameOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToNameOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ToNameOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ToNameOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSToName as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSToName".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_ToNameOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToNumberConvertBigIntOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToNumberConvertBigIntOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToNumberConvertBigIntOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToNumberConvertBigIntOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToNumberConvertBigIntOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToNumberConvertBigIntOperator) -> usize,
    pub PrintToImpl:
        unsafe fn(*const JSOperatorGlobalCache_ToNumberConvertBigIntOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToNumberConvertBigIntOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToNumberConvertBigIntOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToNumberConvertBigIntOperator_vtable {
        destroy: JSOperatorGlobalCache_ToNumberConvertBigIntOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToNumberConvertBigIntOperator::dtor(p0);
            ZoneObject::op_delete(
                p0 as *mut rt::c_void,
                size_of::<JSOperatorGlobalCache_ToNumberConvertBigIntOperator>(),
            );
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ToNumberConvertBigIntOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSToNumberConvertBigInt as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSToNumberConvertBigInt".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr =
            &raw const JSOperatorGlobalCache_ToNumberConvertBigIntOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToNumberOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToNumberOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToNumberOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToNumberOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToNumberOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToNumberOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_ToNumberOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToNumberOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToNumberOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToNumberOperator_vtable {
        destroy: JSOperatorGlobalCache_ToNumberOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToNumberOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ToNumberOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ToNumberOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSToNumber as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSToNumber".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_ToNumberOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToNumericOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToNumericOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToNumericOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToNumericOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToNumericOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToNumericOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_ToNumericOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToNumericOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToNumericOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToNumericOperator_vtable {
        destroy: JSOperatorGlobalCache_ToNumericOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToNumericOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ToNumericOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ToNumericOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSToNumeric as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSToNumeric".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_ToNumericOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToStringOperator {
    pub base: Operator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToStringOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToStringOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToStringOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToStringOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToStringOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_ToStringOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToStringOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToStringOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToStringOperator_vtable {
        destroy: JSOperatorGlobalCache_ToStringOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToStringOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ToStringOperator>());
        },
        Equals: |p0, p1| unsafe { Operator::Equals(p0 as *const Operator, p1) },
        HashCode: |p0| unsafe { Operator::HashCode(p0 as *const Operator) },
        PrintToImpl: |p0, p1, p2| unsafe { Operator::PrintToImpl(p0 as *const Operator, p1, p2) },
    },
},));

impl JSOperatorGlobalCache_ToStringOperator {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Operator::ctor(
            this as *mut Operator,
            IrOpcode::kJSToString as u16,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
            c"JSToString".as_ptr(),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfEliminatable(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            1,
            Operator::ZeroIfPure(Flags_Property_u8::new_Property(Operator::kNoProperties)),
            Operator::ZeroIfNoThrow(Flags_Property_u8::new_Property(Operator::kNoProperties)),
        );
        (*this).base.vptr = &raw const JSOperatorGlobalCache_ToStringOperator_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator::dtor(this as *mut Operator); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToObjectOperator {
    pub base: Operator1_ToObjectMode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorGlobalCache_ToObjectOperator_vtable {
    pub destroy: unsafe fn(*mut JSOperatorGlobalCache_ToObjectOperator),
    pub delete: unsafe fn(*mut JSOperatorGlobalCache_ToObjectOperator),
    pub Equals: unsafe fn(*const JSOperatorGlobalCache_ToObjectOperator, *const Operator) -> bool,
    pub HashCode: unsafe fn(*const JSOperatorGlobalCache_ToObjectOperator) -> usize,
    pub PrintToImpl: unsafe fn(*const JSOperatorGlobalCache_ToObjectOperator, *mut ostream, Operator_PrintVerbosity),
    pub PrintParameter: unsafe fn(*const JSOperatorGlobalCache_ToObjectOperator, *mut ostream, Operator_PrintVerbosity),
}

pub static JSOperatorGlobalCache_ToObjectOperator_VTABLE: rt::Const<(
    rt::VTable<JSOperatorGlobalCache_ToObjectOperator_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSOperatorGlobalCache_ToObjectOperator_vtable {
        destroy: JSOperatorGlobalCache_ToObjectOperator::dtor,
        delete: |p0| unsafe {
            JSOperatorGlobalCache_ToObjectOperator::dtor(p0);
            ZoneObject::op_delete(p0 as *mut rt::c_void, size_of::<JSOperatorGlobalCache_ToObjectOperator>());
        },
        Equals: |p0, p1| unsafe { Operator1_ToObjectMode::Equals(p0 as *const Operator1_ToObjectMode, p1) },
        HashCode: |p0| unsafe { Operator1_ToObjectMode::HashCode(p0 as *const Operator1_ToObjectMode) },
        PrintToImpl: |p0, p1, p2| unsafe {
            Operator1_ToObjectMode::PrintToImpl(p0 as *const Operator1_ToObjectMode, p1, p2)
        },
        PrintParameter: |p0, p1, p2| unsafe {
            Operator1_ToObjectMode::PrintParameter(p0 as *const Operator1_ToObjectMode, p1, p2)
        },
    },
},));

impl JSOperatorGlobalCache_ToObjectOperator {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Operator1_ToObjectMode::dtor(this as *mut Operator1_ToObjectMode); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, mode: ToObjectMode) {
        Operator1_ToObjectMode::ctor(
            this as *mut Operator1_ToObjectMode,
            IrOpcode::kJSToObject as u16,
            Flags_Property_u8::new_Property(Operator::kFoldable),
            c"JSToObject".as_ptr(),
            1,
            1,
            1,
            1,
            1,
            2,
            mode,
        );
        (*this).base.base.vptr = &raw const JSOperatorGlobalCache_ToObjectOperator_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static GetJSOperatorGlobalCache_object: rt::Global<LeakyObject_JSOperatorGlobalCache> = rt::Global::zeroed();

pub static GetJSOperatorGlobalCache_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetJSOperatorGlobalCache() -> *mut JSOperatorGlobalCache {
    if GetJSOperatorGlobalCache_object_guard.begin() {
        LeakyObject_JSOperatorGlobalCache::ctor(GetJSOperatorGlobalCache_object.p());
        GetJSOperatorGlobalCache_object_guard.end();
    }
    LeakyObject_JSOperatorGlobalCache::get(GetJSOperatorGlobalCache_object.p())
}

impl JSOperatorBuilder {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).cache_ = GetJSOperatorGlobalCache();
        (*this).zone_ = zone;
    }

    pub unsafe fn AsyncFunctionAwait(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kAsyncFunctionAwaitOperator as *const Operator
    }

    pub unsafe fn AsyncFunctionEnter(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kAsyncFunctionEnterOperator as *const Operator
    }

    pub unsafe fn AsyncFunctionReject(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kAsyncFunctionRejectOperator as *const Operator
    }

    pub unsafe fn AsyncFunctionResolve(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kAsyncFunctionResolveOperator as *const Operator
    }

    pub unsafe fn Create(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCreateOperator as *const Operator
    }

    pub unsafe fn CreateIterResultObject(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCreateIterResultObjectOperator as *const Operator
    }

    pub unsafe fn CreateKeyValueArray(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCreateKeyValueArrayOperator as *const Operator
    }

    pub unsafe fn CreateObject(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCreateObjectOperator as *const Operator
    }

    pub unsafe fn CreatePromise(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCreatePromiseOperator as *const Operator
    }

    pub unsafe fn CreateStringIterator(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCreateStringIteratorOperator as *const Operator
    }

    pub unsafe fn CreateStringWrapper(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCreateStringWrapperOperator as *const Operator
    }

    pub unsafe fn CreateTypedArray(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kCreateTypedArrayOperator as *const Operator
    }

    pub unsafe fn Debugger(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kDebuggerOperator as *const Operator
    }

    pub unsafe fn FindNonDefaultConstructorOrConstruct(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kFindNonDefaultConstructorOrConstructOperator as *const Operator
    }

    pub unsafe fn ForInEnumerate(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kForInEnumerateOperator as *const Operator
    }

    pub unsafe fn FulfillPromise(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kFulfillPromiseOperator as *const Operator
    }

    pub unsafe fn GeneratorRestoreContextNoCell(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kGeneratorRestoreContextNoCellOperator as *const Operator
    }

    pub unsafe fn GeneratorRestoreContinuation(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kGeneratorRestoreContinuationOperator as *const Operator
    }

    pub unsafe fn GeneratorRestoreInputOrDebugPos(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kGeneratorRestoreInputOrDebugPosOperator as *const Operator
    }

    pub unsafe fn GetSuperConstructor(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kGetSuperConstructorOperator as *const Operator
    }

    pub unsafe fn HasInPrototypeChain(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kHasInPrototypeChainOperator as *const Operator
    }

    pub unsafe fn LoadMessage(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kLoadMessageOperator as *const Operator
    }

    pub unsafe fn ObjectIsArray(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kObjectIsArrayOperator as *const Operator
    }

    pub unsafe fn OrdinaryHasInstance(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kOrdinaryHasInstanceOperator as *const Operator
    }

    pub unsafe fn ParseInt(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kParseIntOperator as *const Operator
    }

    pub unsafe fn PerformPromiseThen(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kPerformPromiseThenOperator as *const Operator
    }

    pub unsafe fn PromiseResolve(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kPromiseResolveOperator as *const Operator
    }

    pub unsafe fn RegExpTest(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kRegExpTestOperator as *const Operator
    }

    pub unsafe fn RejectPromise(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kRejectPromiseOperator as *const Operator
    }

    pub unsafe fn ResolvePromise(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kResolvePromiseOperator as *const Operator
    }

    pub unsafe fn StoreMessage(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kStoreMessageOperator as *const Operator
    }

    pub unsafe fn ToBigInt(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kToBigIntOperator as *const Operator
    }

    pub unsafe fn ToBigIntConvertNumber(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kToBigIntConvertNumberOperator as *const Operator
    }

    pub unsafe fn ToLength(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kToLengthOperator as *const Operator
    }

    pub unsafe fn ToName(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kToNameOperator as *const Operator
    }

    pub unsafe fn ToNumber(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kToNumberOperator as *const Operator
    }

    pub unsafe fn ToNumberConvertBigInt(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kToNumberConvertBigIntOperator as *const Operator
    }

    pub unsafe fn ToNumeric(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kToNumericOperator as *const Operator
    }

    pub unsafe fn ToString(this: *mut Self) -> *const Operator {
        &raw const (*(*this).cache_).kToStringOperator as *const Operator
    }

    pub unsafe fn ToObject_ToObjectMode(this: *mut Self, mode: ToObjectMode) -> *const Operator {
        match mode {
            to_object_mode::kExplicit => return &raw const (*(*this).cache_).kToObjectExplicitOperator.base.base,
            to_object_mode::kForInOrWith => return &raw const (*(*this).cache_).kToObjectForInOrWithOperator.base.base,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn BitwiseNot(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_d9b9(
            Self::zone(this),
            &mut IrOpcode::kJSBitwiseNot,
            &mut Operator::kNoProperties,
            c"JSBitwiseNot".as_ptr() as *const [i8; 13],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn Decrement(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_cffc(
            Self::zone(this),
            &mut IrOpcode::kJSDecrement,
            &mut Operator::kNoProperties,
            c"JSDecrement".as_ptr() as *const [i8; 12],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn Increment(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_cffc(
            Self::zone(this),
            &mut IrOpcode::kJSIncrement,
            &mut Operator::kNoProperties,
            c"JSIncrement".as_ptr() as *const [i8; 12],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn Negate(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_30e2(
            Self::zone(this),
            &mut IrOpcode::kJSNegate,
            &mut Operator::kNoProperties,
            c"JSNegate".as_ptr() as *const [i8; 9],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut hint_parameter,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_ShiftRightLogical_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_BitwiseAnd_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Add_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Subtract_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Exponentiate_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_ShiftLeft_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Modulus_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Divide_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_ShiftRight_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_InstanceOf_kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_BitwiseXor_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Multiply_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_BitwiseOr_kProperties_981: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub static JSOperatorBuilder_ShiftRightLogical_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_ShiftRightLogical_kProperties_981);

pub static JSOperatorBuilder_BitwiseAnd_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_BitwiseAnd_kProperties_981);

pub static JSOperatorBuilder_Add_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Add_kProperties_981);

pub static JSOperatorBuilder_Subtract_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Subtract_kProperties_981);

pub static JSOperatorBuilder_Exponentiate_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Exponentiate_kProperties_981);

pub static JSOperatorBuilder_ShiftLeft_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_ShiftLeft_kProperties_981);

pub static JSOperatorBuilder_Modulus_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Modulus_kProperties_981);

pub static JSOperatorBuilder_Divide_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Divide_kProperties_981);

pub static JSOperatorBuilder_ShiftRight_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_ShiftRight_kProperties_981);

pub static JSOperatorBuilder_InstanceOf_kProperties_: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_InstanceOf_kProperties);

pub static JSOperatorBuilder_BitwiseXor_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_BitwiseXor_kProperties_981);

pub static JSOperatorBuilder_Multiply_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Multiply_kProperties_981);

pub static JSOperatorBuilder_BitwiseOr_kProperties__981: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_BitwiseOr_kProperties_981);

impl JSOperatorBuilder {
    pub unsafe fn Add(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_f5e6(
            Self::zone(this),
            &mut IrOpcode::kJSAdd,
            JSOperatorBuilder_Add_kProperties__981.p(),
            c"JSAdd".as_ptr() as *const [i8; 6],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Add_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn BitwiseAnd(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_5a41(
            Self::zone(this),
            &mut IrOpcode::kJSBitwiseAnd,
            JSOperatorBuilder_BitwiseAnd_kProperties__981.p(),
            c"JSBitwiseAnd".as_ptr() as *const [i8; 13],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_BitwiseAnd_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn BitwiseOr(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_6eb2(
            Self::zone(this),
            &mut IrOpcode::kJSBitwiseOr,
            JSOperatorBuilder_BitwiseOr_kProperties__981.p(),
            c"JSBitwiseOr".as_ptr() as *const [i8; 12],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_BitwiseOr_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn BitwiseXor(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_5a41(
            Self::zone(this),
            &mut IrOpcode::kJSBitwiseXor,
            JSOperatorBuilder_BitwiseXor_kProperties__981.p(),
            c"JSBitwiseXor".as_ptr() as *const [i8; 13],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_BitwiseXor_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn Divide(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_e429(
            Self::zone(this),
            &mut IrOpcode::kJSDivide,
            JSOperatorBuilder_Divide_kProperties__981.p(),
            c"JSDivide".as_ptr() as *const [i8; 9],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Divide_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn Exponentiate(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_b358(
            Self::zone(this),
            &mut IrOpcode::kJSExponentiate,
            JSOperatorBuilder_Exponentiate_kProperties__981.p(),
            c"JSExponentiate".as_ptr() as *const [i8; 15],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Exponentiate_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn InstanceOf(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_5a41(
            Self::zone(this),
            &mut IrOpcode::kJSInstanceOf,
            JSOperatorBuilder_InstanceOf_kProperties_.p(),
            c"JSInstanceOf".as_ptr() as *const [i8; 13],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_InstanceOf_kProperties),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn Modulus(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_011c(
            Self::zone(this),
            &mut IrOpcode::kJSModulus,
            JSOperatorBuilder_Modulus_kProperties__981.p(),
            c"JSModulus".as_ptr() as *const [i8; 10],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Modulus_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn Multiply(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_a024(
            Self::zone(this),
            &mut IrOpcode::kJSMultiply,
            JSOperatorBuilder_Multiply_kProperties__981.p(),
            c"JSMultiply".as_ptr() as *const [i8; 11],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Multiply_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn ShiftLeft(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_6eb2(
            Self::zone(this),
            &mut IrOpcode::kJSShiftLeft,
            JSOperatorBuilder_ShiftLeft_kProperties__981.p(),
            c"JSShiftLeft".as_ptr() as *const [i8; 12],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_ShiftLeft_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn ShiftRight(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_5a41(
            Self::zone(this),
            &mut IrOpcode::kJSShiftRight,
            JSOperatorBuilder_ShiftRight_kProperties__981.p(),
            c"JSShiftRight".as_ptr() as *const [i8; 13],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_ShiftRight_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn ShiftRightLogical(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_7d4d(
            Self::zone(this),
            &mut IrOpcode::kJSShiftRightLogical,
            JSOperatorBuilder_ShiftRightLogical_kProperties__981.p(),
            c"JSShiftRightLogical".as_ptr() as *const [i8; 20],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_ShiftRightLogical_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn Subtract(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_a024(
            Self::zone(this),
            &mut IrOpcode::kJSSubtract,
            JSOperatorBuilder_Subtract_kProperties__981.p(),
            c"JSSubtract".as_ptr() as *const [i8; 11],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Subtract_kProperties_981),
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_Equal_kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_LessThan_kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_LessThanOrEqual_kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_GreaterThanOrEqual_kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_GreaterThan_kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_StrictEqual_kProperties: Flags_Property_u8 = Flags_Property_u8 { mask_: 124 };

pub static JSOperatorBuilder_Equal_kProperties_: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Equal_kProperties);

pub static JSOperatorBuilder_LessThan_kProperties_: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_LessThan_kProperties);

pub static JSOperatorBuilder_LessThanOrEqual_kProperties_: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_LessThanOrEqual_kProperties);

pub static JSOperatorBuilder_StrictEqual_kProperties_: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_StrictEqual_kProperties);

pub static JSOperatorBuilder_GreaterThanOrEqual_kProperties_: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_GreaterThanOrEqual_kProperties);

pub static JSOperatorBuilder_GreaterThan_kProperties_: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_GreaterThan_kProperties);

impl JSOperatorBuilder {
    pub unsafe fn Equal(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_CompareOperationHint(feedback);
        Zone::New_a4c6(
            Self::zone(this),
            &mut IrOpcode::kJSEqual,
            JSOperatorBuilder_Equal_kProperties_.p(),
            c"JSEqual".as_ptr() as *const [i8; 8],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Equal_kProperties),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn GreaterThan(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_CompareOperationHint(feedback);
        Zone::New_845e(
            Self::zone(this),
            &mut IrOpcode::kJSGreaterThan,
            JSOperatorBuilder_GreaterThan_kProperties_.p(),
            c"JSGreaterThan".as_ptr() as *const [i8; 14],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_GreaterThan_kProperties),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn GreaterThanOrEqual(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_CompareOperationHint(feedback);
        Zone::New_fd34(
            Self::zone(this),
            &mut IrOpcode::kJSGreaterThanOrEqual,
            JSOperatorBuilder_GreaterThanOrEqual_kProperties_.p(),
            c"JSGreaterThanOrEqual".as_ptr() as *const [i8; 21],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_GreaterThanOrEqual_kProperties),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn LessThan(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_CompareOperationHint(feedback);
        Zone::New_82db(
            Self::zone(this),
            &mut IrOpcode::kJSLessThan,
            JSOperatorBuilder_LessThan_kProperties_.p(),
            c"JSLessThan".as_ptr() as *const [i8; 11],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_LessThan_kProperties),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn LessThanOrEqual(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_CompareOperationHint(feedback);
        Zone::New_9eb3(
            Self::zone(this),
            &mut IrOpcode::kJSLessThanOrEqual,
            JSOperatorBuilder_LessThanOrEqual_kProperties_.p(),
            c"JSLessThanOrEqual".as_ptr() as *const [i8; 18],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_LessThanOrEqual_kProperties),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn StrictEqual(this: *mut Self, feedback: CompareOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_CompareOperationHint(feedback);
        Zone::New_845e(
            Self::zone(this),
            &mut IrOpcode::kJSStrictEqual,
            JSOperatorBuilder_StrictEqual_kProperties_.p(),
            c"JSStrictEqual".as_ptr() as *const [i8; 14],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_StrictEqual_kProperties),
            &raw mut hint_parameter,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_Modulus_kProperties_1003: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Multiply_kProperties_1003: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Subtract_kProperties_1003: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Divide_kProperties_1003: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Add_kProperties_1003: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_Exponentiate_kProperties_1003: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub static JSOperatorBuilder_Modulus_kProperties__1003: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Modulus_kProperties_1003);

pub static JSOperatorBuilder_Multiply_kProperties__1003: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Multiply_kProperties_1003);

pub static JSOperatorBuilder_Subtract_kProperties__1003: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Subtract_kProperties_1003);

pub static JSOperatorBuilder_Divide_kProperties__1003: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Divide_kProperties_1003);

pub static JSOperatorBuilder_Add_kProperties__1003: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Add_kProperties_1003);

pub static JSOperatorBuilder_Exponentiate_kProperties__1003: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_Exponentiate_kProperties_1003);

impl JSOperatorBuilder {
    pub unsafe fn Add_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_ff21(
            Self::zone(this),
            &mut IrOpcode::kJSAdd,
            JSOperatorBuilder_Add_kProperties__1003.p(),
            c"JSAdd".as_ptr() as *const [i8; 6],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Add_kProperties_1003),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn Divide_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_c5c1(
            Self::zone(this),
            &mut IrOpcode::kJSDivide,
            JSOperatorBuilder_Divide_kProperties__1003.p(),
            c"JSDivide".as_ptr() as *const [i8; 9],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Divide_kProperties_1003),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn Exponentiate_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_a09e(
            Self::zone(this),
            &mut IrOpcode::kJSExponentiate,
            JSOperatorBuilder_Exponentiate_kProperties__1003.p(),
            c"JSExponentiate".as_ptr() as *const [i8; 15],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Exponentiate_kProperties_1003),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn Modulus_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_9b16(
            Self::zone(this),
            &mut IrOpcode::kJSModulus,
            JSOperatorBuilder_Modulus_kProperties__1003.p(),
            c"JSModulus".as_ptr() as *const [i8; 10],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Modulus_kProperties_1003),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn Multiply_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_82db(
            Self::zone(this),
            &mut IrOpcode::kJSMultiply,
            JSOperatorBuilder_Multiply_kProperties__1003.p(),
            c"JSMultiply".as_ptr() as *const [i8; 11],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Multiply_kProperties_1003),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn Subtract_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_82db(
            Self::zone(this),
            &mut IrOpcode::kJSSubtract,
            JSOperatorBuilder_Subtract_kProperties__1003.p(),
            c"JSSubtract".as_ptr() as *const [i8; 11],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_Subtract_kProperties_1003),
            &raw mut hint_parameter,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_BitwiseXor_kProperties_1004: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_BitwiseAnd_kProperties_1004: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_ShiftRight_kProperties_1004: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_BitwiseOr_kProperties_1004: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_ShiftLeft_kProperties_1004: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub const JSOperatorBuilder_ShiftRightLogical_kProperties_1004: Flags_Property_u8 = Flags_Property_u8 { mask_: 0 };

pub static JSOperatorBuilder_BitwiseXor_kProperties__1004: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_BitwiseXor_kProperties_1004);

pub static JSOperatorBuilder_BitwiseAnd_kProperties__1004: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_BitwiseAnd_kProperties_1004);

pub static JSOperatorBuilder_ShiftRight_kProperties__1004: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_ShiftRight_kProperties_1004);

pub static JSOperatorBuilder_BitwiseOr_kProperties__1004: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_BitwiseOr_kProperties_1004);

pub static JSOperatorBuilder_ShiftLeft_kProperties__1004: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_ShiftLeft_kProperties_1004);

pub static JSOperatorBuilder_ShiftRightLogical_kProperties__1004: rt::Const<Flags_Property_u8> =
    rt::Const::new(JSOperatorBuilder_ShiftRightLogical_kProperties_1004);

impl JSOperatorBuilder {
    pub unsafe fn BitwiseAnd_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_2bbb(
            Self::zone(this),
            &mut IrOpcode::kJSBitwiseAnd,
            JSOperatorBuilder_BitwiseAnd_kProperties__1004.p(),
            c"JSBitwiseAnd".as_ptr() as *const [i8; 13],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_BitwiseAnd_kProperties_1004),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn BitwiseOr_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_cb5c(
            Self::zone(this),
            &mut IrOpcode::kJSBitwiseOr,
            JSOperatorBuilder_BitwiseOr_kProperties__1004.p(),
            c"JSBitwiseOr".as_ptr() as *const [i8; 12],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_BitwiseOr_kProperties_1004),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn BitwiseXor_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_2bbb(
            Self::zone(this),
            &mut IrOpcode::kJSBitwiseXor,
            JSOperatorBuilder_BitwiseXor_kProperties__1004.p(),
            c"JSBitwiseXor".as_ptr() as *const [i8; 13],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_BitwiseXor_kProperties_1004),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn ShiftLeft_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_cb5c(
            Self::zone(this),
            &mut IrOpcode::kJSShiftLeft,
            JSOperatorBuilder_ShiftLeft_kProperties__1004.p(),
            c"JSShiftLeft".as_ptr() as *const [i8; 12],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_ShiftLeft_kProperties_1004),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn ShiftRight_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_2bbb(
            Self::zone(this),
            &mut IrOpcode::kJSShiftRight,
            JSOperatorBuilder_ShiftRight_kProperties__1004.p(),
            c"JSShiftRight".as_ptr() as *const [i8; 13],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_ShiftRight_kProperties_1004),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn ShiftRightLogical_BinaryOperationHint(this: *mut Self, hint: BinaryOperationHint) -> *const Operator {
        let mut hint_parameter = EmbeddedHintParameter::new_BinaryOperationHint(hint);
        Zone::New_dd05(
            Self::zone(this),
            &mut IrOpcode::kJSShiftRightLogical,
            JSOperatorBuilder_ShiftRightLogical_kProperties__1004.p(),
            c"JSShiftRightLogical".as_ptr() as *const [i8; 20],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut Operator::ZeroIfNoThrow(JSOperatorBuilder_ShiftRightLogical_kProperties_1004),
            &raw mut hint_parameter,
        ) as *const Operator
    }

    pub unsafe fn DefineKeyedOwnPropertyInLiteral(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_bee4(
            Self::zone(this),
            &mut IrOpcode::kJSDefineKeyedOwnPropertyInLiteral,
            &mut Operator::kNoThrow,
            c"JSDefineKeyedOwnPropertyInLiteral".as_ptr() as *const [i8; 34],
            JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kObject: i32 = 1;

pub const JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kName: i32 = 1;

pub const JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kValue: i32 = 1;

pub const JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kFlags: i32 = 1;

pub const JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kArity: i32 =
    JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kObject
        + JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kName
        + JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kValue
        + JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kFlags
        + JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kFeedbackVector;

pub static JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kArity_: rt::Const<i32> =
    rt::Const::new(JSOperatorBuilder_DefineKeyedOwnPropertyInLiteral_kArity);

impl JSOperatorBuilder {
    pub unsafe fn StoreInArrayLiteral(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_2ac8(
            Self::zone(this),
            &mut IrOpcode::kJSStoreInArrayLiteral,
            &mut Operator::kNoThrow,
            c"JSStoreInArrayLiteral".as_ptr() as *const [i8; 22],
            JSOperatorBuilder_StoreInArrayLiteral_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_StoreInArrayLiteral_kArray: i32 = 1;

pub const JSOperatorBuilder_StoreInArrayLiteral_kIndex: i32 = 1;

pub const JSOperatorBuilder_StoreInArrayLiteral_kValue: i32 = 1;

pub const JSOperatorBuilder_StoreInArrayLiteral_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_StoreInArrayLiteral_kArity: i32 = JSOperatorBuilder_StoreInArrayLiteral_kArray
    + JSOperatorBuilder_StoreInArrayLiteral_kIndex
    + JSOperatorBuilder_StoreInArrayLiteral_kValue
    + JSOperatorBuilder_StoreInArrayLiteral_kFeedbackVector;

pub static JSOperatorBuilder_StoreInArrayLiteral_kArity_: rt::Const<i32> =
    rt::Const::new(JSOperatorBuilder_StoreInArrayLiteral_kArity);

impl JSOperatorBuilder {
    pub unsafe fn CallForwardVarargs(this: *mut Self, arity: usize, start_index: u32) -> *const Operator {
        let mut parameters = CallForwardVarargsParameters::new(arity, start_index);
        Zone::New_dac7(
            Self::zone(this),
            &mut IrOpcode::kJSCallForwardVarargs,
            &mut Operator::kNoProperties,
            c"JSCallForwardVarargs".as_ptr() as *const [i8; 21],
            &mut parameters.arity(),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn Call(
        this: *mut Self,
        arity: usize,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
        convert_mode: ConvertReceiverMode,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> *const Operator {
        let mut parameters =
            CallParameters::new(arity, *frequency, *feedback, convert_mode, speculation_mode, feedback_relation);
        Zone::New_2851(
            Self::zone(this),
            &mut IrOpcode::kJSCall,
            &mut Operator::kNoProperties,
            c"JSCall".as_ptr() as *const [i8; 7],
            &mut CallParameters::arity(&raw const parameters),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CallWithArrayLike(
        this: *mut Self,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> *const Operator {
        let mut parameters = CallParameters::new(
            JSCallOrConstructNode::ArityForArgc(JSOperatorBuilder_CallWithArrayLike_kTheArrayLikeObject) as usize,
            *frequency,
            *feedback,
            convert_receiver_mode::kAny,
            speculation_mode,
            feedback_relation,
        );
        Zone::New_3ce6(
            Self::zone(this),
            &mut IrOpcode::kJSCallWithArrayLike,
            &mut Operator::kNoProperties,
            c"JSCallWithArrayLike".as_ptr() as *const [i8; 20],
            &mut CallParameters::arity(&raw const parameters),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_CallWithArrayLike_kTheArrayLikeObject: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn CallWithSpread(
        this: *mut Self,
        arity: u32,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> *const Operator {
        let mut parameters = CallParameters::new(
            arity as usize,
            *frequency,
            *feedback,
            convert_receiver_mode::kAny,
            speculation_mode,
            feedback_relation,
        );
        Zone::New_61cc(
            Self::zone(this),
            &mut IrOpcode::kJSCallWithSpread,
            &mut Operator::kNoProperties,
            c"JSCallWithSpread".as_ptr() as *const [i8; 17],
            &mut CallParameters::arity(&raw const parameters),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CallRuntime(this: *mut Self, id: Runtime_FunctionId) -> *const Operator {
        let f = Runtime::FunctionForId(id);
        Self::CallRuntime_Function_ptr(
            this,
            f,
            (*f).nargs as usize,
            Flags_Property_u8::new_Property(Operator::kNoProperties),
        )
    }

    pub unsafe fn CallRuntime_usize(
        this: *mut Self,
        id: Runtime_FunctionId,
        arity: usize,
        properties: Flags_Property_u8,
    ) -> *const Operator {
        let f = Runtime::FunctionForId(id);
        Self::CallRuntime_Function_ptr(this, f, arity, properties)
    }

    pub unsafe fn CallRuntime_Function_ptr(
        this: *mut Self,
        f: *const Runtime_Function,
        arity: usize,
        mut properties: Flags_Property_u8,
    ) -> *const Operator {
        let mut parameters = CallRuntimeParameters::new((*f).function_id, arity);
        Zone::New_3ce4(
            Self::zone(this),
            &mut IrOpcode::kJSCallRuntime,
            &raw mut properties,
            c"JSCallRuntime".as_ptr() as *const [i8; 14],
            &mut parameters.arity(),
            &mut 1,
            &mut 1,
            &raw const (*f).result_size,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CallWasm(
        this: *mut Self,
        native_module: *mut NativeModule,
        wasm_function_index: i32,
        shared_fct_info: SharedFunctionInfoRef,
        feedback: *const FeedbackSource,
        internal_function: Handle_WasmInternalFunction,
    ) -> *const Operator {
        let mut parameters = rt::room!(JSWasmCallParameters);
        JSWasmCallParameters::ctor(
            &raw mut parameters,
            native_module,
            wasm_function_index,
            shared_fct_info,
            feedback,
            internal_function,
        );
        Zone::New_9122(
            Self::zone(this),
            &mut IrOpcode::kJSWasmCall,
            &mut Operator::kNoProperties,
            c"JSWasmCall".as_ptr() as *const [i8; 11],
            &mut JSWasmCallParameters::input_count(&raw const parameters),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn ConstructForwardVarargs(this: *mut Self, arity: usize, start_index: u32) -> *const Operator {
        let mut parameters = ConstructForwardVarargsParameters::new(arity, start_index);
        Zone::New_b52e(
            Self::zone(this),
            &mut IrOpcode::kJSConstructForwardVarargs,
            &mut Operator::kNoProperties,
            c"JSConstructForwardVarargs".as_ptr() as *const [i8; 26],
            &mut parameters.arity(),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    // Note: frequency is taken by reference to work around a GCC bug
    // on AIX (v8:8193).
    pub unsafe fn Construct(
        this: *mut Self,
        arity: u32,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut parameters = ConstructParameters::new(arity, *frequency, *feedback);
        Zone::New_d776(
            Self::zone(this),
            &mut IrOpcode::kJSConstruct,
            &mut Operator::kNoProperties,
            c"JSConstruct".as_ptr() as *const [i8; 12],
            &mut ConstructParameters::arity(&raw const parameters),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn ConstructWithArrayLike(
        this: *mut Self,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut parameters = ConstructParameters::new(
            JSCallOrConstructNode::ArityForArgc(JSOperatorBuilder_ConstructWithArrayLike_kTheArrayLikeObject) as u32,
            *frequency,
            *feedback,
        );
        Zone::New_5246(
            Self::zone(this),
            &mut IrOpcode::kJSConstructWithArrayLike,
            &mut Operator::kNoProperties,
            c"JSConstructWithArrayLike".as_ptr() as *const [i8; 25],
            &mut ConstructParameters::arity(&raw const parameters),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_ConstructWithArrayLike_kTheArrayLikeObject: i32 = 1;

impl JSOperatorBuilder {
    pub unsafe fn ConstructWithSpread(
        this: *mut Self,
        arity: u32,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut parameters = ConstructParameters::new(arity, *frequency, *feedback);
        Zone::New_78d3(
            Self::zone(this),
            &mut IrOpcode::kJSConstructWithSpread,
            &mut Operator::kNoProperties,
            c"JSConstructWithSpread".as_ptr() as *const [i8; 22],
            &mut ConstructParameters::arity(&raw const parameters),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn ConstructForwardAllArgs(
        this: *mut Self,
        frequency: *const CallFrequency,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        // Use 0 as a fake arity. This operator will be reduced away to either a call
        // to Builtin::kConstructForwardAllArgs or an ordinary
        // JSConstruct.
        let mut parameters =
            ConstructParameters::new(JSCallOrConstructNode::ArityForArgc(0) as u32, *frequency, *feedback);
        Zone::New_f86c(
            Self::zone(this),
            &mut IrOpcode::kJSConstructForwardAllArgs,
            &mut Operator::kNoProperties,
            c"JSConstructForwardAllArgs".as_ptr() as *const [i8; 26],
            &mut ConstructParameters::arity(&raw const parameters),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn LoadNamed(this: *mut Self, name: NameRef, feedback: *const FeedbackSource) -> *const Operator {
        let mut access = NamedAccess::new(language_mode::kSloppy, name, *feedback);
        Zone::New_be01(
            Self::zone(this),
            &mut IrOpcode::kJSLoadNamed,
            &mut Operator::kNoProperties,
            c"JSLoadNamed".as_ptr() as *const [i8; 12],
            JSOperatorBuilder_LoadNamed_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_LoadNamed_kObject: i32 = 1;

pub const JSOperatorBuilder_LoadNamed_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_LoadNamed_kArity: i32 =
    JSOperatorBuilder_LoadNamed_kObject + JSOperatorBuilder_LoadNamed_kFeedbackVector;

pub static JSOperatorBuilder_LoadNamed_kArity_: rt::Const<i32> = rt::Const::new(JSOperatorBuilder_LoadNamed_kArity);

impl JSOperatorBuilder {
    pub unsafe fn LoadNamedFromSuper(
        this: *mut Self,
        name: NameRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut access = NamedAccess::new(language_mode::kSloppy, name, *feedback);
        Zone::New_8fca(
            Self::zone(this),
            &mut IrOpcode::kJSLoadNamedFromSuper,
            &mut Operator::kNoProperties,
            c"JSLoadNamedFromSuper".as_ptr() as *const [i8; 21],
            JSOperatorBuilder_LoadNamedFromSuper_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_LoadNamedFromSuper_kReceiver: i32 = 1;

pub const JSOperatorBuilder_LoadNamedFromSuper_kHomeObject: i32 = 1;

pub const JSOperatorBuilder_LoadNamedFromSuper_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_LoadNamedFromSuper_kArity: i32 = JSOperatorBuilder_LoadNamedFromSuper_kReceiver
    + JSOperatorBuilder_LoadNamedFromSuper_kHomeObject
    + JSOperatorBuilder_LoadNamedFromSuper_kFeedbackVector;

pub static JSOperatorBuilder_LoadNamedFromSuper_kArity_: rt::Const<i32> =
    rt::Const::new(JSOperatorBuilder_LoadNamedFromSuper_kArity);

impl JSOperatorBuilder {
    pub unsafe fn LoadProperty(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut access = PropertyAccess::new(language_mode::kSloppy, *feedback);
        Zone::New_5608(
            Self::zone(this),
            &mut IrOpcode::kJSLoadProperty,
            &mut Operator::kNoProperties,
            c"JSLoadProperty".as_ptr() as *const [i8; 15],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn GetIterator(
        this: *mut Self,
        load_feedback: *const FeedbackSource,
        call_feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut access = GetIteratorParameters::new(*load_feedback, *call_feedback);
        Zone::New_ed4d(
            Self::zone(this),
            &mut IrOpcode::kJSGetIterator,
            &mut Operator::kNoProperties,
            c"JSGetIterator".as_ptr() as *const [i8; 14],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn ForOfNext(this: *mut Self, call_feedback: *const FeedbackSource) -> *const Operator {
        let mut access = ForOfNextParameters::new(*call_feedback);
        Zone::New_708f(
            Self::zone(this),
            &mut IrOpcode::kJSForOfNext,
            &mut Operator::kNoProperties,
            c"JSForOfNext".as_ptr() as *const [i8; 12],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn HasProperty(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut access = PropertyAccess::new(language_mode::kSloppy, *feedback);
        Zone::New_dc47(
            Self::zone(this),
            &mut IrOpcode::kJSHasProperty,
            &mut Operator::kNoProperties,
            c"JSHasProperty".as_ptr() as *const [i8; 14],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn ForInNext(this: *mut Self, mode: ForInMode, feedback: *const FeedbackSource) -> *const Operator {
        Zone::New_fa61(
            Self::zone(this),
            &mut IrOpcode::kJSForInNext,
            &mut Operator::kNoProperties,
            c"JSForInNext".as_ptr() as *const [i8; 12],
            &mut 5,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &mut ForInParameters::new(*feedback, mode),
        ) as *const Operator
    }

    pub unsafe fn ForInPrepare(this: *mut Self, mode: ForInMode, feedback: *const FeedbackSource) -> *const Operator {
        Zone::New_6973(
            Self::zone(this),
            &mut IrOpcode::kJSForInPrepare,
            &mut op_or(Operator::kNoWrite, Operator::kNoThrow),
            c"JSForInPrepare".as_ptr() as *const [i8; 15],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 3,
            &mut 1,
            &mut 1,
            &mut ForInParameters::new(*feedback, mode),
        ) as *const Operator
    }

    pub unsafe fn GeneratorStore(this: *mut Self, mut register_count: i32) -> *const Operator {
        Zone::New_Operator1_i32_3985(
            Self::zone(this),
            &mut IrOpcode::kJSGeneratorStore,
            &mut Operator::kNoThrow,
            c"JSGeneratorStore".as_ptr() as *const [i8; 17],
            &mut 3i32.wrapping_add(register_count),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 0,
            &raw mut register_count,
        ) as *const Operator
    }

    pub unsafe fn DetachContextCell(this: *mut Self, mut index: i32) -> *const Operator {
        Zone::New_Operator1_i32_c9c2(
            Self::zone(this),
            &mut IrOpcode::kJSDetachContextCell,
            &mut Operator::kNoThrow,
            c"JSDetachContextCell".as_ptr() as *const [i8; 20],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 0,
            &raw mut index,
        ) as *const Operator
    }
}

pub unsafe fn RegisterCountOf(op: *const Operator) -> i32 { *OpParameter_i32(op) }

pub unsafe fn GeneratorStoreValueCountOf(op: *const Operator) -> i32 { *OpParameter_i32(op) }

impl JSOperatorBuilder {
    pub unsafe fn GeneratorRestoreRegister(this: *mut Self, mut index: i32) -> *const Operator {
        Zone::New_Operator1_i32_a818(
            Self::zone(this),
            &mut IrOpcode::kJSGeneratorRestoreRegister,
            &mut Operator::kNoThrow,
            c"JSGeneratorRestoreRegister".as_ptr() as *const [i8; 27],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut index,
        ) as *const Operator
    }
}

pub unsafe fn RestoreRegisterIndexOf(op: *const Operator) -> i32 { *OpParameter_i32(op) }

impl JSOperatorBuilder {
    pub unsafe fn SetNamedProperty(
        this: *mut Self,
        language_mode: LanguageMode,
        name: NameRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut access = NamedAccess::new(language_mode, name, *feedback);
        Zone::New_0fd3(
            Self::zone(this),
            &mut IrOpcode::kJSSetNamedProperty,
            &mut Operator::kNoProperties,
            c"JSSetNamedProperty".as_ptr() as *const [i8; 19],
            JSOperatorBuilder_SetNamedProperty_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_SetNamedProperty_kObject: i32 = 1;

pub const JSOperatorBuilder_SetNamedProperty_kValue: i32 = 1;

pub const JSOperatorBuilder_SetNamedProperty_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_SetNamedProperty_kArity: i32 = JSOperatorBuilder_SetNamedProperty_kObject
    + JSOperatorBuilder_SetNamedProperty_kValue
    + JSOperatorBuilder_SetNamedProperty_kFeedbackVector;

pub static JSOperatorBuilder_SetNamedProperty_kArity_: rt::Const<i32> =
    rt::Const::new(JSOperatorBuilder_SetNamedProperty_kArity);

impl JSOperatorBuilder {
    pub unsafe fn SetKeyedProperty(
        this: *mut Self,
        language_mode: LanguageMode,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut access = PropertyAccess::new(language_mode, *feedback);
        Zone::New_7673(
            Self::zone(this),
            &mut IrOpcode::kJSSetKeyedProperty,
            &mut Operator::kNoProperties,
            c"JSSetKeyedProperty".as_ptr() as *const [i8; 19],
            &mut 4,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn DefineKeyedOwnProperty(
        this: *mut Self,
        language_mode: LanguageMode,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut access = PropertyAccess::new(language_mode, *feedback);
        Zone::New_ec86(
            Self::zone(this),
            &mut IrOpcode::kJSDefineKeyedOwnProperty,
            &mut Operator::kNoProperties,
            c"JSDefineKeyedOwnProperty".as_ptr() as *const [i8; 25],
            &mut 5,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 2,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn DefineNamedOwnProperty(
        this: *mut Self,
        in_literal: bool,
        name: NameRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut parameters = DefineNamedOwnPropertyParameters::new(in_literal, name, *feedback);
        Zone::New_aae0(
            Self::zone(this),
            &mut IrOpcode::kJSDefineNamedOwnProperty,
            &mut Operator::kNoProperties,
            c"JSDefineNamedOwnProperty".as_ptr() as *const [i8; 25],
            JSOperatorBuilder_DefineNamedOwnProperty_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_DefineNamedOwnProperty_kObject: i32 = 1;

pub const JSOperatorBuilder_DefineNamedOwnProperty_kValue: i32 = 1;

pub const JSOperatorBuilder_DefineNamedOwnProperty_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_DefineNamedOwnProperty_kArity: i32 = JSOperatorBuilder_DefineNamedOwnProperty_kObject
    + JSOperatorBuilder_DefineNamedOwnProperty_kValue
    + JSOperatorBuilder_DefineNamedOwnProperty_kFeedbackVector;

pub static JSOperatorBuilder_DefineNamedOwnProperty_kArity_: rt::Const<i32> =
    rt::Const::new(JSOperatorBuilder_DefineNamedOwnProperty_kArity);

impl JSOperatorBuilder {
    pub unsafe fn DeleteProperty(this: *mut Self) -> *const Operator {
        Zone::New_Operator_Value_4a89(
            Self::zone(this),
            &mut IrOpcode::kJSDeleteProperty,
            &mut Operator::kNoProperties,
            c"JSDeleteProperty".as_ptr() as *const [i8; 17],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
        )
    }

    pub unsafe fn CreateGeneratorObject(this: *mut Self, bytecode_array: Handle_BytecodeArray) -> *const Operator {
        let mut parameters = CreateGeneratorObjectParameters::new(bytecode_array);
        Zone::New_2199(
            Self::zone(this),
            &mut IrOpcode::kJSCreateGeneratorObject,
            &mut Operator::kNoThrow,
            c"JSCreateGeneratorObject".as_ptr() as *const [i8; 24],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn LoadGlobal(
        this: *mut Self,
        name: NameRef,
        feedback: *const FeedbackSource,
        typeof_mode: TypeofMode,
    ) -> *const Operator {
        let mut parameters = LoadGlobalParameters::new(name, *feedback, typeof_mode);
        Zone::New_7c40(
            Self::zone(this),
            &mut IrOpcode::kJSLoadGlobal,
            &mut Operator::kNoProperties,
            c"JSLoadGlobal".as_ptr() as *const [i8; 13],
            JSOperatorBuilder_LoadGlobal_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_LoadGlobal_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_LoadGlobal_kArity: i32 = JSOperatorBuilder_LoadGlobal_kFeedbackVector;

pub static JSOperatorBuilder_LoadGlobal_kArity_: rt::Const<i32> = rt::Const::new(JSOperatorBuilder_LoadGlobal_kArity);

impl JSOperatorBuilder {
    pub unsafe fn StoreGlobal(
        this: *mut Self,
        language_mode: LanguageMode,
        name: NameRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut parameters = StoreGlobalParameters::new(language_mode, *feedback, name);
        Zone::New_1c2d(
            Self::zone(this),
            &mut IrOpcode::kJSStoreGlobal,
            &mut Operator::kNoProperties,
            c"JSStoreGlobal".as_ptr() as *const [i8; 14],
            JSOperatorBuilder_StoreGlobal_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_StoreGlobal_kValue: i32 = 1;

pub const JSOperatorBuilder_StoreGlobal_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_StoreGlobal_kArity: i32 =
    JSOperatorBuilder_StoreGlobal_kValue + JSOperatorBuilder_StoreGlobal_kFeedbackVector;

pub static JSOperatorBuilder_StoreGlobal_kArity_: rt::Const<i32> = rt::Const::new(JSOperatorBuilder_StoreGlobal_kArity);

impl JSOperatorBuilder {
    pub unsafe fn HasContextExtension(this: *mut Self, mut depth: usize) -> *const Operator {
        Zone::New_Operator1_usize_9cf2(
            Self::zone(this),
            &mut IrOpcode::kJSHasContextExtension,
            &mut op_or(Operator::kNoWrite, Operator::kNoThrow),
            c"JSHasContextExtension".as_ptr() as *const [i8; 22],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut depth,
        ) as *const Operator
    }

    pub unsafe fn LoadContextNoCell(this: *mut Self, depth: usize, index: usize, immutable: bool) -> *const Operator {
        let mut access = rt::room!(ContextAccess);
        ContextAccess::ctor(&raw mut access, depth, index, immutable);
        Zone::New_31f3(
            Self::zone(this),
            &mut IrOpcode::kJSLoadContextNoCell,
            &mut op_or(Operator::kNoWrite, Operator::kNoThrow),
            c"JSLoadContextNoCell".as_ptr() as *const [i8; 20],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn LoadContext(this: *mut Self, depth: usize, index: usize) -> *const Operator {
        let mut access = rt::room!(ContextAccess);
        ContextAccess::ctor(&raw mut access, depth, index, false);
        Zone::New_20ba(
            Self::zone(this),
            &mut IrOpcode::kJSLoadContext,
            &mut op_or(Operator::kNoWrite, Operator::kNoThrow),
            c"JSLoadContext".as_ptr() as *const [i8; 14],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn StoreContextNoCell(this: *mut Self, depth: usize, index: usize) -> *const Operator {
        let mut access = rt::room!(ContextAccess);
        ContextAccess::ctor(&raw mut access, depth, index, false);
        Zone::New_ec57(
            Self::zone(this),
            &mut IrOpcode::kJSStoreContextNoCell,
            &mut op_or(Operator::kNoRead, Operator::kNoThrow),
            c"JSStoreContextNoCell".as_ptr() as *const [i8; 21],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 0,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn StoreContext(this: *mut Self, depth: usize, index: usize) -> *const Operator {
        let mut access = rt::room!(ContextAccess);
        ContextAccess::ctor(&raw mut access, depth, index, false);
        Zone::New_c344(
            Self::zone(this),
            &mut IrOpcode::kJSStoreContext,
            &mut op_or(Operator::kNoRead, Operator::kNoThrow),
            c"JSStoreContext".as_ptr() as *const [i8; 15],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &raw mut access,
        ) as *const Operator
    }

    pub unsafe fn LoadModule(this: *mut Self, mut cell_index: i32) -> *const Operator {
        Zone::New_Operator1_i32_c07d(
            Self::zone(this),
            &mut IrOpcode::kJSLoadModule,
            &mut op_or(Operator::kNoWrite, Operator::kNoThrow),
            c"JSLoadModule".as_ptr() as *const [i8; 13],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut cell_index,
        ) as *const Operator
    }

    pub unsafe fn GetImportMeta(this: *mut Self) -> *const Operator {
        Zone::New_Operator_Value_d8cb(
            Self::zone(this),
            &mut IrOpcode::kJSGetImportMeta,
            &mut Operator::kNoProperties,
            c"JSGetImportMeta".as_ptr() as *const [i8; 16],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
        )
    }

    pub unsafe fn StoreModule(this: *mut Self, mut cell_index: i32) -> *const Operator {
        Zone::New_Operator1_i32_a447(
            Self::zone(this),
            &mut IrOpcode::kJSStoreModule,
            &mut op_or(Operator::kNoRead, Operator::kNoThrow),
            c"JSStoreModule".as_ptr() as *const [i8; 14],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 0,
            &raw mut cell_index,
        ) as *const Operator
    }

    pub unsafe fn CreateArguments(this: *mut Self, mut type_: CreateArgumentsType) -> *const Operator {
        Zone::New_9df2(
            Self::zone(this),
            &mut IrOpcode::kJSCreateArguments,
            &mut Operator::kEliminatable,
            c"JSCreateArguments".as_ptr() as *const [i8; 18],
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut type_,
        ) as *const Operator
    }

    pub unsafe fn CreateArray(
        this: *mut Self,
        arity: usize,
        site: OptionalAllocationSiteRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        // constructor, new_target, arg1, ..., argN
        let value_input_count: i32 = (arity as i32).wrapping_add(2);
        let mut parameters = CreateArrayParameters::new(arity, site, *feedback);
        Zone::New_73ee(
            Self::zone(this),
            &mut IrOpcode::kJSCreateArray,
            &mut Operator::kNoProperties,
            c"JSCreateArray".as_ptr() as *const [i8; 14],
            &raw const value_input_count,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CreateArrayIterator(this: *mut Self, kind: IterationKind) -> *const Operator {
        let mut parameters = CreateArrayIteratorParameters::new(kind);
        Zone::New_2006(
            Self::zone(this),
            &mut IrOpcode::kJSCreateArrayIterator,
            &mut Operator::kEliminatable,
            c"JSCreateArrayIterator".as_ptr() as *const [i8; 22],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CreateAsyncFunctionObject(this: *mut Self, mut register_count: i32) -> *const Operator {
        Zone::New_Operator1_i32_77eb(
            Self::zone(this),
            &mut IrOpcode::kJSCreateAsyncFunctionObject,
            &mut Operator::kEliminatable,
            c"JSCreateAsyncFunctionObject".as_ptr() as *const [i8; 28],
            &mut 3,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut register_count,
        ) as *const Operator
    }

    pub unsafe fn CreateCollectionIterator(
        this: *mut Self,
        collection_kind: CollectionKind,
        iteration_kind: IterationKind,
    ) -> *const Operator {
        let mut parameters = CreateCollectionIteratorParameters::new(collection_kind, iteration_kind);
        Zone::New_29de(
            Self::zone(this),
            &mut IrOpcode::kJSCreateCollectionIterator,
            &mut Operator::kEliminatable,
            c"JSCreateCollectionIterator".as_ptr() as *const [i8; 27],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CreateBoundFunction(this: *mut Self, arity: usize, map: MapRef) -> *const Operator {
        // bound_target_function, bound_this, arg1, ..., argN
        let value_input_count: i32 = (arity as i32).wrapping_add(2);
        let mut parameters = CreateBoundFunctionParameters::new(arity, map);
        Zone::New_3e4b(
            Self::zone(this),
            &mut IrOpcode::kJSCreateBoundFunction,
            &mut Operator::kEliminatable,
            c"JSCreateBoundFunction".as_ptr() as *const [i8; 22],
            &raw const value_input_count,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CreateClosure(this: *mut Self, mut shared_info: SharedFunctionInfoRef) -> *const Operator {
        Zone::New_9967(
            Self::zone(this),
            &mut IrOpcode::kJSCreateClosure,
            &mut Operator::kEliminatable,
            c"JSCreateClosure".as_ptr() as *const [i8; 16],
            JSOperatorBuilder_CreateClosure_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut shared_info,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_CreateClosure_kFeedbackCell: i32 = 1;

pub const JSOperatorBuilder_CreateClosure_kArity: i32 = JSOperatorBuilder_CreateClosure_kFeedbackCell;

pub static JSOperatorBuilder_CreateClosure_kArity_: rt::Const<i32> =
    rt::Const::new(JSOperatorBuilder_CreateClosure_kArity);

pub unsafe fn SharedFunctionInfoOf(op: *const Operator) -> SharedFunctionInfoRef {
    *OpParameter_SharedFunctionInfoRef(op)
}

impl JSOperatorBuilder {
    pub unsafe fn CreateLiteralArray(
        this: *mut Self,
        description: ArrayBoilerplateDescriptionRef,
        feedback: *const FeedbackSource,
        literal_flags: i32,
        number_of_elements: i32,
    ) -> *const Operator {
        let mut parameters =
            CreateLiteralParameters::new(description.base, *feedback, number_of_elements, literal_flags);
        Zone::New_3c0d(
            Self::zone(this),
            &mut IrOpcode::kJSCreateLiteralArray,
            &mut Operator::kNoProperties,
            c"JSCreateLiteralArray".as_ptr() as *const [i8; 21],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CreateEmptyLiteralArray(this: *mut Self, feedback: *const FeedbackSource) -> *const Operator {
        let mut parameters = FeedbackParameter::new(*feedback);
        Zone::New_4f4d(
            Self::zone(this),
            &mut IrOpcode::kJSCreateEmptyLiteralArray,
            &mut Operator::kEliminatable,
            c"JSCreateEmptyLiteralArray".as_ptr() as *const [i8; 26],
            JSOperatorBuilder_CreateEmptyLiteralArray_kArity_.p(),
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut parameters,
        ) as *const Operator
    }
}

pub const JSOperatorBuilder_CreateEmptyLiteralArray_kFeedbackVector: i32 = 1;

pub const JSOperatorBuilder_CreateEmptyLiteralArray_kArity: i32 =
    JSOperatorBuilder_CreateEmptyLiteralArray_kFeedbackVector;

pub static JSOperatorBuilder_CreateEmptyLiteralArray_kArity_: rt::Const<i32> =
    rt::Const::new(JSOperatorBuilder_CreateEmptyLiteralArray_kArity);

impl JSOperatorBuilder {
    pub unsafe fn CreateArrayFromIterable(this: *mut Self) -> *const Operator {
        Zone::New_Operator_Value_8761(
            Self::zone(this),
            &mut IrOpcode::kJSCreateArrayFromIterable,
            &mut Operator::kNoProperties,
            c"JSCreateArrayFromIterable".as_ptr() as *const [i8; 26],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
        )
    }

    pub unsafe fn CreateLiteralObject(
        this: *mut Self,
        constant_properties: ObjectBoilerplateDescriptionRef,
        feedback: *const FeedbackSource,
        literal_flags: i32,
        number_of_properties: i32,
    ) -> *const Operator {
        let mut parameters = CreateLiteralParameters::new(
            constant_properties.base.base.base,
            *feedback,
            number_of_properties,
            literal_flags,
        );
        Zone::New_54d7(
            Self::zone(this),
            &mut IrOpcode::kJSCreateLiteralObject,
            &mut Operator::kNoProperties,
            c"JSCreateLiteralObject".as_ptr() as *const [i8; 22],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn SetPrototypeProperties(
        this: *mut Self,
        constant_properties: ObjectBoilerplateDescriptionRef,
        source: FeedbackSource,
    ) -> *const Operator {
        let mut parameters = SetPrototypePropertiesParameters::new(constant_properties, source);
        Zone::New_a09b(
            Self::zone(this),
            &mut IrOpcode::kJSSetPrototypeProperties,
            &mut Operator::kNoProperties,
            c"JSSetPrototypeProperties".as_ptr() as *const [i8; 25],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn GetTemplateObject(
        this: *mut Self,
        description: TemplateObjectDescriptionRef,
        shared: SharedFunctionInfoRef,
        feedback: *const FeedbackSource,
    ) -> *const Operator {
        let mut parameters = GetTemplateObjectParameters::new(description, shared, *feedback);
        Zone::New_143e(
            Self::zone(this),
            &mut IrOpcode::kJSGetTemplateObject,
            &mut Operator::kNoThrow,
            c"JSGetTemplateObject".as_ptr() as *const [i8; 20],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 0,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CloneObject(this: *mut Self, feedback: *const FeedbackSource, literal_flags: i32) -> *const Operator {
        let mut parameters = CloneObjectParameters::new(*feedback, literal_flags);
        Zone::New_5f51(
            Self::zone(this),
            &mut IrOpcode::kJSCloneObject,
            &mut Operator::kNoProperties,
            c"JSCloneObject".as_ptr() as *const [i8; 14],
            &mut 2,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn StackCheck(this: *mut Self, mut kind: StackCheckKind) -> *const Operator {
        let mut properties = Flags_Property_u8::new();
        match kind {
            stack_check_kind::kJSFunctionEntry | stack_check_kind::kCodeStubAssembler | stack_check_kind::kWasm => {
                properties = Flags_Property_u8::new_Property(Operator::kNoProperties);
            }
            stack_check_kind::kJSIterationBody => {
                properties = Flags_Property_u8::new_Property(Operator::kNoWrite);
            }
            _ => {}
        }
        Zone::New_6909(
            Self::zone(this),
            &mut IrOpcode::kJSStackCheck,
            &raw mut properties,
            c"JSStackCheck".as_ptr() as *const [i8; 13],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 0,
            &mut 1,
            &mut 2,
            &raw mut kind,
        ) as *const Operator
    }

    pub unsafe fn CreateEmptyLiteralObject(this: *mut Self) -> *const Operator {
        Zone::New_Operator_Value_bcfc(
            Self::zone(this),
            &mut IrOpcode::kJSCreateEmptyLiteralObject,
            &mut Operator::kNoProperties,
            c"JSCreateEmptyLiteralObject".as_ptr() as *const [i8; 27],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
        )
    }

    pub unsafe fn CreateLiteralRegExp(
        this: *mut Self,
        constant_pattern: StringRef,
        feedback: *const FeedbackSource,
        literal_flags: i32,
    ) -> *const Operator {
        let mut parameters = CreateLiteralParameters::new(constant_pattern.base.base, *feedback, -1, literal_flags);
        Zone::New_54d7(
            Self::zone(this),
            &mut IrOpcode::kJSCreateLiteralRegExp,
            &mut Operator::kNoProperties,
            c"JSCreateLiteralRegExp".as_ptr() as *const [i8; 22],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CreateFunctionContext(
        this: *mut Self,
        scope_info: ScopeInfoRef,
        slot_count: i32,
        scope_type: ScopeType,
    ) -> *const Operator {
        let mut parameters = CreateFunctionContextParameters::new(scope_info, slot_count, scope_type);
        Zone::New_b528(
            Self::zone(this),
            &mut IrOpcode::kJSCreateFunctionContext,
            &mut Operator::kNoProperties,
            c"JSCreateFunctionContext".as_ptr() as *const [i8; 24],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &raw mut parameters,
        ) as *const Operator
    }

    pub unsafe fn CreateCatchContext(this: *mut Self, scope_info: ScopeInfoRef) -> *const Operator {
        Zone::New_bd13(
            Self::zone(this),
            &mut IrOpcode::kJSCreateCatchContext,
            &mut Operator::kNoProperties,
            c"JSCreateCatchContext".as_ptr() as *const [i8; 21],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &mut { scope_info },
        ) as *const Operator
    }

    pub unsafe fn CreateWithContext(this: *mut Self, scope_info: ScopeInfoRef) -> *const Operator {
        Zone::New_5fa7(
            Self::zone(this),
            &mut IrOpcode::kJSCreateWithContext,
            &mut Operator::kNoProperties,
            c"JSCreateWithContext".as_ptr() as *const [i8; 20],
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &mut { scope_info },
        ) as *const Operator
    }

    pub unsafe fn CreateBlockContext(this: *mut Self, scope_info: ScopeInfoRef) -> *const Operator {
        Zone::New_bd13(
            Self::zone(this),
            &mut IrOpcode::kJSCreateBlockContext,
            &mut Operator::kNoProperties,
            c"JSCreateBlockContext".as_ptr() as *const [i8; 21],
            &mut 0,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 1,
            &mut 2,
            &mut { scope_info },
        ) as *const Operator
    }
}

pub unsafe fn ScopeInfoOf(op: *const Operator) -> ScopeInfoRef { *OpParameter_ScopeInfoRef(op) }

pub unsafe fn op_eq(lhs: ScopeInfoRef, rhs: ScopeInfoRef) -> bool {
    ScopeInfoRef::object(&raw const lhs).base.location() == ScopeInfoRef::object(&raw const rhs).base.location()
}

pub unsafe fn op_ne(lhs: ScopeInfoRef, rhs: ScopeInfoRef) -> bool { !op_eq(lhs, rhs) }

pub unsafe fn hash_value(ref_: ScopeInfoRef) -> usize { ScopeInfoRef::object(&raw const ref_).base.location() as usize }

pub unsafe fn op_shl(os: *mut ostream, ref_: ScopeInfoRef) -> *mut ostream {
    crate::src::objects::objects::op_shl(os, &Brief::new_1(ScopeInfoRef::object(&raw const ref_).op_deref().base.base))
}

// Predicates.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperator {
    pub _empty: u8,
}

impl JSOperator {
    #[inline]
    pub unsafe fn IsBinaryWithFeedback(opcode: u16) -> bool {
        match opcode {
            925 /* kJSAdd */ => true,
            926 /* kJSSubtract */ => true,
            927 /* kJSMultiply */ => true,
            928 /* kJSDivide */ => true,
            929 /* kJSModulus */ => true,
            930 /* kJSExponentiate */ => true,
            919 /* kJSBitwiseOr */ => true,
            920 /* kJSBitwiseXor */ => true,
            921 /* kJSBitwiseAnd */ => true,
            922 /* kJSShiftLeft */ => true,
            923 /* kJSShiftRight */ => true,
            924 /* kJSShiftRightLogical */ => true,
            932 /* kJSInstanceOf */ => true,
            _ => false,
        }
    }
}

// Defines the frequency a given Call/Construct site was executed. For some
// call sites the frequency is not known.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallFrequency {
    pub value_: f32,
}

impl CallFrequency {
    #[inline]
    pub unsafe fn new() -> Self { Self { value_: f32::NAN } }

    #[inline]
    pub unsafe fn new_f32(value: f32) -> Self { Self { value_: value } }

    #[inline]
    pub unsafe fn IsKnown(self) -> bool { !self.IsUnknown() }

    #[inline]
    pub unsafe fn IsUnknown(self) -> bool { isnan(self.value_) }

    #[inline]
    pub unsafe fn value(self) -> f32 { self.value_ }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, that: *const Self) -> bool {
        bit_cast_u32_f32(&raw const (*this).value_) == bit_cast_u32_f32(&raw const (*that).value_)
    }
}

#[inline]
pub unsafe fn hash_value_CallFrequency_ref(f: *const CallFrequency) -> usize {
    bit_cast_u32_f32(&raw const (*f).value_) as usize
}

// Defines the flags for a JavaScript call forwarding parameters. This
// is used as parameter by JSConstructForwardVarargs operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructForwardVarargsParameters {
    pub bit_field_: u32,
}

impl ConstructForwardVarargsParameters {
    #[inline]
    pub unsafe fn new(arity: usize, start_index: u32) -> Self {
        Self { bit_field_: BitField_usize_0_16::encode(arity) | BitField_u32_16_16::encode(start_index) }
    }

    #[inline]
    pub unsafe fn arity(self) -> usize { BitField_usize_0_16::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn start_index(self) -> u32 { BitField_u32_16_16::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn op_eq(self, that: Self) -> bool { self.bit_field_ == that.bit_field_ }
}

#[inline]
pub unsafe fn hash_value_ConstructForwardVarargsParameters_ref(p: ConstructForwardVarargsParameters) -> usize {
    p.bit_field_ as usize
}

// Defines the arity (parameters plus the target and new target) and the
// feedback for a JavaScript constructor call. This is used as a parameter by
// JSConstruct, JSConstructWithArrayLike, and JSConstructWithSpread operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConstructParameters {
    pub arity_: u32,
    pub frequency_: CallFrequency,
    pub feedback_: FeedbackSource,
}

impl ConstructParameters {
    // A separate declaration to get around circular declaration dependencies.
    // Checked to equal JSConstructNode::kExtraInputCount below.
    pub const kExtraConstructInputCount: i32 = 3;

    #[inline]
    pub unsafe fn new(arity: u32, frequency: CallFrequency, feedback: FeedbackSource) -> Self {
        Self { arity_: arity, frequency_: frequency, feedback_: feedback }
    }

    // TODO(jgruber): Consider removing `arity()` and just storing the arity
    // without extra args in ConstructParameters. Every spot that creates
    // ConstructParameters artifically adds the extra args. Every spot that uses
    // ConstructParameters artificially subtracts the extra args.
    // We keep them for now for consistency with other spots
    // that expect `arity()` to include extra args.
    #[inline]
    pub unsafe fn arity(this: *const Self) -> u32 { (*this).arity_ }

    #[inline]
    pub unsafe fn arity_without_implicit_args(this: *const Self) -> i32 {
        (*this).arity_.wrapping_sub(Self::kExtraConstructInputCount as u32) as i32
    }

    #[inline]
    pub unsafe fn frequency(this: *const Self) -> *const CallFrequency { &raw const (*this).frequency_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

// Defines the flags for a JavaScript call forwarding parameters. This
// is used as parameter by JSCallForwardVarargs operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallForwardVarargsParameters {
    pub bit_field_: u32,
}

impl CallForwardVarargsParameters {
    #[inline]
    pub unsafe fn new(arity: usize, start_index: u32) -> Self {
        Self { bit_field_: BitField_usize_0_15::encode(arity) | BitField_u32_15_15::encode(start_index) }
    }

    #[inline]
    pub unsafe fn arity(self) -> usize { BitField_usize_0_15::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn start_index(self) -> u32 { BitField_u32_15_15::decode(self.bit_field_) }

    #[inline]
    pub unsafe fn op_eq(self, that: Self) -> bool { self.bit_field_ == that.bit_field_ }
}

#[inline]
pub unsafe fn hash_value_CallForwardVarargsParameters_ref(p: CallForwardVarargsParameters) -> usize {
    p.bit_field_ as usize
}

// Defines the arity (parameters plus the target and receiver) and the call
// flags for a JavaScript function call. This is used as a parameter by JSCall,
// JSCallWithArrayLike and JSCallWithSpread operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallParameters {
    pub bit_field_: u32,
    pub frequency_: CallFrequency,
    pub feedback_: FeedbackSource,
}

impl CallParameters {
    // A separate declaration to get around circular declaration dependencies.
    // Checked to equal JSCallNode::kExtraInputCount below.
    pub const kExtraCallInputCount: i32 = 3;

    #[inline]
    pub unsafe fn new(
        arity: usize,
        frequency: CallFrequency,
        feedback: FeedbackSource,
        convert_mode: ConvertReceiverMode,
        speculation_mode: SpeculationMode,
        feedback_relation: CallFeedbackRelation,
    ) -> Self {
        Self {
            bit_field_: BitField_usize_0_26::encode(arity)
                | BitField_CallFeedbackRelation_26_2::encode(feedback_relation)
                | BitField_SpeculationMode_28_2::encode(speculation_mode)
                | BitField_ConvertReceiverMode_30_2::encode(convert_mode),
            frequency_: frequency,
            feedback_: feedback,
        }
    }

    // TODO(jgruber): Consider removing `arity()` and just storing the arity
    // without extra args in CallParameters.
    #[inline]
    pub unsafe fn arity(this: *const Self) -> usize { BitField_usize_0_26::decode((*this).bit_field_) }

    #[inline]
    pub unsafe fn arity_without_implicit_args(this: *const Self) -> i32 {
        (Self::arity(this) as i32).wrapping_sub(Self::kExtraCallInputCount)
    }

    #[inline]
    pub unsafe fn frequency(this: *const Self) -> *const CallFrequency { &raw const (*this).frequency_ }

    #[inline]
    pub unsafe fn convert_mode(this: *const Self) -> ConvertReceiverMode {
        BitField_ConvertReceiverMode_30_2::decode((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }

    #[inline]
    pub unsafe fn speculation_mode(this: *const Self) -> SpeculationMode {
        BitField_SpeculationMode_28_2::decode((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn feedback_relation(this: *const Self) -> CallFeedbackRelation {
        BitField_CallFeedbackRelation_26_2::decode((*this).bit_field_)
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, that: *const Self) -> bool {
        (*this).bit_field_ == (*that).bit_field_
            && CallFrequency::op_eq(&raw const (*this).frequency_, &raw const (*that).frequency_)
            && crate::src::compiler::feedback_source::op_eq((*this).feedback_, (*that).feedback_)
    }
}

#[inline]
pub unsafe fn hash_value_CallParameters_ref(p: *const CallParameters) -> usize {
    let feedback_hash = rt::room!(FeedbackSource_Hash);
    hash_combine_u32_CallFrequency_usize(
        (*p).bit_field_,
        &raw const (*p).frequency_,
        &feedback_hash.call(&raw const (*p).feedback_),
    )
}

// Defines the arity and the ID for a runtime function call. This is used as a
// parameter by JSCallRuntime operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallRuntimeParameters {
    pub id_: Runtime_FunctionId,
    pub arity_: usize,
}

impl CallRuntimeParameters {
    #[inline]
    pub unsafe fn new(id: Runtime_FunctionId, arity: usize) -> Self { Self { id_: id, arity_: arity } }

    #[inline]
    pub unsafe fn id(self) -> Runtime_FunctionId { self.id_ }

    #[inline]
    pub unsafe fn arity(self) -> usize { self.arity_ }
}

// Defines the location of a context slot relative to a specific scope. This is
// used as a parameter by JSLoadContextNoCell and JSStoreContextNoCell operators
// and allows accessing a context-allocated variable without keeping track of
// the scope.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextAccess {
    // For space reasons, we keep this tightly packed, otherwise we could just use
    // a simple int/int/bool POD.
    pub immutable_and_depth_: u32,
    pub index_: u32,
}

impl ContextAccess {
    #[inline]
    pub unsafe fn depth(self) -> usize { BitField_u32_1_31::decode(self.immutable_and_depth_) as usize }

    #[inline]
    pub unsafe fn index(self) -> usize { self.index_ as usize }

    #[inline]
    pub unsafe fn immutable(self) -> bool { BitField_bool_0_1::decode(self.immutable_and_depth_) }
}

// Defines the slot count and ScopeType for a new function or eval context. This
// is used as a parameter by the JSCreateFunctionContext operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateFunctionContextParameters {
    pub scope_info_: ScopeInfoRef,
    pub slot_count_: i32,
    pub scope_type_: ScopeType,
}

impl CreateFunctionContextParameters {
    #[inline]
    pub unsafe fn new(scope_info: ScopeInfoRef, slot_count: i32, scope_type: ScopeType) -> Self {
        Self { scope_info_: scope_info, slot_count_: slot_count, scope_type_: scope_type }
    }

    #[inline]
    pub unsafe fn scope_info(self) -> ScopeInfoRef { self.scope_info_ }

    #[inline]
    pub unsafe fn slot_count(self) -> i32 { self.slot_count_ }

    #[inline]
    pub unsafe fn scope_type(self) -> ScopeType { self.scope_type_ }
}

// Defines parameters for JSDefineNamedOwnProperty operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefineNamedOwnPropertyParameters {
    pub in_literal_: bool,
    pub name_: NameRef,
    pub feedback_: FeedbackSource,
}

impl DefineNamedOwnPropertyParameters {
    #[inline]
    pub unsafe fn new(in_literal: bool, name: NameRef, feedback: FeedbackSource) -> Self {
        Self { in_literal_: in_literal, name_: name, feedback_: feedback }
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }

    #[inline]
    pub unsafe fn in_literal(this: *const Self) -> bool { (*this).in_literal_ }
}

// Defines the feedback, i.e., vector and index, for storing a data property in
// an object literal. This is used as a parameter by JSCreateEmptyLiteralArray
// and JSDefineKeyedOwnPropertyInLiteral operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FeedbackParameter {
    pub feedback_: FeedbackSource,
}

impl FeedbackParameter {
    #[inline]
    pub unsafe fn new(feedback: FeedbackSource) -> Self { Self { feedback_: feedback } }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmbeddedHintParameter {
    pub hint_: variant_monostate_1e5d,
}

impl EmbeddedHintParameter {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { hint_: variant_monostate_1e5d::new_monostate_0_0_0_monostate_0_0(rt::zeroed!(monostate)) }
    }

    #[inline]
    pub unsafe fn new_CompareOperationHint(hint: CompareOperationHint) -> Self {
        Self { hint_: variant_monostate_1e5d::new_a86d(hint) }
    }

    #[inline]
    pub unsafe fn new_BinaryOperationHint(hint: BinaryOperationHint) -> Self {
        Self { hint_: variant_monostate_1e5d::new_a06b(hint) }
    }

    #[inline]
    pub unsafe fn Invalid() -> Self { Self::new() }

    #[inline]
    pub unsafe fn IsInvalid(this: *const Self) -> bool { holds_alternative_monostate_2c3a((*this).hint_) }

    #[inline]
    pub unsafe fn hint(this: *const Self) -> *const variant_monostate_1e5d { &raw const (*this).hint_ }
}

// Defines the property of an object for a named access. This is
// used as a parameter by the JSLoadNamed and JSSetNamedProperty operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NamedAccess {
    pub name_: NameRef,
    pub feedback_: FeedbackSource,
    pub language_mode_: LanguageMode,
}

impl NamedAccess {
    #[inline]
    pub unsafe fn new(language_mode: LanguageMode, name: NameRef, feedback: FeedbackSource) -> Self {
        Self { name_: name, feedback_: feedback, language_mode_: language_mode }
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name_ }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { (*this).language_mode_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateGeneratorObjectParameters {
    pub bytecode_array: Handle_BytecodeArray,
}

impl CreateGeneratorObjectParameters {
    #[inline]
    pub unsafe fn new(bytecode_array: Handle_BytecodeArray) -> Self { Self { bytecode_array } }
}

// Defines the property being loaded from an object by a named load. This is
// used as a parameter by JSLoadGlobal operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoadGlobalParameters {
    pub name_: NameRef,
    pub feedback_: FeedbackSource,
    pub typeof_mode_: TypeofMode,
}

impl LoadGlobalParameters {
    #[inline]
    pub unsafe fn new(name: NameRef, feedback: FeedbackSource, typeof_mode: TypeofMode) -> Self {
        Self { name_: name, feedback_: feedback, typeof_mode_: typeof_mode }
    }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name_ }

    #[inline]
    pub unsafe fn typeof_mode(this: *const Self) -> TypeofMode { (*this).typeof_mode_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

// Defines the property being stored to an object by a named store. This is
// used as a parameter by JSStoreGlobal operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StoreGlobalParameters {
    pub language_mode_: LanguageMode,
    pub name_: NameRef,
    pub feedback_: FeedbackSource,
}

impl StoreGlobalParameters {
    #[inline]
    pub unsafe fn new(language_mode: LanguageMode, feedback: FeedbackSource, name: NameRef) -> Self {
        Self { language_mode_: language_mode, name_: name, feedback_: feedback }
    }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { (*this).language_mode_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }

    #[inline]
    pub unsafe fn name(this: *const Self) -> NameRef { (*this).name_ }
}

// Defines the property of an object for a keyed access. This is used
// as a parameter by the JSLoadProperty and JSSetKeyedProperty
// operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyAccess {
    pub feedback_: FeedbackSource,
    pub language_mode_: LanguageMode,
}

impl PropertyAccess {
    #[inline]
    pub unsafe fn new(language_mode: LanguageMode, feedback: FeedbackSource) -> Self {
        Self { feedback_: feedback, language_mode_: language_mode }
    }

    #[inline]
    pub unsafe fn language_mode(this: *const Self) -> LanguageMode { (*this).language_mode_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

// Defines shared information for the array that should be created. This is
// used as parameter by JSCreateArray operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayParameters {
    pub arity_: usize,
    pub site_: OptionalAllocationSiteRef,
    pub feedback_: FeedbackSource,
}

impl CreateArrayParameters {
    #[inline]
    pub unsafe fn new(arity: usize, site: OptionalAllocationSiteRef, feedback: FeedbackSource) -> Self {
        Self { arity_: arity, site_: site, feedback_: feedback }
    }

    #[inline]
    pub unsafe fn arity(this: *const Self) -> usize { (*this).arity_ }

    #[inline]
    pub unsafe fn site(this: *const Self) -> OptionalAllocationSiteRef { (*this).site_ }

    #[inline]
    pub unsafe fn call_feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

// Defines shared information for the array iterator that should be created.
// This is used as parameter by JSCreateArrayIterator operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateArrayIteratorParameters {
    pub kind_: IterationKind,
}

impl CreateArrayIteratorParameters {
    #[inline]
    pub unsafe fn new(kind: IterationKind) -> Self { Self { kind_: kind } }

    #[inline]
    pub unsafe fn kind(self) -> IterationKind { self.kind_ }
}

// Defines shared information for the array iterator that should be created.
// This is used as parameter by JSCreateCollectionIterator operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateCollectionIteratorParameters {
    pub collection_kind_: CollectionKind,
    pub iteration_kind_: IterationKind,
}

impl CreateCollectionIteratorParameters {
    #[inline]
    pub unsafe fn new(collection_kind: CollectionKind, iteration_kind: IterationKind) -> Self {
        let this = Self { collection_kind_: collection_kind, iteration_kind_: iteration_kind };
        rt::check!(
            !(collection_kind == collection_kind::kSet && iteration_kind == iteration_kind::kKeys),
            V8_Fatal,
            c"!(collection_kind == CollectionKind::kSet && iteration_kind == IterationKind::kKeys)"
        );
        this
    }

    #[inline]
    pub unsafe fn collection_kind(self) -> CollectionKind { self.collection_kind_ }

    #[inline]
    pub unsafe fn iteration_kind(self) -> IterationKind { self.iteration_kind_ }
}

// Defines shared information for the bound function that should be created.
// This is used as parameter by JSCreateBoundFunction operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateBoundFunctionParameters {
    pub arity_: usize,
    pub map_: MapRef,
}

impl CreateBoundFunctionParameters {
    #[inline]
    pub unsafe fn new(arity: usize, map: MapRef) -> Self { Self { arity_: arity, map_: map } }

    #[inline]
    pub unsafe fn arity(self) -> usize { self.arity_ }

    #[inline]
    pub unsafe fn map(self) -> MapRef { self.map_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetTemplateObjectParameters {
    pub description_: TemplateObjectDescriptionRef,
    pub shared_: SharedFunctionInfoRef,
    pub feedback_: FeedbackSource,
}

impl GetTemplateObjectParameters {
    #[inline]
    pub unsafe fn new(
        description: TemplateObjectDescriptionRef,
        shared: SharedFunctionInfoRef,
        feedback: FeedbackSource,
    ) -> Self {
        Self { description_: description, shared_: shared, feedback_: feedback }
    }

    #[inline]
    pub unsafe fn description(this: *const Self) -> TemplateObjectDescriptionRef { (*this).description_ }

    #[inline]
    pub unsafe fn shared(this: *const Self) -> SharedFunctionInfoRef { (*this).shared_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }
}

// Defines shared information for the literal that should be created. This is
// used as parameter by JSCreateLiteralArray, JSCreateLiteralObject and
// JSCreateLiteralRegExp operators.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateLiteralParameters {
    pub constant_: HeapObjectRef,
    pub feedback_: FeedbackSource,
    pub length_: i32,
    pub flags_: i32,
}

impl CreateLiteralParameters {
    #[inline]
    pub unsafe fn new(constant: HeapObjectRef, feedback: FeedbackSource, length: i32, flags: i32) -> Self {
        Self { constant_: constant, feedback_: feedback, length_: length, flags_: flags }
    }

    #[inline]
    pub unsafe fn constant(this: *const Self) -> HeapObjectRef { (*this).constant_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }

    #[inline]
    pub unsafe fn length(this: *const Self) -> i32 { (*this).length_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags_ }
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
    pub feedback_: FeedbackSource,
    pub flags_: i32,
}

impl CloneObjectParameters {
    #[inline]
    pub unsafe fn new(feedback: FeedbackSource, flags: i32) -> Self { Self { feedback_: feedback, flags_: flags } }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags_ }
}

// Defines the shared information for the iterator symbol thats loaded and
// called. This is used as a parameter by JSGetIterator operator.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetIteratorParameters {
    pub load_feedback_: FeedbackSource,
    pub call_feedback_: FeedbackSource,
}

impl GetIteratorParameters {
    #[inline]
    pub unsafe fn new(load_feedback: FeedbackSource, call_feedback: FeedbackSource) -> Self {
        Self { load_feedback_: load_feedback, call_feedback_: call_feedback }
    }

    #[inline]
    pub unsafe fn loadFeedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).load_feedback_ }

    #[inline]
    pub unsafe fn callFeedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).call_feedback_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfNextParameters {
    pub call_feedback_: FeedbackSource,
}

impl ForOfNextParameters {
    #[inline]
    pub unsafe fn new(call_feedback: FeedbackSource) -> Self { Self { call_feedback_: call_feedback } }

    #[inline]
    pub unsafe fn callFeedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).call_feedback_ }
}

// Distinguishes explicit ToObject conversions (e.g. Object(x), where a boxed
// primitive wrapper can escape and acquire own properties) from implicit
// Bytecode::kToObject conversions emitted for for..in / with statements.
pub type ToObjectMode = u8;
pub mod to_object_mode {
    pub const kExplicit: u8 = 0;
    pub const kForInOrWith: u8 = 1;
}

pub type ForInMode = u8;
pub mod for_in_mode {
    pub const kUseEnumCacheKeysAndIndices: u8 = 0;
    pub const kUseEnumCacheKeys: u8 = 1;
    pub const kGeneric: u8 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInParameters {
    pub feedback_: FeedbackSource,
    pub mode_: ForInMode,
}

impl ForInParameters {
    #[inline]
    pub unsafe fn new(feedback: FeedbackSource, mode: ForInMode) -> Self { Self { feedback_: feedback, mode_: mode } }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }

    #[inline]
    pub unsafe fn mode(this: *const Self) -> ForInMode { (*this).mode_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmCallParameters {
    pub native_module_: *mut NativeModule,
    pub function_index_: i32,
    pub shared_fct_info_: SharedFunctionInfoRef,
    pub feedback_: FeedbackSource,
    pub internal_function_: Handle_WasmInternalFunction,
}

impl JSWasmCallParameters {
    #[inline]
    pub unsafe fn native_module(this: *const Self) -> *mut NativeModule { (*this).native_module_ }

    #[inline]
    pub unsafe fn function_index(this: *const Self) -> i32 { (*this).function_index_ }

    #[inline]
    pub unsafe fn shared_fct_info(this: *const Self) -> SharedFunctionInfoRef { (*this).shared_fct_info_ }

    #[inline]
    pub unsafe fn feedback(this: *const Self) -> *const FeedbackSource { &raw const (*this).feedback_ }

    #[inline]
    pub unsafe fn internal_function(this: *const Self) -> Handle_WasmInternalFunction { (*this).internal_function_ }
}

// Interface for building JavaScript-level operators, e.g. directly from the
// AST. Most operators have no parameters, thus can be globally shared for all
// graphs.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSOperatorBuilder {
    pub cache_: *const JSOperatorGlobalCache,
    pub zone_: *mut Zone,
}

impl JSOperatorBuilder {
    #[inline]
    pub unsafe fn ToObject(this: *mut Self) -> *const Operator {
        Self::ToObject_ToObjectMode(this, to_object_mode::kExplicit)
    }

    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSNodeWrapperBase {
    pub base: NodeWrapper,
}

impl JSNodeWrapperBase {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: NodeWrapper::new(node) } }

    // Valid iff this node has a context input.
    #[inline]
    pub unsafe fn context(self) -> TNode_Object {
        // Could be a Context or NoContextConstant.
        TNode_Object::UncheckedCast(NodeProperties::GetContextInput(self.base.node()))
    }

    // Valid iff this node has exactly one effect input.
    #[inline]
    pub unsafe fn effect(self) -> Effect { Effect::new(NodeProperties::GetEffectInput(self.base.node(), 0)) }

    // Valid iff this node has exactly one control input.
    #[inline]
    pub unsafe fn control(self) -> Control { Control::new(NodeProperties::GetControlInput(self.base.node(), 0)) }

    // Valid iff this node has a frame state input.
    #[inline]
    pub unsafe fn frame_state(self) -> FrameState {
        FrameState::new(NodeProperties::GetFrameStateInput(self.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSBinaryOpNode {
    pub base: JSNodeWrapperBase,
}

impl JSBinaryOpNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const FeedbackParameter { FeedbackParameterOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 2 }

    #[inline]
    pub unsafe fn LeftIndex() -> i32 { 0 }

    #[inline]
    pub unsafe fn RightIndex() -> i32 { 1 }

    #[inline]
    pub unsafe fn left(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 0))
    }

    #[inline]
    pub unsafe fn right(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGetIteratorNode {
    pub base: JSNodeWrapperBase,
}

impl JSGetIteratorNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const GetIteratorParameters {
        GetIteratorParametersOf(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn feedback_vector(self) -> TNode_HeapObject {
        TNode_HeapObject::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn receiver(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForOfNextNode {
    pub base: JSNodeWrapperBase,
}

impl JSForOfNextNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const ForOfNextParameters {
        ForOfNextParametersOf(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCloneObjectNode {
    pub base: JSNodeWrapperBase,
}

impl JSCloneObjectNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const CloneObjectParameters {
        CloneObjectParametersOf(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSGetTemplateObjectNode {
    pub base: JSNodeWrapperBase,
}

impl JSGetTemplateObjectNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const GetTemplateObjectParameters {
        GetTemplateObjectParametersOf(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateLiteralOpNode {
    pub base: JSNodeWrapperBase,
}

impl JSCreateLiteralOpNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const CreateLiteralParameters {
        CreateLiteralParametersOf(Node::op(self.base.base.node()))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHasPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSHasPropertyNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const PropertyAccess { PropertyAccessOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 2 }

    #[inline]
    pub unsafe fn key(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSLoadPropertyNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const PropertyAccess { PropertyAccessOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 2 }

    #[inline]
    pub unsafe fn key(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetKeyedPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSSetKeyedPropertyNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const PropertyAccess { PropertyAccessOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 3 }

    #[inline]
    pub unsafe fn key(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineKeyedOwnPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSDefineKeyedOwnPropertyNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const PropertyAccess { PropertyAccessOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 4 }

    #[inline]
    pub unsafe fn key(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallOrConstructNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSCallOrConstructNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallOrConstructNode {
    pub vptr: *const rt::Table,
    pub base: JSNodeWrapperBase,
}

pub static JSCallOrConstructNode_VTABLE: rt::Const<(rt::VTable<JSCallOrConstructNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallOrConstructNode_vtable { ArgumentCount: |p0| rt::pure_virtual() },
    },));

impl JSCallOrConstructNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        Self {
            vptr: &raw const JSCallOrConstructNode_VTABLE.0.0.slots as *const rt::Table,
            base: JSNodeWrapperBase::new(node),
        }
    }

    #[inline]
    pub unsafe fn ReceiverOrNewTargetIndex() -> i32 { 1 }

    #[inline]
    pub unsafe fn TargetIndex() -> i32 { 0 }

    // Besides actual arguments, JSCall nodes (and variants) also take the
    // following. Note that we rely on the fact that all variants (JSCall,
    // JSCallWithArrayLike, JSCallWithSpread, JSConstruct,
    // JSConstructWithArrayLike, JSConstructWithSpread, JSWasmCall) have the same
    // underlying node layout.
    pub const kTargetInputCount: i32 = 1;

    pub const kReceiverOrNewTargetInputCount: i32 = 1;

    pub const kFeedbackVectorInputCount: i32 = 1;

    pub const kExtraInputCount: i32 =
        Self::kTargetInputCount + Self::kReceiverOrNewTargetInputCount + Self::kFeedbackVectorInputCount;

    // This is the arity fed into Call/ConstructArguments.
    #[inline]
    pub unsafe fn ArityForArgc(parameters: i32) -> i32 { parameters.wrapping_add(Self::kExtraInputCount) }

    #[inline]
    pub unsafe fn FirstArgumentIndex() -> i32 { Self::ReceiverOrNewTargetIndex().wrapping_add(1) }

    #[inline]
    pub unsafe fn ArgumentIndex(i: i32) -> i32 { Self::FirstArgumentIndex().wrapping_add(i) }

    #[inline]
    pub unsafe fn Argument(this: *const Self, i: i32) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.node(), Self::ArgumentIndex(i)))
    }

    #[inline]
    pub unsafe fn LastArgumentIndex(this: *const Self) -> i32 {
        Self::ArgumentIndex(
            ((**(this as *const *const JSCallOrConstructNode_vtable)).ArgumentCount)(this).wrapping_sub(1),
        )
    }

    #[inline]
    pub unsafe fn LastArgument(this: *const Self) -> TNode_Object {
        Self::Argument(
            this,
            ((**(this as *const *const JSCallOrConstructNode_vtable)).ArgumentCount)(this).wrapping_sub(1),
        )
    }

    #[inline]
    pub unsafe fn ArgumentOr(this: *const Self, i: i32, default_value: TNode_Object) -> TNode_Object {
        if i < ((**(this as *const *const JSCallOrConstructNode_vtable)).ArgumentCount)(this) {
            Self::Argument(this, i)
        } else {
            default_value
        }
    }

    #[inline]
    pub unsafe fn ArgumentOrUndefined(this: *const Self, i: i32, jsgraph: *mut JSGraph) -> TNode_Object {
        Self::ArgumentOr(this, i, TNode_Object::new_Oddball(UndefinedConstant(jsgraph)))
    }

    #[inline]
    pub unsafe fn FeedbackVectorIndexForArgc(argc: i32) -> i32 {
        Self::ArgumentIndex(argc.wrapping_sub(1)).wrapping_add(1)
    }

    #[inline]
    pub unsafe fn FeedbackVectorIndex(this: *const Self) -> i32 {
        Self::FeedbackVectorIndexForArgc(((**(this as *const *const JSCallOrConstructNode_vtable)).ArgumentCount)(this))
    }

    #[inline]
    pub unsafe fn feedback_vector(this: *const Self) -> TNode_HeapObject {
        TNode_HeapObject::UncheckedCast(NodeProperties::GetValueInput(
            (*this).base.base.node(),
            Self::FeedbackVectorIndex(this),
        ))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithSpreadNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSCallWithSpreadNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithSpreadNode {
    pub base: JSCallOrConstructNode,
}

pub static JSCallWithSpreadNode_VTABLE: rt::Const<(rt::VTable<JSCallWithSpreadNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallWithSpreadNode_vtable { ArgumentCount: JSCallWithSpreadNode::ArgumentCount },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSCallNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallNode {
    pub base: JSCallOrConstructNode,
}

pub static JSCallNode_VTABLE: rt::Const<(rt::VTable<JSCallNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSCallNode_vtable { ArgumentCount: JSCallNode::ArgumentCount },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithArrayLikeOrSpreadNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSCallWithArrayLikeOrSpreadNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithArrayLikeOrSpreadNode {
    pub base: JSCallOrConstructNode,
}

pub static JSCallWithArrayLikeOrSpreadNode_VTABLE: rt::Const<(rt::VTable<JSCallWithArrayLikeOrSpreadNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallWithArrayLikeOrSpreadNode_vtable { ArgumentCount: JSCallWithArrayLikeOrSpreadNode::ArgumentCount },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithArrayLikeNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSCallWithArrayLikeNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCallWithArrayLikeNode {
    pub base: JSCallOrConstructNode,
}

pub static JSCallWithArrayLikeNode_VTABLE: rt::Const<(rt::VTable<JSCallWithArrayLikeNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSCallWithArrayLikeNode_vtable { ArgumentCount: JSCallWithArrayLikeNode::ArgumentCount },
    },));

impl JSCallWithSpreadNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSCallWithSpreadNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JSCallNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSCallNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JSCallWithArrayLikeOrSpreadNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSCallWithArrayLikeOrSpreadNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JSCallWithArrayLikeNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSCallWithArrayLikeNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JSCallWithSpreadNode {
    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const CallParameters {
        CallParametersOf(Node::op((*this).base.base.base.node()))
    }
}

impl JSCallNode {
    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const CallParameters {
        CallParametersOf(Node::op((*this).base.base.base.node()))
    }
}

impl JSCallWithArrayLikeOrSpreadNode {
    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const CallParameters {
        CallParametersOf(Node::op((*this).base.base.base.node()))
    }
}

impl JSCallWithArrayLikeNode {
    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const CallParameters {
        CallParametersOf(Node::op((*this).base.base.base.node()))
    }
}

impl JSCallWithSpreadNode {
    #[inline]
    pub unsafe fn target(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 0))
    }
}

impl JSCallNode {
    #[inline]
    pub unsafe fn ReceiverIndex() -> i32 { 1 }

    #[inline]
    pub unsafe fn TargetIndex() -> i32 { 0 }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 0))
    }
}

impl JSCallWithArrayLikeNode {
    #[inline]
    pub unsafe fn TargetIndex() -> i32 { 0 }

    #[inline]
    pub unsafe fn receiver(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 0))
    }
}

impl JSCallWithSpreadNode {
    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        CallParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

impl JSCallNode {
    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        CallParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

impl JSCallWithArrayLikeOrSpreadNode {
    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        CallParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

impl JSCallWithArrayLikeNode {
    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        CallParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmCallNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSWasmCallNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSWasmCallNode {
    pub base: JSCallOrConstructNode,
}

pub static JSWasmCallNode_VTABLE: rt::Const<(rt::VTable<JSWasmCallNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSWasmCallNode_vtable { ArgumentCount: JSWasmCallNode::ArgumentCount },
},));

impl JSWasmCallNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSWasmCallNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const JSWasmCallParameters {
        OpParameter_JSWasmCallParameters(Node::op((*this).base.base.base.node()))
    }

    #[inline]
    pub unsafe fn ReceiverIndex() -> i32 { 1 }

    #[inline]
    pub unsafe fn TargetIndex() -> i32 { 0 }

    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter
        // count, thus adding/removing inputs will not affect it.
        JSWasmCallParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructForwardAllArgsNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSConstructForwardAllArgsNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructForwardAllArgsNode {
    pub base: JSCallOrConstructNode,
}

pub static JSConstructForwardAllArgsNode_VTABLE: rt::Const<(rt::VTable<JSConstructForwardAllArgsNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSConstructForwardAllArgsNode_vtable { ArgumentCount: JSConstructForwardAllArgsNode::ArgumentCount },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSConstructNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructNode {
    pub base: JSCallOrConstructNode,
}

pub static JSConstructNode_VTABLE: rt::Const<(rt::VTable<JSConstructNode_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSConstructNode_vtable { ArgumentCount: JSConstructNode::ArgumentCount },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructWithArrayLikeNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSConstructWithArrayLikeNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructWithArrayLikeNode {
    pub base: JSCallOrConstructNode,
}

pub static JSConstructWithArrayLikeNode_VTABLE: rt::Const<(rt::VTable<JSConstructWithArrayLikeNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSConstructWithArrayLikeNode_vtable { ArgumentCount: JSConstructWithArrayLikeNode::ArgumentCount },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructWithSpreadNode_vtable {
    pub ArgumentCount: unsafe fn(*const JSConstructWithSpreadNode) -> i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSConstructWithSpreadNode {
    pub base: JSCallOrConstructNode,
}

pub static JSConstructWithSpreadNode_VTABLE: rt::Const<(rt::VTable<JSConstructWithSpreadNode_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: JSConstructWithSpreadNode_vtable { ArgumentCount: JSConstructWithSpreadNode::ArgumentCount },
    },));

impl JSConstructForwardAllArgsNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSConstructForwardAllArgsNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JSConstructNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSConstructNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JSConstructWithArrayLikeNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSConstructWithArrayLikeNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JSConstructWithSpreadNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self {
        let mut this = Self { base: JSCallOrConstructNode::new(node) };
        this.base.vptr = &raw const JSConstructWithSpreadNode_VTABLE.0.0.slots as *const rt::Table;
        this
    }
}

impl JSConstructForwardAllArgsNode {
    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const ConstructParameters {
        ConstructParametersOf(Node::op((*this).base.base.base.node()))
    }
}

impl JSConstructNode {
    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const ConstructParameters {
        ConstructParametersOf(Node::op((*this).base.base.base.node()))
    }
}

impl JSConstructWithArrayLikeNode {
    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const ConstructParameters {
        ConstructParametersOf(Node::op((*this).base.base.base.node()))
    }
}

impl JSConstructWithSpreadNode {
    #[inline]
    pub unsafe fn Parameters(this: *const Self) -> *const ConstructParameters {
        ConstructParametersOf(Node::op((*this).base.base.base.node()))
    }
}

impl JSConstructNode {
    #[inline]
    pub unsafe fn NewTargetIndex() -> i32 { 1 }

    #[inline]
    pub unsafe fn TargetIndex() -> i32 { 0 }

    #[inline]
    pub unsafe fn new_target(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn target(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 0))
    }
}

impl JSConstructWithArrayLikeNode {
    #[inline]
    pub unsafe fn target(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 0))
    }
}

impl JSConstructWithSpreadNode {
    #[inline]
    pub unsafe fn target(this: *const Self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput((*this).base.base.base.node(), 0))
    }
}

impl JSConstructForwardAllArgsNode {
    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        ConstructParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

impl JSConstructNode {
    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        ConstructParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

impl JSConstructWithArrayLikeNode {
    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        ConstructParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

impl JSConstructWithSpreadNode {
    #[inline]
    pub unsafe fn ArgumentCount(this: *const Self) -> i32 {
        // Note: The count reported by this function depends only on the parameter,
        // thus adding/removing inputs will not affect it.
        ConstructParameters::arity_without_implicit_args(Self::Parameters(this))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadNamedNode {
    pub base: JSNodeWrapperBase,
}

impl JSLoadNamedNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const NamedAccess { NamedAccessOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 1 }

    #[inline]
    pub unsafe fn object(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadNamedFromSuperNode {
    pub base: JSNodeWrapperBase,
}

impl JSLoadNamedFromSuperNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const NamedAccess { NamedAccessOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn HomeObjectIndex() -> i32 { 1 }

    #[inline]
    pub unsafe fn home_object(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSSetNamedPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSSetNamedPropertyNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const NamedAccess { NamedAccessOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 2 }

    #[inline]
    pub unsafe fn value(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineNamedOwnPropertyNode {
    pub base: JSNodeWrapperBase,
}

impl JSDefineNamedOwnPropertyNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const DefineNamedOwnPropertyParameters {
        DefineNamedOwnPropertyParametersOf(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 2 }

    #[inline]
    pub unsafe fn value(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStoreGlobalNode {
    pub base: JSNodeWrapperBase,
}

impl JSStoreGlobalNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const StoreGlobalParameters {
        StoreGlobalParametersOf(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 1 }

    #[inline]
    pub unsafe fn value(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSLoadGlobalNode {
    pub base: JSNodeWrapperBase,
}

impl JSLoadGlobalNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const LoadGlobalParameters {
        LoadGlobalParametersOf(Node::op(self.base.base.node()))
    }

    #[inline]
    pub unsafe fn FeedbackVectorIndex() -> i32 { 0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateEmptyLiteralArrayNode {
    pub base: JSNodeWrapperBase,
}

impl JSCreateEmptyLiteralArrayNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const FeedbackParameter { FeedbackParameterOf(Node::op(self.base.base.node())) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSDefineKeyedOwnPropertyInLiteralNode {
    pub base: JSNodeWrapperBase,
}

impl JSDefineKeyedOwnPropertyInLiteralNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const FeedbackParameter { FeedbackParameterOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn flags(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 3))
    }

    #[inline]
    pub unsafe fn name(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSStoreInArrayLiteralNode {
    pub base: JSNodeWrapperBase,
}

impl JSStoreInArrayLiteralNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const FeedbackParameter { FeedbackParameterOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn index(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn value(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 2))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSCreateClosureNode {
    pub base: JSNodeWrapperBase,
}

impl JSCreateClosureNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn shared_info(self) -> SharedFunctionInfoRef { SharedFunctionInfoOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn feedback_cell(self) -> TNode_FeedbackCell {
        TNode_FeedbackCell::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForInPrepareNode {
    pub base: JSNodeWrapperBase,
}

impl JSForInPrepareNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const ForInParameters { ForInParametersOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn enumerator(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSForInNextNode {
    pub base: JSNodeWrapperBase,
}

impl JSForInNextNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn Parameters(self) -> *const ForInParameters { ForInParametersOf(Node::op(self.base.base.node())) }

    #[inline]
    pub unsafe fn cache_array(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn cache_type(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 2))
    }

    #[inline]
    pub unsafe fn index(self) -> TNode_Smi {
        TNode_Smi::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 3))
    }

    #[inline]
    pub unsafe fn receiver(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 0))
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSFindNonDefaultConstructorOrConstructNode {
    pub base: JSNodeWrapperBase,
}

impl JSFindNonDefaultConstructorOrConstructNode {
    #[inline]
    pub unsafe fn new(node: *mut Node) -> Self { Self { base: JSNodeWrapperBase::new(node) } }

    #[inline]
    pub unsafe fn new_target(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 1))
    }

    #[inline]
    pub unsafe fn this_function(self) -> TNode_Object {
        TNode_Object::UncheckedCast(NodeProperties::GetValueInput(self.base.base.node(), 0))
    }
}
