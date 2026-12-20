// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/reverse_iterator.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, ClassFieldExpression, ConditionalAnnotation, EnumDescription, EnumDescription_Entry, LabelAndTypes,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_const_Type_ptr_ptr, op_eq___wrap_iter_ExternMacro_ptr_ptr_ref,
    op_eq___wrap_iter_const_Type_ptr_ptr_ref, op_eq___wrap_iter_const_string_ptr_ref, op_eq___wrap_iter_string_ptr_ref,
    op_sub_string_ptr,
};
use crate::src::torque::copies::lib::__utility::pair::{
    pair_GenericCallable_ptr_string, pair_const_string_Symbol, pair_string_JsonValue,
};
use crate::src::torque::copies::lib::map::{__map_iterator_7ed0, op_ne___map_iterator_7ed0_ref};
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
use crate::src::torque::declarable::ExternMacro;
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{BitField, Field, LabelDeclaration, Signature, Type, TypeChecker, VisitResult};
use crate::src::torque::utils::TorqueMessage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_ExternMacro_ptr_ptr {
    pub current: *mut *const ExternMacro,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_b9e7 {
    pub current: __map_iterator_7ed0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_const_string_ptr {
    pub current: __wrap_iter_const_string_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
    pub current: __wrap_iter_ExternMacro_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator___wrap_iter_const_Type_ptr_ptr {
    pub current: __wrap_iter_const_Type_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_pair_string_string_ptr {
    pub current: *mut pair_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_pair_string_JsonValue_ptr {
    pub current: *mut pair_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_b9b8 {
    pub current: *mut pair_GenericCallable_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_string_ptr {
    pub current: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Annotation_ptr {
    pub current: *mut Annotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_BitField_ptr {
    pub current: *mut BitField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_ClassFieldExpression_ptr {
    pub current: *mut ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_ConditionalAnnotation_ptr {
    pub current: *mut ConditionalAnnotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_EnumDescription_ptr {
    pub current: *mut EnumDescription,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Entry_ptr {
    pub current: *mut EnumDescription_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_EnumEntry_ptr {
    pub current: *mut EnumEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Field_ptr {
    pub current: *mut Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_KytheInlineMetadata_ptr {
    pub current: *mut GlobalContext_KytheInlineMetadata,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Instruction_ptr {
    pub current: *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_LabelAndTypes_ptr {
    pub current: *mut LabelAndTypes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_LabelDeclaration_ptr {
    pub current: *mut LabelDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_ParseResult_ptr {
    pub current: *mut ParseResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Signature_ptr {
    pub current: *mut Signature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_TorqueMessage_ptr {
    pub current: *mut TorqueMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_TypeChecker_ptr {
    pub current: *mut TypeChecker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_VisitResult_ptr {
    pub current: *mut VisitResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_Parameter_ptr {
    pub current: *mut Function_Parameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_TemplateParameter_ptr {
    pub current: *mut TemplateParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct reverse_iterator_JsonValue_ptr {
    pub current: *mut JsonValue,
}

impl reverse_iterator_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const ExternMacro) -> Self { Self { current: __x } }
}

impl reverse_iterator_b9e7 {
    #[inline]
    pub unsafe fn new(__x: __map_iterator_7ed0) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_const_string_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_ExternMacro_ptr_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: __wrap_iter_const_Type_ptr_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator___wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new___wrap_iter_string_ptr_88da3(__x: __wrap_iter_string_ptr) -> Self { Self { current: __x } }
}

impl reverse_iterator_pair_string_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_string) -> Self { Self { current: __x } }
}

impl reverse_iterator_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_JsonValue) -> Self { Self { current: __x } }
}

impl reverse_iterator_b9b8 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_GenericCallable_ptr_string) -> Self { Self { current: __x } }
}

impl reverse_iterator_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut string) -> Self { Self { current: __x } }
}

impl reverse_iterator_Annotation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Annotation) -> Self { Self { current: __x } }
}

impl reverse_iterator_BitField_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BitField) -> Self { Self { current: __x } }
}

impl reverse_iterator_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ClassFieldExpression) -> Self { Self { current: __x } }
}

impl reverse_iterator_ConditionalAnnotation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ConditionalAnnotation) -> Self { Self { current: __x } }
}

impl reverse_iterator_EnumDescription_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EnumDescription) -> Self { Self { current: __x } }
}

impl reverse_iterator_Entry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EnumDescription_Entry) -> Self { Self { current: __x } }
}

impl reverse_iterator_EnumEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EnumEntry) -> Self { Self { current: __x } }
}

impl reverse_iterator_Field_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Field) -> Self { Self { current: __x } }
}

impl reverse_iterator_KytheInlineMetadata_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GlobalContext_KytheInlineMetadata) -> Self { Self { current: __x } }
}

