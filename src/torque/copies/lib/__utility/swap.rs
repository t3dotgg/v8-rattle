//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::lib::__memory::shared_count::__shared_weak_count;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__optional::optional::optional_const_Type_ptr;
use crate::src::torque::copies::lib::__utility::pair::{
    pair_GenericCallable_ptr_string, pair_SourcePosition_SourcePosition, pair_TorqueMacro_ptr_SourceId,
    pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__vector::vector::vector_Declaration_ptr;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::cpp_builder::Function_Parameter;
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::implementation_visitor::{Binding_LocalLabel, Binding_LocalValue, LocationReference};
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::{Stack_const_Type_ptr, TorqueMessage};

#[inline]
pub unsafe fn swap_JsonObject_ptr_ptr(__x: *mut *mut *const JsonObject, __y: *mut *mut *const JsonObject) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_AggregateType_ptr_ptr(__x: *mut *mut *const AggregateType, __y: *mut *mut *const AggregateType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_AggregateType_ptr(__x: *mut *const AggregateType, __y: *mut *const AggregateType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BuiltinPointerType_ptr_ptr(
    __x: *mut *mut *const BuiltinPointerType,
    __y: *mut *mut *const BuiltinPointerType,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ClassType_ptr_ptr(__x: *mut *mut *const ClassType, __y: *mut *mut *const ClassType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ExternMacro_ptr_ptr(__x: *mut *mut *const ExternMacro, __y: *mut *mut *const ExternMacro) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_ExternMacro_ptr(__x: *mut *const ExternMacro, __y: *mut *const ExternMacro) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Item_ptr_ptr(__x: *mut *mut *const Item, __y: *mut *mut *const Item) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_Item_ptr(__x: *mut *const Item, __y: *mut *const Item) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_const_LocationReference_ptr(__x: *mut *const LocationReference, __y: *mut *const LocationReference) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Type_ptr_ptr(__x: *mut *mut *const Type, __y: *mut *mut *const Type) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap___shared_weak_count_ptr(__x: *mut *mut __shared_weak_count, __y: *mut *mut __shared_weak_count) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_optional_const_Type_ptr_ptr(
    __x: *mut *mut optional_const_Type_ptr,
    __y: *mut *mut optional_const_Type_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_string_string_ptr(__x: *mut *mut pair_string_string, __y: *mut *mut pair_string_string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_pair_string_JsonValue_ptr(
    __x: *mut *mut pair_string_JsonValue,
    __y: *mut *mut pair_string_JsonValue,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_efad(
    __x: *mut *mut pair_GenericCallable_ptr_string,
    __y: *mut *mut pair_GenericCallable_ptr_string,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ad13(
    __x: *mut *mut pair_SourcePosition_SourcePosition,
    __y: *mut *mut pair_SourcePosition_SourcePosition,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_a635(__x: *mut *mut pair_TorqueMacro_ptr_SourceId, __y: *mut *mut pair_TorqueMacro_ptr_SourceId) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_string_ptr_ptr(__x: *mut *mut *mut string, __y: *mut *mut *mut string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_string_ptr(__x: *mut *mut string, __y: *mut *mut string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_InstanceTypeTree_ptr(
    __x: *mut *mut unique_ptr_InstanceTypeTree,
    __y: *mut *mut unique_ptr_InstanceTypeTree,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_AggregateType_ptr(
    __x: *mut *mut unique_ptr_AggregateType,
    __y: *mut *mut unique_ptr_AggregateType,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_AstNode_ptr(__x: *mut *mut unique_ptr_AstNode, __y: *mut *mut unique_ptr_AstNode) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_0362(__x: *mut *mut unique_ptr_Binding_LocalLabel, __y: *mut *mut unique_ptr_Binding_LocalLabel) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_4d05(__x: *mut *mut unique_ptr_Binding_LocalValue, __y: *mut *mut unique_ptr_Binding_LocalValue) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_fd57(__x: *mut *mut unique_ptr_BitFieldStructType, __y: *mut *mut unique_ptr_BitFieldStructType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Declarable_ptr(
    __x: *mut *mut unique_ptr_Declarable,
    __y: *mut *mut unique_ptr_Declarable,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Namespace_ptr(__x: *mut *mut unique_ptr_Namespace, __y: *mut *mut unique_ptr_Namespace) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Rule_ptr(__x: *mut *mut unique_ptr_Rule, __y: *mut *mut unique_ptr_Rule) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Symbol_ptr(__x: *mut *mut unique_ptr_Symbol, __y: *mut *mut unique_ptr_Symbol) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_unique_ptr_Type_ptr(__x: *mut *mut unique_ptr_Type, __y: *mut *mut unique_ptr_Type) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_string_ptr(__x: *mut *mut vector_string, __y: *mut *mut vector_string) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_vector_Declaration_ptr_ptr(
    __x: *mut *mut vector_Declaration_ptr,
    __y: *mut *mut vector_Declaration_ptr,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_usize_ptr(__x: *mut *mut usize, __y: *mut *mut usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_usize(__x: *mut usize, __y: *mut usize) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Annotation_ptr(__x: *mut *mut Annotation, __y: *mut *mut Annotation) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Binding_LocalLabel_ptr_ptr(
    __x: *mut *mut *mut Binding_LocalLabel,
    __y: *mut *mut *mut Binding_LocalLabel,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Binding_LocalLabel_ptr(__x: *mut *mut Binding_LocalLabel, __y: *mut *mut Binding_LocalLabel) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Binding_LocalValue_ptr(__x: *mut *mut Binding_LocalValue, __y: *mut *mut Binding_LocalValue) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BitField_ptr(__x: *mut *mut BitField, __y: *mut *mut BitField) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_BitFieldDeclaration_ptr(__x: *mut *mut BitFieldDeclaration, __y: *mut *mut BitFieldDeclaration) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Block_ptr_ptr_ptr(__x: *mut *mut *mut *mut Block, __y: *mut *mut *mut *mut Block) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Block_ptr_ptr(__x: *mut *mut *mut Block, __y: *mut *mut *mut Block) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Block_ptr(__x: *mut *mut Block, __y: *mut *mut Block) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Builtin_ptr_ptr(__x: *mut *mut *mut Builtin, __y: *mut *mut *mut Builtin) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ClassFieldExpression_ptr(__x: *mut *mut ClassFieldExpression, __y: *mut *mut ClassFieldExpression) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ConditionalAnnotation_ptr(
    __x: *mut *mut ConditionalAnnotation,
    __y: *mut *mut ConditionalAnnotation,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Declarable_ptr_ptr(__x: *mut *mut *mut Declarable, __y: *mut *mut *mut Declarable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Declaration_ptr_ptr(__x: *mut *mut *mut Declaration, __y: *mut *mut *mut Declaration) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_DefinitionLocation_ptr(__x: *mut *mut DefinitionLocation, __y: *mut *mut DefinitionLocation) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EnumDescription_ptr(__x: *mut *mut EnumDescription, __y: *mut *mut EnumDescription) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Entry_ptr(__x: *mut *mut EnumDescription_Entry, __y: *mut *mut EnumDescription_Entry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_EnumEntry_ptr(__x: *mut *mut EnumEntry, __y: *mut *mut EnumEntry) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Expression_ptr_ptr(__x: *mut *mut *mut Expression, __y: *mut *mut *mut Expression) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Field_ptr(__x: *mut *mut Field, __y: *mut *mut Field) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_GenericCallable_ptr_ptr(__x: *mut *mut *mut GenericCallable, __y: *mut *mut *mut GenericCallable) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_GenericParameter_ptr(__x: *mut *mut GenericParameter, __y: *mut *mut GenericParameter) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_GenericType_ptr_ptr(__x: *mut *mut *mut GenericType, __y: *mut *mut *mut GenericType) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_KytheInlineMetadata_ptr(
    __x: *mut *mut GlobalContext_KytheInlineMetadata,
    __y: *mut *mut GlobalContext_KytheInlineMetadata,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Identifier_ptr_ptr(__x: *mut *mut *mut Identifier, __y: *mut *mut *mut Identifier) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Instruction_ptr(__x: *mut *mut Instruction, __y: *mut *mut Instruction) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Item_ptr(__x: *mut *mut Item, __y: *mut *mut Item) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LabelAndTypes_ptr(__x: *mut *mut LabelAndTypes, __y: *mut *mut LabelAndTypes) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_LabelDeclaration_ptr(__x: *mut *mut LabelDeclaration, __y: *mut *mut LabelDeclaration) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Macro_ptr_ptr(__x: *mut *mut *mut Macro, __y: *mut *mut *mut Macro) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_MatchedInput_ptr(__x: *mut *mut MatchedInput, __y: *mut *mut MatchedInput) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Method_ptr_ptr(__x: *mut *mut *mut Method, __y: *mut *mut *mut Method) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NameAndExpression_ptr(__x: *mut *mut NameAndExpression, __y: *mut *mut NameAndExpression) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_NameAndTypeExpression_ptr(
    __x: *mut *mut NameAndTypeExpression,
    __y: *mut *mut NameAndTypeExpression,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Namespace_ptr_ptr(__x: *mut *mut *mut Namespace, __y: *mut *mut *mut Namespace) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ObjectSlotKind_ptr(__x: *mut *mut ObjectSlotKind, __y: *mut *mut ObjectSlotKind) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ObjectSlotKind(__x: *mut ObjectSlotKind, __y: *mut ObjectSlotKind) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_ParseResult_ptr(__x: *mut *mut ParseResult, __y: *mut *mut ParseResult) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_RuntimeFunction_ptr_ptr(__x: *mut *mut *mut RuntimeFunction, __y: *mut *mut *mut RuntimeFunction) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Signature_ptr(__x: *mut *mut Signature, __y: *mut *mut Signature) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SourceId_ptr(__x: *mut *mut SourceId, __y: *mut *mut SourceId) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_SourcePosition_ptr(__x: *mut *mut SourcePosition, __y: *mut *mut SourcePosition) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Stack_const_Type_ptr(__x: *mut Stack_const_Type_ptr, __y: *mut Stack_const_Type_ptr) {
    let mut t = Stack_const_Type_ptr::new_Stack_const_Type_ptr_ref(__x);
    let ___t = rt::guard(&raw mut t);
    Stack_const_Type_ptr::torque_op_assign_Stack_const_Type_ptr_ref_f0075(__x, __y);
    Stack_const_Type_ptr::torque_op_assign_Stack_const_Type_ptr_ref_f0075(__y, &raw mut t);
}

#[inline]
pub unsafe fn swap_Statement_ptr_ptr(__x: *mut *mut *mut Statement, __y: *mut *mut *mut Statement) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_StructFieldExpression_ptr(
    __x: *mut *mut StructFieldExpression,
    __y: *mut *mut StructFieldExpression,
) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Symbol_ptr_ptr(__x: *mut *mut *mut Symbol, __y: *mut *mut *mut Symbol) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TorqueMessage_ptr(__x: *mut *mut TorqueMessage, __y: *mut *mut TorqueMessage) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TryHandler_ptr_ptr(__x: *mut *mut *mut TryHandler, __y: *mut *mut *mut TryHandler) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TypeAlias_ptr_ptr(__x: *mut *mut *mut TypeAlias, __y: *mut *mut *mut TypeAlias) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TypeChecker_ptr(__x: *mut *mut TypeChecker, __y: *mut *mut TypeChecker) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TypeConstraint_ptr(__x: *mut *mut TypeConstraint, __y: *mut *mut TypeConstraint) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TypeExpression_ptr_ptr(__x: *mut *mut *mut TypeExpression, __y: *mut *mut *mut TypeExpression) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_TypeswitchCase_ptr(__x: *mut *mut TypeswitchCase, __y: *mut *mut TypeswitchCase) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Value_ptr_ptr(__x: *mut *mut *mut Value, __y: *mut *mut *mut Value) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_VisitResult_ptr(__x: *mut *mut VisitResult, __y: *mut *mut VisitResult) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_Parameter_ptr(__x: *mut *mut Function_Parameter, __y: *mut *mut Function_Parameter) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}

#[inline]
pub unsafe fn swap_JsonValue_ptr(__x: *mut *mut JsonValue, __y: *mut *mut JsonValue) {
    let t = *__x;
    *__x = *__y;
    *__y = t;
}
