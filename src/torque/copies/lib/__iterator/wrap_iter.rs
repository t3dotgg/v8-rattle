// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/wrap_iter.h

use crate::lib::__compare::ordering::strong_ordering;
use crate::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i8_ptr, __wrap_iter_const_pair_string_string_ptr, __wrap_iter_const_string_ptr,
    __wrap_iter_i8_ptr, __wrap_iter_pair_string_string_ptr, __wrap_iter_string_ptr, __wrap_iter_usize_ptr,
};
use crate::lib::__memory::pointer_traits::{__Cr___to_address_const_i8_i8_ptr_141_4d832, __to_address_string};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_8d973, __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69,
    __to_address_Block_ptr, __to_address_Declaration_ptr, __to_address_Instruction, __to_address_ObjectSlotKind,
    __to_address_TypeChecker, __to_address_VisitResult, __to_address_const_ExternMacro_ptr, __to_address_const_Field,
    __to_address_const_string,
};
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
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::implementation_visitor::Binding_LocalLabel;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_compiler::TorqueCompilationUnit;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_JsonObject_ptr_ptr {
    pub __i_: *mut *const JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_JsonObject_ptr_ptr {
    pub __i_: *const *const JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_f61e {
    pub __i_: *const optional_const_Type_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_1bdd {
    pub __i_: *const pair_GenericCallable_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_c260 {
    pub __i_: *const unique_ptr_AggregateType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_b1b7 {
    pub __i_: *const unique_ptr_BitFieldStructType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_unique_ptr_Declarable_ptr {
    pub __i_: *const unique_ptr_Declarable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_AggregateType_ptr_ptr {
    pub __i_: *mut *const AggregateType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BitField_ptr {
    pub __i_: *const BitField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BuiltinPointerType_ptr_ptr {
    pub __i_: *mut *const BuiltinPointerType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_BuiltinPointerType_ptr_ptr {
    pub __i_: *const *const BuiltinPointerType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ClassFieldExpression_ptr {
    pub __i_: *const ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ClassType_ptr_ptr {
    pub __i_: *mut *const ClassType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_ConditionalAnnotation_ptr {
    pub __i_: *const ConditionalAnnotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Entry_ptr {
    pub __i_: *const EnumDescription_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ExternMacro_ptr_ptr {
    pub __i_: *mut *const ExternMacro,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Field_ptr {
    pub __i_: *const Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_GenericParameter_ptr {
    pub __i_: *const GenericParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Instruction_ptr {
    pub __i_: *const Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Item_ptr_ptr {
    pub __i_: *mut *const Item,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_LabelAndTypes_ptr {
    pub __i_: *const LabelAndTypes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_LabelDeclaration_ptr {
    pub __i_: *const LabelDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_NameAndExpression_ptr {
    pub __i_: *const NameAndExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Signature_ptr {
    pub __i_: *const Signature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TorqueMessage_ptr {
    pub __i_: *const TorqueMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Type_ptr_ptr {
    pub __i_: *mut *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Type_ptr_ptr {
    pub __i_: *const *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TypeChecker_ptr {
    pub __i_: *const TypeChecker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_VisitResult_ptr {
    pub __i_: *const VisitResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Parameter_ptr {
    pub __i_: *const Function_Parameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TemplateParameter_ptr {
    pub __i_: *const TemplateParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_JsonValue_ptr {
    pub __i_: *const JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_optional_const_Type_ptr_ptr {
    pub __i_: *mut optional_const_Type_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_pair_string_JsonValue_ptr {
    pub __i_: *mut pair_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_7ea2 {
    pub __i_: *mut pair_GenericCallable_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_4f69 {
    pub __i_: *mut pair_SourcePosition_SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_de06 {
    pub __i_: *mut pair_TorqueMacro_ptr_SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_InstanceTypeTree_ptr {
    pub __i_: *mut unique_ptr_InstanceTypeTree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_AggregateType_ptr {
    pub __i_: *mut unique_ptr_AggregateType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_AstNode_ptr {
    pub __i_: *mut unique_ptr_AstNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_0e57 {
    pub __i_: *mut unique_ptr_Binding_LocalLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_eb91 {
    pub __i_: *mut unique_ptr_Binding_LocalValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_d8cd {
    pub __i_: *mut unique_ptr_BitFieldStructType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Declarable_ptr {
    pub __i_: *mut unique_ptr_Declarable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Namespace_ptr {
    pub __i_: *mut unique_ptr_Namespace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Rule_ptr {
    pub __i_: *mut unique_ptr_Rule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Symbol_ptr {
    pub __i_: *mut unique_ptr_Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_unique_ptr_Type_ptr {
    pub __i_: *mut unique_ptr_Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_string_ptr {
    pub __i_: *mut vector_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_vector_Declaration_ptr_ptr {
    pub __i_: *mut vector_Declaration_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Annotation_ptr {
    pub __i_: *mut Annotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Binding_LocalLabel_ptr_ptr {
    pub __i_: *mut *mut Binding_LocalLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BitField_ptr {
    pub __i_: *mut BitField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_BitFieldDeclaration_ptr {
    pub __i_: *mut BitFieldDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Block_ptr_ptr {
    pub __i_: *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Block_ptr_ptr {
    pub __i_: *const *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Builtin_ptr_ptr {
    pub __i_: *mut *mut Builtin,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ClassFieldExpression_ptr {
    pub __i_: *mut ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ConditionalAnnotation_ptr {
    pub __i_: *mut ConditionalAnnotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Declarable_ptr_ptr {
    pub __i_: *mut *mut Declarable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Declarable_ptr_ptr {
    pub __i_: *const *mut Declarable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Declaration_ptr_ptr {
    pub __i_: *mut *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Declaration_ptr_ptr {
    pub __i_: *const *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_DefinitionLocation_ptr {
    pub __i_: *mut DefinitionLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EnumDescription_ptr {
    pub __i_: *mut EnumDescription,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Entry_ptr {
    pub __i_: *mut EnumDescription_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_EnumEntry_ptr {
    pub __i_: *mut EnumEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Expression_ptr_ptr {
    pub __i_: *mut *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Field_ptr {
    pub __i_: *mut Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GenericCallable_ptr_ptr {
    pub __i_: *mut *mut GenericCallable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GenericParameter_ptr {
    pub __i_: *mut GenericParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_GenericType_ptr_ptr {
    pub __i_: *mut *mut GenericType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_KytheInlineMetadata_ptr {
    pub __i_: *mut GlobalContext_KytheInlineMetadata,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Identifier_ptr_ptr {
    pub __i_: *mut *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Identifier_ptr_ptr {
    pub __i_: *const *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Instruction_ptr {
    pub __i_: *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Item_ptr {
    pub __i_: *mut Item,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LabelAndTypes_ptr {
    pub __i_: *mut LabelAndTypes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_LabelDeclaration_ptr {
    pub __i_: *mut LabelDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Macro_ptr_ptr {
    pub __i_: *mut *mut Macro,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_MatchedInput_ptr {
    pub __i_: *mut MatchedInput,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Method_ptr_ptr {
    pub __i_: *mut *mut Method,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Method_ptr_ptr {
    pub __i_: *const *mut Method,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_NameAndExpression_ptr {
    pub __i_: *mut NameAndExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_NameAndTypeExpression_ptr {
    pub __i_: *mut NameAndTypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Namespace_ptr_ptr {
    pub __i_: *mut *mut Namespace,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ObjectSlotKind_ptr {
    pub __i_: *mut ObjectSlotKind,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_ParseResult_ptr {
    pub __i_: *mut ParseResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_RuntimeFunction_ptr_ptr {
    pub __i_: *mut *mut RuntimeFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Signature_ptr {
    pub __i_: *mut Signature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SourceId_ptr {
    pub __i_: *mut SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_SourcePosition_ptr {
    pub __i_: *mut SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Statement_ptr_ptr {
    pub __i_: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_Statement_ptr_ptr {
    pub __i_: *const *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_StructFieldExpression_ptr {
    pub __i_: *mut StructFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Symbol_ptr_ptr {
    pub __i_: *mut *mut Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TorqueCompilationUnit_ptr {
    pub __i_: *mut TorqueCompilationUnit,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TorqueMessage_ptr {
    pub __i_: *mut TorqueMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TryHandler_ptr_ptr {
    pub __i_: *mut *mut TryHandler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TypeAlias_ptr_ptr {
    pub __i_: *mut *mut TypeAlias,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TypeChecker_ptr {
    pub __i_: *mut TypeChecker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TypeConstraint_ptr {
    pub __i_: *mut TypeConstraint,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TypeExpression_ptr_ptr {
    pub __i_: *mut *mut TypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_const_TypeExpression_ptr_ptr {
    pub __i_: *const *mut TypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_TypeswitchCase_ptr {
    pub __i_: *mut TypeswitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Value_ptr_ptr {
    pub __i_: *mut *mut Value,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_VisitResult_ptr {
    pub __i_: *mut VisitResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_Parameter_ptr {
    pub __i_: *mut Function_Parameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __wrap_iter_JsonValue_ptr {
    pub __i_: *mut JsonValue,
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __i_: std::ptr::null_mut::<*const ExternMacro>() } }
}

impl __wrap_iter_const_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn new_JsonObject_ptr_ptr_0(__u: __wrap_iter_JsonObject_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_0___wrap_iter_string_ptr_ref_56_796d6(__u: __wrap_iter_string_ptr) -> Self {
        Self { __i_: __u.__i_ }
    }
}

impl __wrap_iter_const_Field_ptr {
    #[inline]
    pub unsafe fn new_Field_ptr_0(__u: __wrap_iter_Field_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Instruction_ptr {
    #[inline]
    pub unsafe fn new_Instruction_ptr_0(__u: __wrap_iter_Instruction_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new_Type_ptr_ptr_0(__u: __wrap_iter_Type_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_TypeChecker_ptr {
    #[inline]
    pub unsafe fn new_TypeChecker_ptr_0(__u: __wrap_iter_TypeChecker_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_VisitResult_ptr {
    #[inline]
    pub unsafe fn new_VisitResult_ptr_0(__u: __wrap_iter_VisitResult_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new_Block_ptr_ptr_0(__u: __wrap_iter_Block_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn new_Declaration_ptr_ptr_0(__u: __wrap_iter_Declaration_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_const_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn new_Identifier_ptr_ptr_0(__u: __wrap_iter_Identifier_ptr_ptr) -> Self { Self { __i_: __u.__i_ } }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_4a3bd(self) -> *mut i8 { self.__i_ }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_9b876(self) -> *const i8 { self.__i_ }
}

impl __wrap_iter_f61e {
    #[inline]
    pub unsafe fn op_deref(self) -> *const optional_const_Type_ptr { self.__i_ }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_50591(self) -> *const string { self.__i_ }
}

impl __wrap_iter_AggregateType_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *const AggregateType { self.__i_ }
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *const ExternMacro { self.__i_ }
}

impl __wrap_iter_const_Field_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Field { self.__i_ }
}

impl __wrap_iter_Item_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *const Item { self.__i_ }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *const Type { self.__i_ }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *const Type { self.__i_ }
}

impl __wrap_iter_const_Parameter_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const Function_Parameter { self.__i_ }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_bbf0b(self) -> *mut string { self.__i_ }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_op_deref_const_b9ac3(self) -> *mut usize { self.__i_ }
}

impl __wrap_iter_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Block { self.__i_ }
}

impl __wrap_iter_const_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Block { self.__i_ }
}

impl __wrap_iter_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut ClassFieldExpression { self.__i_ }
}

impl __wrap_iter_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut *mut Declaration { self.__i_ }
}

impl __wrap_iter_DefinitionLocation_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut DefinitionLocation { self.__i_ }
}

impl __wrap_iter_Field_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Field { self.__i_ }
}

impl __wrap_iter_Instruction_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut Instruction { self.__i_ }
}

impl __wrap_iter_const_Method_ptr_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *const *mut Method { self.__i_ }
}

impl __wrap_iter_TypeChecker_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut TypeChecker { self.__i_ }
}

impl __wrap_iter_VisitResult_ptr {
    #[inline]
    pub unsafe fn op_deref(self) -> *mut VisitResult { self.__i_ }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_d51d3(self) -> *const i8 {
        __Cr___to_address_const_i8_i8_ptr_141_4d832(self.__i_)
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_fc04d(self) -> *const string { __to_address_const_string(self.__i_) }
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *const ExternMacro { __to_address_const_ExternMacro_ptr(self.__i_) }
}

impl __wrap_iter_const_Field_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const Field { __to_address_const_Field(self.__i_) }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *const Type {
        __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(self.__i_)
    }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *const *const Type {
        __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_8d973(self.__i_)
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_arrow_const_19990(self) -> *mut string { __to_address_string(self.__i_) }
}

impl __wrap_iter_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Block { __to_address_Block_ptr(self.__i_) }
}

impl __wrap_iter_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut *mut Declaration { __to_address_Declaration_ptr(self.__i_) }
}

impl __wrap_iter_Instruction_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut Instruction { __to_address_Instruction(self.__i_) }
}

impl __wrap_iter_ObjectSlotKind_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut ObjectSlotKind { __to_address_ObjectSlotKind(self.__i_) }
}

impl __wrap_iter_TypeChecker_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut TypeChecker { __to_address_TypeChecker(self.__i_) }
}

impl __wrap_iter_VisitResult_ptr {
    #[inline]
    pub unsafe fn op_arrow(self) -> *mut VisitResult { __to_address_VisitResult(self.__i_) }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_1e9c2(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_i8_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_481e1(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_f61e {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_AggregateType_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Field_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Item_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Parameter_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_5d77f(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_op_inc_4ab09(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_DefinitionLocation_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Field_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Instruction_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_const_Method_ptr_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_TypeChecker_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_VisitResult_ptr {
    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.add(1);
        this
    }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let tmp = *this;
        Self::op_inc(this);
        tmp
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_AggregateType_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_Item_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_dec_08a78(this: *mut Self) -> *mut Self {
        (*this).__i_ = (*this).__i_.sub(1);
        this
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_isize_const_7d490(self, __n: isize) -> Self {
        let mut w = self;
        Self::__Cr_op_add_assign_isize_7f2cf(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_Field_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_isize_const_3d041(self, __n: isize) -> Self {
        let mut w = self;
        Self::__Cr_op_add_assign_isize_ff015(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_DefinitionLocation_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_Instruction_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_TypeChecker_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_VisitResult_ptr {
    #[inline]
    pub unsafe fn op_add(self, __n: isize) -> Self {
        let mut w = self;
        Self::op_add_assign(&raw mut w, __n);
        w
    }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_assign_isize_7f2cf(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_Field_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_add_assign_isize_ff015(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_DefinitionLocation_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_Instruction_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_TypeChecker_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_VisitResult_ptr {
    #[inline]
    pub unsafe fn op_add_assign(this: *mut Self, __n: isize) -> *mut Self {
        (*this).__i_ = (*this).__i_.offset(__n);
        this
    }
}

impl __wrap_iter_i8_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.__Cr_op_add_isize_const_1e180(__n.wrapping_neg()) }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_sub_isize_const_786ca(self, __n: isize) -> Self {
        self.__Cr_op_add_isize_const_3d041(__n.wrapping_neg())
    }
}

impl __wrap_iter_DefinitionLocation_ptr {
    #[inline]
    pub unsafe fn op_sub(self, __n: isize) -> Self { self.op_add(__n.wrapping_neg()) }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn op_sub_assign(this: *mut Self, __n: isize) -> *mut Self {
        Self::__Cr_op_add_assign_isize_ff015(this, __n.wrapping_neg());
        this
    }
}

impl __wrap_iter_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const JsonObject { self.__i_.offset(__n) }
}

impl __wrap_iter_const_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const *const JsonObject { self.__i_.offset(__n) }
}

impl __wrap_iter_AggregateType_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const AggregateType { self.__i_.offset(__n) }
}

impl __wrap_iter_BuiltinPointerType_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const BuiltinPointerType { self.__i_.offset(__n) }
}

impl __wrap_iter_ClassType_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const ClassType { self.__i_.offset(__n) }
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const ExternMacro { self.__i_.offset(__n) }
}

impl __wrap_iter_const_Field_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const Field { self.__i_.offset(__n) }
}

impl __wrap_iter_const_Instruction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *const Instruction { self.__i_.offset(__n) }
}

impl __wrap_iter_Item_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const Item { self.__i_.offset(__n) }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *const Type { self.__i_.offset(__n) }
}

impl __wrap_iter_optional_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut optional_const_Type_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_index_isize_const_f63cf(self, __n: isize) -> *mut pair_string_string { self.__i_.offset(__n) }
}

impl __wrap_iter_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_string_JsonValue { self.__i_.offset(__n) }
}

impl __wrap_iter_7ea2 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_GenericCallable_ptr_string { self.__i_.offset(__n) }
}

impl __wrap_iter_4f69 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_SourcePosition_SourcePosition { self.__i_.offset(__n) }
}

impl __wrap_iter_de06 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut pair_TorqueMacro_ptr_SourceId { self.__i_.offset(__n) }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_op_index_isize_const_c9b53(self, __n: isize) -> *mut string { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_InstanceTypeTree_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_InstanceTypeTree { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_AggregateType_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_AggregateType { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_AstNode_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_AstNode { self.__i_.offset(__n) }
}

impl __wrap_iter_0e57 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Binding_LocalLabel { self.__i_.offset(__n) }
}

impl __wrap_iter_eb91 {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Binding_LocalValue { self.__i_.offset(__n) }
}

impl __wrap_iter_d8cd {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_BitFieldStructType { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Declarable_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Declarable { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Namespace_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Namespace { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Rule_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Rule { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Symbol_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Symbol { self.__i_.offset(__n) }
}

impl __wrap_iter_unique_ptr_Type_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut unique_ptr_Type { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_string_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_string { self.__i_.offset(__n) }
}

impl __wrap_iter_vector_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut vector_Declaration_ptr { self.__i_.offset(__n) }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_op_index_isize_const_7070a(self, __n: isize) -> *mut usize { self.__i_.offset(__n) }
}

impl __wrap_iter_Annotation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Annotation { self.__i_.offset(__n) }
}

impl __wrap_iter_Binding_LocalLabel_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Binding_LocalLabel { self.__i_.offset(__n) }
}

impl __wrap_iter_BitField_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BitField { self.__i_.offset(__n) }
}

impl __wrap_iter_BitFieldDeclaration_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut BitFieldDeclaration { self.__i_.offset(__n) }
}

impl __wrap_iter_Block_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Block { self.__i_.offset(__n) }
}

impl __wrap_iter_Builtin_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Builtin { self.__i_.offset(__n) }
}

impl __wrap_iter_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ClassFieldExpression { self.__i_.offset(__n) }
}

impl __wrap_iter_ConditionalAnnotation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ConditionalAnnotation { self.__i_.offset(__n) }
}

impl __wrap_iter_Declarable_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Declarable { self.__i_.offset(__n) }
}

impl __wrap_iter_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Declaration { self.__i_.offset(__n) }
}

impl __wrap_iter_DefinitionLocation_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut DefinitionLocation { self.__i_.offset(__n) }
}

impl __wrap_iter_EnumDescription_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EnumDescription { self.__i_.offset(__n) }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EnumDescription_Entry { self.__i_.offset(__n) }
}

impl __wrap_iter_EnumEntry_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut EnumEntry { self.__i_.offset(__n) }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Expression { self.__i_.offset(__n) }
}

impl __wrap_iter_Field_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Field { self.__i_.offset(__n) }
}

impl __wrap_iter_GenericCallable_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut GenericCallable { self.__i_.offset(__n) }
}

impl __wrap_iter_GenericParameter_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GenericParameter { self.__i_.offset(__n) }
}

impl __wrap_iter_GenericType_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut GenericType { self.__i_.offset(__n) }
}

impl __wrap_iter_KytheInlineMetadata_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut GlobalContext_KytheInlineMetadata { self.__i_.offset(__n) }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Identifier { self.__i_.offset(__n) }
}

impl __wrap_iter_Instruction_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Instruction { self.__i_.offset(__n) }
}

impl __wrap_iter_Item_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Item { self.__i_.offset(__n) }
}

impl __wrap_iter_LabelAndTypes_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LabelAndTypes { self.__i_.offset(__n) }
}

impl __wrap_iter_LabelDeclaration_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut LabelDeclaration { self.__i_.offset(__n) }
}

impl __wrap_iter_Macro_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Macro { self.__i_.offset(__n) }
}

impl __wrap_iter_MatchedInput_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut MatchedInput { self.__i_.offset(__n) }
}

impl __wrap_iter_Method_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Method { self.__i_.offset(__n) }
}

impl __wrap_iter_NameAndExpression_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut NameAndExpression { self.__i_.offset(__n) }
}

impl __wrap_iter_NameAndTypeExpression_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut NameAndTypeExpression { self.__i_.offset(__n) }
}

impl __wrap_iter_Namespace_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Namespace { self.__i_.offset(__n) }
}

impl __wrap_iter_ObjectSlotKind_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ObjectSlotKind { self.__i_.offset(__n) }
}

impl __wrap_iter_ParseResult_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut ParseResult { self.__i_.offset(__n) }
}

impl __wrap_iter_RuntimeFunction_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut RuntimeFunction { self.__i_.offset(__n) }
}

impl __wrap_iter_Signature_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Signature { self.__i_.offset(__n) }
}

impl __wrap_iter_SourceId_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SourceId { self.__i_.offset(__n) }
}

impl __wrap_iter_SourcePosition_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut SourcePosition { self.__i_.offset(__n) }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Statement { self.__i_.offset(__n) }
}

impl __wrap_iter_StructFieldExpression_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut StructFieldExpression { self.__i_.offset(__n) }
}

impl __wrap_iter_Symbol_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Symbol { self.__i_.offset(__n) }
}

impl __wrap_iter_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TorqueMessage { self.__i_.offset(__n) }
}

impl __wrap_iter_TryHandler_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TryHandler { self.__i_.offset(__n) }
}

impl __wrap_iter_TypeAlias_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TypeAlias { self.__i_.offset(__n) }
}

impl __wrap_iter_TypeChecker_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TypeChecker { self.__i_.offset(__n) }
}

impl __wrap_iter_TypeConstraint_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TypeConstraint { self.__i_.offset(__n) }
}

impl __wrap_iter_TypeExpression_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut TypeExpression { self.__i_.offset(__n) }
}

impl __wrap_iter_TypeswitchCase_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut TypeswitchCase { self.__i_.offset(__n) }
}

impl __wrap_iter_Value_ptr_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut *mut Value { self.__i_.offset(__n) }
}

impl __wrap_iter_VisitResult_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut VisitResult { self.__i_.offset(__n) }
}

impl __wrap_iter_Parameter_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut Function_Parameter { self.__i_.offset(__n) }
}

impl __wrap_iter_JsonValue_ptr {
    #[inline]
    pub unsafe fn op_index(self, __n: isize) -> *mut JsonValue { self.__i_.offset(__n) }
}

impl __wrap_iter_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const JsonObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *const JsonObject) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_f61e {
    #[inline]
    pub unsafe fn new(__x: *const optional_const_Type_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_pair_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_pair_string_string_ptr_c9569(__x: *const pair_string_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_1bdd {
    #[inline]
    pub unsafe fn new(__x: *const pair_GenericCallable_ptr_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_79576(__x: *const string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_c260 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_AggregateType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_b1b7 {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_BitFieldStructType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_unique_ptr_Declarable_ptr {
    #[inline]
    pub unsafe fn new(__x: *const unique_ptr_Declarable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_AggregateType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const AggregateType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BitField_ptr {
    #[inline]
    pub unsafe fn new(__x: *const BitField) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BuiltinPointerType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const BuiltinPointerType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_BuiltinPointerType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *const BuiltinPointerType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ClassFieldExpression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ClassType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const ClassType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_ConditionalAnnotation_ptr {
    #[inline]
    pub unsafe fn new(__x: *const ConditionalAnnotation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Entry_ptr {
    #[inline]
    pub unsafe fn new(__x: *const EnumDescription_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn new_ExternMacro_ptr_ptr(__x: *mut *const ExternMacro) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Field_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Field) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_GenericParameter_ptr {
    #[inline]
    pub unsafe fn new(__x: *const GenericParameter) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Instruction_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Instruction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Item_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const Item) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_LabelAndTypes_ptr {
    #[inline]
    pub unsafe fn new(__x: *const LabelAndTypes) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_LabelDeclaration_ptr {
    #[inline]
    pub unsafe fn new(__x: *const LabelDeclaration) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_NameAndExpression_ptr {
    #[inline]
    pub unsafe fn new(__x: *const NameAndExpression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Signature_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Signature) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TorqueMessage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *const Type) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *const Type) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_VisitResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *const VisitResult) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Parameter_ptr {
    #[inline]
    pub unsafe fn new(__x: *const Function_Parameter) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TemplateParameter_ptr {
    #[inline]
    pub unsafe fn new(__x: *const TemplateParameter) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *const JsonValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_optional_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut optional_const_Type_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_pair_string_string_ptr_b2a50(__x: *mut pair_string_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut pair_string_JsonValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_7ea2 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_GenericCallable_ptr_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_4f69 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_SourcePosition_SourcePosition) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_de06 {
    #[inline]
    pub unsafe fn new(__x: *mut pair_TorqueMacro_ptr_SourceId) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_38487(__x: *mut string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_InstanceTypeTree_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_InstanceTypeTree) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_AggregateType_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_AggregateType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_AstNode_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_AstNode) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_0e57 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Binding_LocalLabel) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_eb91 {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Binding_LocalValue) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_d8cd {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_BitFieldStructType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Declarable_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Declarable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Namespace_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Namespace) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Rule_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Rule) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Symbol_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Symbol) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_unique_ptr_Type_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut unique_ptr_Type) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_string_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_string) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_vector_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut vector_Declaration_ptr) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_new_usize_ptr_a46b9(__x: *mut usize) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Annotation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Annotation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Binding_LocalLabel_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Binding_LocalLabel) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BitField_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BitField) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_BitFieldDeclaration_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut BitFieldDeclaration) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Block) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Block) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Builtin_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Builtin) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ClassFieldExpression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ConditionalAnnotation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ConditionalAnnotation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Declarable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Declarable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Declarable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Declarable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Declaration) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Declaration) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_DefinitionLocation_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut DefinitionLocation) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EnumDescription_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EnumDescription) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Entry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EnumDescription_Entry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_EnumEntry_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut EnumEntry) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Expression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Field_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Field) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GenericCallable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut GenericCallable) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GenericParameter_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GenericParameter) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_GenericType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut GenericType) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_KytheInlineMetadata_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut GlobalContext_KytheInlineMetadata) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Identifier) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Identifier) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Instruction_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Instruction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Item_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Item) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LabelAndTypes_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LabelAndTypes) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_LabelDeclaration_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut LabelDeclaration) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Macro_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Macro) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_MatchedInput_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut MatchedInput) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Method_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Method) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Method_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Method) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_NameAndExpression_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut NameAndExpression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_NameAndTypeExpression_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut NameAndTypeExpression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Namespace_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Namespace) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ObjectSlotKind_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ObjectSlotKind) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_ParseResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut ParseResult) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_RuntimeFunction_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut RuntimeFunction) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Signature_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Signature) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SourceId_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SourceId) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_SourcePosition_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut SourcePosition) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Statement) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut Statement) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_StructFieldExpression_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut StructFieldExpression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Symbol_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Symbol) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TorqueCompilationUnit_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TorqueCompilationUnit) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn __Cr_new_TorqueMessage_ptr_9eb0f(__x: *mut TorqueMessage) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TryHandler_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TryHandler) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TypeAlias_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TypeAlias) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TypeChecker_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TypeChecker) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TypeConstraint_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TypeConstraint) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TypeExpression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut TypeExpression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_const_TypeExpression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *const *mut TypeExpression) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_TypeswitchCase_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut TypeswitchCase) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Value_ptr_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut *mut Value) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_VisitResult_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut VisitResult) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_Parameter_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut Function_Parameter) -> Self { Self { __i_: __x } }
}

impl __wrap_iter_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__x: *mut JsonValue) -> Self { Self { __i_: __x } }
}

#[inline]
pub unsafe fn op_eq___wrap_iter_usize_ptr_ref(p1: __wrap_iter_usize_ptr, p2: __wrap_iter_usize_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_string_ptr_ref(
    p1: __wrap_iter_const_string_ptr,
    p2: __wrap_iter_const_string_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_ClassFieldExpression_ptr_ref(
    p1: __wrap_iter_ClassFieldExpression_ptr,
    p2: __wrap_iter_ClassFieldExpression_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Field_ptr_ref(p1: __wrap_iter_Field_ptr, p2: __wrap_iter_Field_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Item_ptr_ptr_ref(p1: __wrap_iter_Item_ptr_ptr, p2: __wrap_iter_Item_ptr_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Type_ptr_ptr_ref(p1: __wrap_iter_Type_ptr_ptr, p2: __wrap_iter_Type_ptr_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_i8_ptr_ref(p1: __wrap_iter_i8_ptr, p2: __wrap_iter_i8_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_Block_ptr_ptr_ref(
    p1: __wrap_iter_Block_ptr_ptr,
    p2: __wrap_iter_Block_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq(p1: __wrap_iter_f61e, p2: __wrap_iter_f61e) -> bool { p1.__i_ == p2.__i_ }

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Type_ptr_ptr_ref(
    p1: __wrap_iter_const_Type_ptr_ptr,
    p2: __wrap_iter_const_Type_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_DefinitionLocation_ptr_ref(
    p1: __wrap_iter_DefinitionLocation_ptr,
    p2: __wrap_iter_DefinitionLocation_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_ExternMacro_ptr_ptr_ref(
    p1: __wrap_iter_ExternMacro_ptr_ptr,
    p2: __wrap_iter_ExternMacro_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Block_ptr_ptr_ref(
    p1: __wrap_iter_const_Block_ptr_ptr,
    p2: __wrap_iter_const_Block_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Method_ptr_ptr_ref(
    p1: __wrap_iter_const_Method_ptr_ptr,
    p2: __wrap_iter_const_Method_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_i8_ptr_ref(p1: __wrap_iter_const_i8_ptr, p2: __wrap_iter_const_i8_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_const_Parameter_ptr_ref(
    p1: __wrap_iter_const_Parameter_ptr,
    p2: __wrap_iter_const_Parameter_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_string_ptr_ref(p1: __wrap_iter_string_ptr, p2: __wrap_iter_string_ptr) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq___wrap_iter_AggregateType_ptr_ptr_ref(
    p1: __wrap_iter_AggregateType_ptr_ptr,
    p2: __wrap_iter_AggregateType_ptr_ptr,
) -> bool {
    p1.__i_ == p2.__i_
}

#[inline]
pub unsafe fn op_eq_string_ptr(__x: __wrap_iter_const_string_ptr, __y: __wrap_iter_string_ptr) -> bool {
    __x.__i_ == __y.__i_ as *const string
}

#[inline]
pub unsafe fn op_cmp_AggregateType_ptr_ptr(
    __x: __wrap_iter_AggregateType_ptr_ptr,
    __y: __wrap_iter_AggregateType_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_Item_ptr_ptr(__x: __wrap_iter_Item_ptr_ptr, __y: __wrap_iter_Item_ptr_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_string_ptr(__x: __wrap_iter_string_ptr, __y: __wrap_iter_string_ptr) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_cmp_const_Block_ptr_ptr(
    __x: __wrap_iter_const_Block_ptr_ptr,
    __y: __wrap_iter_const_Block_ptr_ptr,
) -> strong_ordering {
    if __x.__i_ < __y.__i_ {
        strong_ordering::less
    } else if __x.__i_ > __y.__i_ {
        strong_ordering::greater
    } else {
        strong_ordering::equal
    }
}

#[inline]
pub unsafe fn op_sub_const_i8_ptr(__x: __wrap_iter_const_i8_ptr, __y: __wrap_iter_const_i8_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_JsonObject_ptr_ptr(
    __x: __wrap_iter_const_JsonObject_ptr_ptr,
    __y: __wrap_iter_JsonObject_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_string_ptr(__x: __wrap_iter_const_string_ptr, __y: __wrap_iter_const_string_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_ExternMacro_ptr_ptr(
    __x: __wrap_iter_ExternMacro_ptr_ptr,
    __y: __wrap_iter_ExternMacro_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Field_ptr(__x: __wrap_iter_const_Field_ptr, __y: __wrap_iter_const_Field_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Type_ptr_ptr(__x: __wrap_iter_const_Type_ptr_ptr, __y: __wrap_iter_Type_ptr_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Type_ptr_ptr(
    __x: __wrap_iter_const_Type_ptr_ptr,
    __y: __wrap_iter_const_Type_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_string_ptr(__x: __wrap_iter_string_ptr, __y: __wrap_iter_string_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_string_ptr___wrap_iter_const_string_ptr_ref(
    __x: __wrap_iter_const_string_ptr,
    __y: __wrap_iter_string_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Block_ptr_ptr(__x: __wrap_iter_const_Block_ptr_ptr, __y: __wrap_iter_Block_ptr_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_const_Block_ptr_ptr(
    __x: __wrap_iter_const_Block_ptr_ptr,
    __y: __wrap_iter_const_Block_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Declaration_ptr_ptr___wrap_iter_const_Declaration_ptr_ptr_ref(
    __x: __wrap_iter_const_Declaration_ptr_ptr,
    __y: __wrap_iter_Declaration_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Declaration_ptr_ptr(
    __x: __wrap_iter_Declaration_ptr_ptr,
    __y: __wrap_iter_Declaration_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Field_ptr(__x: __wrap_iter_const_Field_ptr, __y: __wrap_iter_Field_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Identifier_ptr_ptr(
    __x: __wrap_iter_const_Identifier_ptr_ptr,
    __y: __wrap_iter_Identifier_ptr_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Instruction_ptr(__x: __wrap_iter_Instruction_ptr, __y: __wrap_iter_Instruction_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_Instruction_ptr___wrap_iter_const_Instruction_ptr_ref(
    __x: __wrap_iter_const_Instruction_ptr,
    __y: __wrap_iter_Instruction_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_TypeChecker_ptr(__x: __wrap_iter_TypeChecker_ptr, __y: __wrap_iter_TypeChecker_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_TypeChecker_ptr___wrap_iter_const_TypeChecker_ptr_ref(
    __x: __wrap_iter_const_TypeChecker_ptr,
    __y: __wrap_iter_TypeChecker_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_VisitResult_ptr___wrap_iter_const_VisitResult_ptr_ref(
    __x: __wrap_iter_const_VisitResult_ptr,
    __y: __wrap_iter_VisitResult_ptr,
) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}

#[inline]
pub unsafe fn op_sub_VisitResult_ptr(__x: __wrap_iter_VisitResult_ptr, __y: __wrap_iter_VisitResult_ptr) -> isize {
    rt::ptr_diff(__x.__i_, __y.__i_)
}