impl reverse_iterator_Instruction_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Instruction) -> Self { Self { current: __x } }
}

impl reverse_iterator_LabelAndTypes_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LabelAndTypes) -> Self { Self { current: __x } }
}

impl reverse_iterator_LabelDeclaration_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LabelDeclaration) -> Self { Self { current: __x } }
}

impl reverse_iterator_ParseResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ParseResult) -> Self { Self { current: __x } }
}

impl reverse_iterator_Signature_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Signature) -> Self { Self { current: __x } }
}

impl reverse_iterator_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TorqueMessage) -> Self { Self { current: __x } }
}

impl reverse_iterator_TypeChecker_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TypeChecker) -> Self { Self { current: __x } }
}

impl reverse_iterator_VisitResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut VisitResult) -> Self { Self { current: __x } }
}

impl reverse_iterator_Parameter_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Function_Parameter) -> Self { Self { current: __x } }
}

impl reverse_iterator_TemplateParameter_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TemplateParameter) -> Self { Self { current: __x } }
}

impl reverse_iterator_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut JsonValue) -> Self { Self { current: __x } }
}

impl reverse_iterator_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut *const ExternMacro { self.current }
}

impl reverse_iterator_b9e7 {
    #[inline]
    pub unsafe fn base(self) -> __map_iterator_7ed0 { self.current }
}

impl reverse_iterator___wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_const_string_ptr { self.current }
}

impl reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_ExternMacro_ptr_ptr { self.current }
}

impl reverse_iterator___wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_const_Type_ptr_ptr { self.current }
}

impl reverse_iterator___wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn base(self) -> __wrap_iter_string_ptr { self.current }
}

impl reverse_iterator_pair_string_string_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut pair_string_string { self.current }
}

impl reverse_iterator_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut pair_string_JsonValue { self.current }
}

impl reverse_iterator_b9b8 {
    #[inline]
    pub unsafe fn base(self) -> *mut pair_GenericCallable_ptr_string { self.current }
}

impl reverse_iterator_string_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut string { self.current }
}

impl reverse_iterator_Annotation_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut Annotation { self.current }
}

impl reverse_iterator_BitField_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut BitField { self.current }
}

impl reverse_iterator_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut ClassFieldExpression { self.current }
}

impl reverse_iterator_ConditionalAnnotation_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut ConditionalAnnotation { self.current }
}

impl reverse_iterator_EnumDescription_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut EnumDescription { self.current }
}

impl reverse_iterator_Entry_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut EnumDescription_Entry { self.current }
}

impl reverse_iterator_EnumEntry_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut EnumEntry { self.current }
}

impl reverse_iterator_Field_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut Field { self.current }
}

impl reverse_iterator_KytheInlineMetadata_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut GlobalContext_KytheInlineMetadata { self.current }
}

impl reverse_iterator_Instruction_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut Instruction { self.current }
}

impl reverse_iterator_LabelAndTypes_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut LabelAndTypes { self.current }
}

impl reverse_iterator_LabelDeclaration_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut LabelDeclaration { self.current }
}

impl reverse_iterator_ParseResult_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut ParseResult { self.current }
}

impl reverse_iterator_Signature_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut Signature { self.current }
}

impl reverse_iterator_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut TorqueMessage { self.current }
}

impl reverse_iterator_TypeChecker_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut TypeChecker { self.current }
}

impl reverse_iterator_VisitResult_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut VisitResult { self.current }
}

impl reverse_iterator_Parameter_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut Function_Parameter { self.current }
}

impl reverse_iterator_TemplateParameter_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut TemplateParameter { self.current }
}

