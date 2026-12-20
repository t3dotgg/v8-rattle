//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exchange.h

use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_BitFieldStructType, unique_ptr_Declarable,
    unique_ptr_Namespace, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__utility::pair::{pair_TorqueMacro_ptr_SourceId, pair_string_JsonValue};
use crate::src::torque::copies::lib::__vector::vector::vector_Declaration_ptr;
use crate::src::torque::cpp_builder::TemplateParameter;
use crate::src::torque::declarable::{GenericCallable, Method, TypeConstraint};
use crate::src::torque::earley_parser::{ParseResult, Symbol};
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{BuiltinPointerType, LabelDeclaration, Type, VisitResult};
use crate::src::torque::utils::TorqueMessage;

#[inline(always)]
pub unsafe fn __exchange_047c(
    __obj: *mut *mut *const BuiltinPointerType,
    __new_value: *mut *mut rt::c_void,
) -> *mut *const BuiltinPointerType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*const BuiltinPointerType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Type_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *const Type,
    __new_value: *mut *mut rt::c_void,
) -> *mut *const Type {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*const Type>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_4025(
    __obj: *mut *mut pair_string_JsonValue,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_string_JsonValue {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_string_JsonValue>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_3017(
    __obj: *mut *mut pair_TorqueMacro_ptr_SourceId,
    __new_value: *mut *mut rt::c_void,
) -> *mut pair_TorqueMacro_ptr_SourceId {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<pair_TorqueMacro_ptr_SourceId>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_string_ptr_mutrtcvoid(
    __obj: *mut *mut string,
    __new_value: *mut *mut rt::c_void,
) -> *mut string {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<string>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_a86d(
    __obj: *mut *mut unique_ptr_AggregateType,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_AggregateType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_AggregateType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_b94a(
    __obj: *mut *mut unique_ptr_AstNode,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_AstNode {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_AstNode>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_afed(
    __obj: *mut *mut unique_ptr_BitFieldStructType,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_BitFieldStructType {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_BitFieldStructType>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_adaa(
    __obj: *mut *mut unique_ptr_Declarable,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_Declarable {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_Declarable>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_2c4e(
    __obj: *mut *mut unique_ptr_Namespace,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_Namespace {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_Namespace>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_unique_ptr_Type_ptr_mutrtcvoid(
    __obj: *mut *mut unique_ptr_Type,
    __new_value: *mut *mut rt::c_void,
) -> *mut unique_ptr_Type {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<unique_ptr_Type>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_bdf3(
    __obj: *mut *mut vector_Declaration_ptr,
    __new_value: *mut *mut rt::c_void,
) -> *mut vector_Declaration_ptr {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<vector_Declaration_ptr>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_usize_i32(__obj: *mut usize, __new_value: i32) -> usize {
    let old_value = *__obj;
    *__obj = __new_value as usize;
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Annotation_ptr_mutrtcvoid(
    __obj: *mut *mut Annotation,
    __new_value: *mut *mut rt::c_void,
) -> *mut Annotation {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<Annotation>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_e61a(
    __obj: *mut *mut *mut Binding_LocalLabel,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Binding_LocalLabel {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Binding_LocalLabel>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_7685(
    __obj: *mut *mut BitFieldDeclaration,
    __new_value: *mut *mut rt::c_void,
) -> *mut BitFieldDeclaration {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<BitFieldDeclaration>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Block_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Block,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Block {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Block>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8999(
    __obj: *mut *mut ClassFieldExpression,
    __new_value: *mut *mut rt::c_void,
) -> *mut ClassFieldExpression {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ClassFieldExpression>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_8e1a(
    __obj: *mut *mut ConditionalAnnotation,
    __new_value: *mut *mut rt::c_void,
) -> *mut ConditionalAnnotation {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ConditionalAnnotation>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Declaration_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Declaration,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Declaration {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Declaration>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_EnumDescription_ptr_mutrtcvoid(
    __obj: *mut *mut EnumDescription,
    __new_value: *mut *mut rt::c_void,
) -> *mut EnumDescription {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<EnumDescription>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Entry_ptr_mutrtcvoid(
    __obj: *mut *mut EnumDescription_Entry,
    __new_value: *mut *mut rt::c_void,
) -> *mut EnumDescription_Entry {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<EnumDescription_Entry>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_EnumEntry_ptr_mutrtcvoid(
    __obj: *mut *mut EnumEntry,
    __new_value: *mut *mut rt::c_void,
) -> *mut EnumEntry {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<EnumEntry>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Expression_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Expression,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Expression {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Expression>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_f0dd(
    __obj: *mut *mut *mut GenericCallable,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut GenericCallable {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut GenericCallable>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_GenericParameter_ptr_mutrtcvoid(
    __obj: *mut *mut GenericParameter,
    __new_value: *mut *mut rt::c_void,
) -> *mut GenericParameter {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<GenericParameter>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Identifier_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Identifier,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Identifier {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Identifier>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_LabelAndTypes_ptr_mutrtcvoid(
    __obj: *mut *mut LabelAndTypes,
    __new_value: *mut *mut rt::c_void,
) -> *mut LabelAndTypes {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<LabelAndTypes>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_LabelDeclaration_ptr_mutrtcvoid(
    __obj: *mut *mut LabelDeclaration,
    __new_value: *mut *mut rt::c_void,
) -> *mut LabelDeclaration {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<LabelDeclaration>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Method_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Method,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Method {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Method>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_NameAndExpression_ptr_mutrtcvoid(
    __obj: *mut *mut NameAndExpression,
    __new_value: *mut *mut rt::c_void,
) -> *mut NameAndExpression {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<NameAndExpression>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_32ba(
    __obj: *mut *mut NameAndTypeExpression,
    __new_value: *mut *mut rt::c_void,
) -> *mut NameAndTypeExpression {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<NameAndTypeExpression>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_ParseResult_ptr_mutrtcvoid(
    __obj: *mut *mut ParseResult,
    __new_value: *mut *mut rt::c_void,
) -> *mut ParseResult {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<ParseResult>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Statement_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Statement,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Statement {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Statement>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_9d4c(
    __obj: *mut *mut StructFieldExpression,
    __new_value: *mut *mut rt::c_void,
) -> *mut StructFieldExpression {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<StructFieldExpression>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_Symbol_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut Symbol,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut Symbol {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut Symbol>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_TorqueMessage_ptr_mutrtcvoid(
    __obj: *mut *mut TorqueMessage,
    __new_value: *mut *mut rt::c_void,
) -> *mut TorqueMessage {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<TorqueMessage>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_TryHandler_ptr_ptr_mutrtcvoid(
    __obj: *mut *mut *mut TryHandler,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut TryHandler {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut TryHandler>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_TypeConstraint_ptr_mutrtcvoid(
    __obj: *mut *mut TypeConstraint,
    __new_value: *mut *mut rt::c_void,
) -> *mut TypeConstraint {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<TypeConstraint>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_9c23(
    __obj: *mut *mut *mut TypeExpression,
    __new_value: *mut *mut rt::c_void,
) -> *mut *mut TypeExpression {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<*mut TypeExpression>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_TypeswitchCase_ptr_mutrtcvoid(
    __obj: *mut *mut TypeswitchCase,
    __new_value: *mut *mut rt::c_void,
) -> *mut TypeswitchCase {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<TypeswitchCase>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_VisitResult_ptr_mutrtcvoid(
    __obj: *mut *mut VisitResult,
    __new_value: *mut *mut rt::c_void,
) -> *mut VisitResult {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<VisitResult>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_TemplateParameter_ptr_mutrtcvoid(
    __obj: *mut *mut TemplateParameter,
    __new_value: *mut *mut rt::c_void,
) -> *mut TemplateParameter {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<TemplateParameter>();
    old_value
}

#[inline(always)]
pub unsafe fn __exchange_JsonValue_ptr_mutrtcvoid(
    __obj: *mut *mut JsonValue,
    __new_value: *mut *mut rt::c_void,
) -> *mut JsonValue {
    let old_value = *__obj;
    *__obj = std::ptr::null_mut::<JsonValue>();
    old_value
}