impl reverse_iterator_JsonValue_ptr {
    #[inline]
    pub unsafe fn base(self) -> *mut JsonValue { self.current }
}

impl reverse_iterator_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *const ExternMacro {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_b9e7 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_Symbol {
        let mut tmp = self.current;
        __map_iterator_7ed0::op_deref(__map_iterator_7ed0::op_dec(&raw mut tmp))
    }
}

impl reverse_iterator___wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const string {
        let mut tmp = self.current;
        (*__wrap_iter_const_string_ptr::op_dec(&raw mut tmp)).__Cr_op_deref_const_50591()
    }
}

impl reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *const ExternMacro {
        let mut tmp = self.current;
        (*__wrap_iter_ExternMacro_ptr_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *const Type {
        let mut tmp = self.current;
        (*__wrap_iter_const_Type_ptr_ptr::op_dec(&raw mut tmp)).op_deref()
    }
}

impl reverse_iterator___wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_c21f4(self) -> *mut string {
        let mut tmp = self.current;
        (*__wrap_iter_string_ptr::__Cr_op_dec_08a78(&raw mut tmp)).__Cr_op_deref_const_bbf0b()
    }
}

impl reverse_iterator_pair_string_string_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_string_string {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_string_JsonValue {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_b9b8 {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_GenericCallable_ptr_string {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_string_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut string {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Annotation_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Annotation {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_BitField_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut BitField {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ClassFieldExpression {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_ConditionalAnnotation_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ConditionalAnnotation {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_EnumDescription_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut EnumDescription {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Entry_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut EnumDescription_Entry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_EnumEntry_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut EnumEntry {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Field_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Field {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_KytheInlineMetadata_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut GlobalContext_KytheInlineMetadata {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Instruction_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Instruction {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_LabelAndTypes_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut LabelAndTypes {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_LabelDeclaration_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut LabelDeclaration {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_ParseResult_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ParseResult {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Signature_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Signature {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut TorqueMessage {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_TypeChecker_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut TypeChecker {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_VisitResult_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut VisitResult {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_Parameter_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Function_Parameter {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_TemplateParameter_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut TemplateParameter {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut JsonValue {
        let mut tmp = self.current;
        tmp = tmp.sub(1);
        tmp
    }
}

impl reverse_iterator_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_b9e7 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __map_iterator_7ed0::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_const_string_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_ExternMacro_ptr_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_const_Type_ptr_ptr::op_dec(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator___wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __wrap_iter_string_ptr::__Cr_op_dec_08a78(&raw mut (*this).current);
        this
    }
}

impl reverse_iterator_pair_string_string_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_b9b8 {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_string_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Annotation_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_BitField_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_ConditionalAnnotation_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_EnumDescription_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Entry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_EnumEntry_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Field_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_KytheInlineMetadata_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Instruction_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_LabelAndTypes_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_LabelDeclaration_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_ParseResult_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Signature_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_TypeChecker_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_VisitResult_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_Parameter_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_TemplateParameter_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).current = (*this).current.sub(1);
        this
    }
}

impl reverse_iterator___wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        Self::__Cr_new___wrap_iter_string_ptr_88da3(self.current.__Cr_op_sub_isize_const_786ca(__n))
    }

    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        __wrap_iter_string_ptr::op_sub_assign(&raw mut (*this).current, __n);
        this
    }
}

#[inline]
pub unsafe fn op_eq_b60a(
    __x: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
    __y: reverse_iterator___wrap_iter_ExternMacro_ptr_ptr,
) -> bool {
    op_eq___wrap_iter_ExternMacro_ptr_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_31b7(__x: reverse_iterator_ExternMacro_ptr_ptr, __y: reverse_iterator_ExternMacro_ptr_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_e639(__x: reverse_iterator_b9e7, __y: reverse_iterator_b9e7) -> bool {
    op_ne___map_iterator_7ed0_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_97f9(
    __x: reverse_iterator___wrap_iter_const_string_ptr,
    __y: reverse_iterator___wrap_iter_const_string_ptr,
) -> bool {
    !op_eq___wrap_iter_const_string_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_a143(
    __x: reverse_iterator___wrap_iter_const_Type_ptr_ptr,
    __y: reverse_iterator___wrap_iter_const_Type_ptr_ptr,
) -> bool {
    !op_eq___wrap_iter_const_Type_ptr_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_ce6a(
    __x: reverse_iterator___wrap_iter_string_ptr,
    __y: reverse_iterator___wrap_iter_string_ptr,
) -> bool {
    !op_eq___wrap_iter_string_ptr_ref(__x.base(), __y.base())
}

#[inline]
pub unsafe fn op_ne_8be7(
    __x: reverse_iterator_pair_string_string_ptr,
    __y: reverse_iterator_pair_string_string_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_1fc6(
    __x: reverse_iterator_pair_string_JsonValue_ptr,
    __y: reverse_iterator_pair_string_JsonValue_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_db89(__x: reverse_iterator_b9b8, __y: reverse_iterator_b9b8) -> bool { __x.base() != __y.base() }

#[inline]
pub unsafe fn op_ne_string_ptr_string_ptr(__x: reverse_iterator_string_ptr, __y: reverse_iterator_string_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Annotation_ptr_Annotation_ptr(
    __x: reverse_iterator_Annotation_ptr,
    __y: reverse_iterator_Annotation_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_BitField_ptr_BitField_ptr(
    __x: reverse_iterator_BitField_ptr,
    __y: reverse_iterator_BitField_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_5925(
    __x: reverse_iterator_ClassFieldExpression_ptr,
    __y: reverse_iterator_ClassFieldExpression_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_aacd(
    __x: reverse_iterator_ConditionalAnnotation_ptr,
    __y: reverse_iterator_ConditionalAnnotation_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_8332(__x: reverse_iterator_EnumDescription_ptr, __y: reverse_iterator_EnumDescription_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Entry_ptr_Entry_ptr(__x: reverse_iterator_Entry_ptr, __y: reverse_iterator_Entry_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_EnumEntry_ptr_EnumEntry_ptr(
    __x: reverse_iterator_EnumEntry_ptr,
    __y: reverse_iterator_EnumEntry_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Field_ptr_Field_ptr(__x: reverse_iterator_Field_ptr, __y: reverse_iterator_Field_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_be7d(
    __x: reverse_iterator_KytheInlineMetadata_ptr,
    __y: reverse_iterator_KytheInlineMetadata_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Instruction_ptr_Instruction_ptr(
    __x: reverse_iterator_Instruction_ptr,
    __y: reverse_iterator_Instruction_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_0296(__x: reverse_iterator_LabelAndTypes_ptr, __y: reverse_iterator_LabelAndTypes_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_066c(
    __x: reverse_iterator_LabelDeclaration_ptr,
    __y: reverse_iterator_LabelDeclaration_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_ParseResult_ptr_ParseResult_ptr(
    __x: reverse_iterator_ParseResult_ptr,
    __y: reverse_iterator_ParseResult_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Signature_ptr_Signature_ptr(
    __x: reverse_iterator_Signature_ptr,
    __y: reverse_iterator_Signature_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_2663(__x: reverse_iterator_TorqueMessage_ptr, __y: reverse_iterator_TorqueMessage_ptr) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_TypeChecker_ptr_TypeChecker_ptr(
    __x: reverse_iterator_TypeChecker_ptr,
    __y: reverse_iterator_TypeChecker_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_VisitResult_ptr_VisitResult_ptr(
    __x: reverse_iterator_VisitResult_ptr,
    __y: reverse_iterator_VisitResult_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_Parameter_ptr_Parameter_ptr(
    __x: reverse_iterator_Parameter_ptr,
    __y: reverse_iterator_Parameter_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_78f9(
    __x: reverse_iterator_TemplateParameter_ptr,
    __y: reverse_iterator_TemplateParameter_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_ne_JsonValue_ptr_JsonValue_ptr(
    __x: reverse_iterator_JsonValue_ptr,
    __y: reverse_iterator_JsonValue_ptr,
) -> bool {
    __x.base() != __y.base()
}

#[inline]
pub unsafe fn op_sub_45a0(
    __x: reverse_iterator___wrap_iter_string_ptr,
    __y: reverse_iterator___wrap_iter_string_ptr,
) -> isize {
    op_sub_string_ptr(__y.base(), __x.base())
}
