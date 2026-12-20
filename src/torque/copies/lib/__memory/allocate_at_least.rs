//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocate_at_least.h

use crate::lib::__memory::allocate_at_least::{
    __allocation_result_pair_string_string_ptr, __allocation_result_string_ptr, __allocation_result_string_ptr_ptr,
    __allocation_result_usize_ptr,
};
use crate::lib::__memory::allocator::{
    allocator_pair_string_string, allocator_string, allocator_string_ptr, allocator_usize,
};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_6962, allocator_Annotation, allocator_Binding_LocalLabel_ptr, allocator_BitField,
    allocator_BitFieldDeclaration, allocator_Block_ptr, allocator_Block_ptr_ptr, allocator_Builtin_ptr,
    allocator_ClassFieldExpression, allocator_ConditionalAnnotation, allocator_Declarable_ptr,
    allocator_Declaration_ptr, allocator_DefinitionLocation, allocator_Entry, allocator_EnumDescription,
    allocator_EnumEntry, allocator_Expression_ptr, allocator_Field, allocator_GenericCallable_ptr,
    allocator_GenericParameter, allocator_GenericType_ptr, allocator_Identifier_ptr, allocator_Instruction,
    allocator_Item, allocator_JsonValue, allocator_KytheInlineMetadata, allocator_LabelAndTypes,
    allocator_LabelDeclaration, allocator_Macro_ptr, allocator_MatchedInput, allocator_Method_ptr,
    allocator_NameAndExpression, allocator_NameAndTypeExpression, allocator_Namespace_ptr, allocator_ObjectSlotKind,
    allocator_Parameter, allocator_ParseResult, allocator_RuntimeFunction_ptr, allocator_Signature, allocator_SourceId,
    allocator_SourcePosition, allocator_Statement_ptr, allocator_StructFieldExpression, allocator_Symbol_ptr,
    allocator_TemplateParameter, allocator_TorqueMessage, allocator_TryHandler_ptr, allocator_TypeAlias_ptr,
    allocator_TypeChecker, allocator_TypeConstraint, allocator_TypeExpression_ptr, allocator_TypeswitchCase,
    allocator_Value_ptr, allocator_VisitResult, allocator_const_AggregateType_ptr,
    allocator_const_BuiltinPointerType_ptr, allocator_const_ClassType_ptr, allocator_const_ExternMacro_ptr,
    allocator_const_Item_ptr, allocator_const_JsonObject_ptr, allocator_const_Type_ptr,
    allocator_optional_const_Type_ptr, allocator_pair_GenericCallable_ptr_string,
    allocator_pair_TorqueMacro_ptr_SourceId, allocator_pair_string_JsonValue, allocator_unique_ptr_AggregateType,
    allocator_unique_ptr_AstNode, allocator_unique_ptr_Binding_LocalLabel, allocator_unique_ptr_Binding_LocalValue,
    allocator_unique_ptr_BitFieldStructType, allocator_unique_ptr_Declarable, allocator_unique_ptr_InstanceTypeTree,
    allocator_unique_ptr_Namespace, allocator_unique_ptr_Rule, allocator_unique_ptr_Symbol, allocator_unique_ptr_Type,
    allocator_vector_Declaration_ptr, allocator_vector_string,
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
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_JsonObject_ptr_ptr {
    pub ptr: *mut *const JsonObject,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_AggregateType_ptr_ptr {
    pub ptr: *mut *const AggregateType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BuiltinPointerType_ptr_ptr {
    pub ptr: *mut *const BuiltinPointerType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ClassType_ptr_ptr {
    pub ptr: *mut *const ClassType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ExternMacro_ptr_ptr {
    pub ptr: *mut *const ExternMacro,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Item_ptr_ptr {
    pub ptr: *mut *const Item,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Type_ptr_ptr {
    pub ptr: *mut *const Type,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_optional_const_Type_ptr_ptr {
    pub ptr: *mut optional_const_Type_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_pair_string_JsonValue_ptr {
    pub ptr: *mut pair_string_JsonValue,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_b425 {
    pub ptr: *mut pair_GenericCallable_ptr_string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_9197 {
    pub ptr: *mut pair_SourcePosition_SourcePosition,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ed0a {
    pub ptr: *mut pair_TorqueMacro_ptr_SourceId,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_InstanceTypeTree_ptr {
    pub ptr: *mut unique_ptr_InstanceTypeTree,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_AggregateType_ptr {
    pub ptr: *mut unique_ptr_AggregateType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_AstNode_ptr {
    pub ptr: *mut unique_ptr_AstNode,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_90cc {
    pub ptr: *mut unique_ptr_Binding_LocalLabel,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_f09e {
    pub ptr: *mut unique_ptr_Binding_LocalValue,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_6e04 {
    pub ptr: *mut unique_ptr_BitFieldStructType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Declarable_ptr {
    pub ptr: *mut unique_ptr_Declarable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Namespace_ptr {
    pub ptr: *mut unique_ptr_Namespace,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Rule_ptr {
    pub ptr: *mut unique_ptr_Rule,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Symbol_ptr {
    pub ptr: *mut unique_ptr_Symbol,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_unique_ptr_Type_ptr {
    pub ptr: *mut unique_ptr_Type,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_string_ptr {
    pub ptr: *mut vector_string,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_vector_Declaration_ptr_ptr {
    pub ptr: *mut vector_Declaration_ptr,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Annotation_ptr {
    pub ptr: *mut Annotation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Binding_LocalLabel_ptr_ptr {
    pub ptr: *mut *mut Binding_LocalLabel,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BitField_ptr {
    pub ptr: *mut BitField,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_BitFieldDeclaration_ptr {
    pub ptr: *mut BitFieldDeclaration,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Block_ptr_ptr_ptr {
    pub ptr: *mut *mut *mut Block,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Block_ptr_ptr {
    pub ptr: *mut *mut Block,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Builtin_ptr_ptr {
    pub ptr: *mut *mut Builtin,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ClassFieldExpression_ptr {
    pub ptr: *mut ClassFieldExpression,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ConditionalAnnotation_ptr {
    pub ptr: *mut ConditionalAnnotation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Declarable_ptr_ptr {
    pub ptr: *mut *mut Declarable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Declaration_ptr_ptr {
    pub ptr: *mut *mut Declaration,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_DefinitionLocation_ptr {
    pub ptr: *mut DefinitionLocation,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EnumDescription_ptr {
    pub ptr: *mut EnumDescription,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Entry_ptr {
    pub ptr: *mut EnumDescription_Entry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_EnumEntry_ptr {
    pub ptr: *mut EnumEntry,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Expression_ptr_ptr {
    pub ptr: *mut *mut Expression,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Field_ptr {
    pub ptr: *mut Field,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GenericCallable_ptr_ptr {
    pub ptr: *mut *mut GenericCallable,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GenericParameter_ptr {
    pub ptr: *mut GenericParameter,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_GenericType_ptr_ptr {
    pub ptr: *mut *mut GenericType,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_KytheInlineMetadata_ptr {
    pub ptr: *mut GlobalContext_KytheInlineMetadata,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Identifier_ptr_ptr {
    pub ptr: *mut *mut Identifier,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Instruction_ptr {
    pub ptr: *mut Instruction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Item_ptr {
    pub ptr: *mut Item,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LabelAndTypes_ptr {
    pub ptr: *mut LabelAndTypes,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_LabelDeclaration_ptr {
    pub ptr: *mut LabelDeclaration,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Macro_ptr_ptr {
    pub ptr: *mut *mut Macro,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_MatchedInput_ptr {
    pub ptr: *mut MatchedInput,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Method_ptr_ptr {
    pub ptr: *mut *mut Method,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NameAndExpression_ptr {
    pub ptr: *mut NameAndExpression,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_NameAndTypeExpression_ptr {
    pub ptr: *mut NameAndTypeExpression,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Namespace_ptr_ptr {
    pub ptr: *mut *mut Namespace,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ObjectSlotKind_ptr {
    pub ptr: *mut ObjectSlotKind,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_ParseResult_ptr {
    pub ptr: *mut ParseResult,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_RuntimeFunction_ptr_ptr {
    pub ptr: *mut *mut RuntimeFunction,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Signature_ptr {
    pub ptr: *mut Signature,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SourceId_ptr {
    pub ptr: *mut SourceId,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_SourcePosition_ptr {
    pub ptr: *mut SourcePosition,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Statement_ptr_ptr {
    pub ptr: *mut *mut Statement,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_StructFieldExpression_ptr {
    pub ptr: *mut StructFieldExpression,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Symbol_ptr_ptr {
    pub ptr: *mut *mut Symbol,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TorqueMessage_ptr {
    pub ptr: *mut TorqueMessage,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TryHandler_ptr_ptr {
    pub ptr: *mut *mut TryHandler,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TypeAlias_ptr_ptr {
    pub ptr: *mut *mut TypeAlias,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TypeChecker_ptr {
    pub ptr: *mut TypeChecker,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TypeConstraint_ptr {
    pub ptr: *mut TypeConstraint,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TypeExpression_ptr_ptr {
    pub ptr: *mut *mut TypeExpression,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TypeswitchCase_ptr {
    pub ptr: *mut TypeswitchCase,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Value_ptr_ptr {
    pub ptr: *mut *mut Value,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_VisitResult_ptr {
    pub ptr: *mut VisitResult,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_Parameter_ptr {
    pub ptr: *mut Function_Parameter,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_TemplateParameter_ptr {
    pub ptr: *mut TemplateParameter,
    pub count: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __allocation_result_JsonValue_ptr {
    pub ptr: *mut JsonValue,
    pub count: usize,
}

impl __allocation_result_JsonObject_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const JsonObject, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_AggregateType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const AggregateType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BuiltinPointerType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const BuiltinPointerType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ClassType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const ClassType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ExternMacro_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const ExternMacro, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Item_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const Item, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *const Type, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_optional_const_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut optional_const_Type_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_pair_string_string_ptr_usize_bcf0f(__ptr: *mut pair_string_string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_pair_string_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_string_JsonValue, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_b425 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_GenericCallable_ptr_string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_9197 {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_SourcePosition_SourcePosition, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_ed0a {
    #[inline]
    pub unsafe fn new(__ptr: *mut pair_TorqueMacro_ptr_SourceId, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ptr_usize_0d032(__ptr: *mut *mut string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_usize_052d3(__ptr: *mut string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_InstanceTypeTree_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_InstanceTypeTree, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_AggregateType_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_AggregateType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_AstNode_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_AstNode, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_90cc {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Binding_LocalLabel, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_f09e {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Binding_LocalValue, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_6e04 {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_BitFieldStructType, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_unique_ptr_Declarable_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Declarable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Namespace_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Namespace, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Rule_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Rule, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Symbol_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Symbol, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_unique_ptr_Type_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut unique_ptr_Type, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_vector_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_vector_string_ptr_usize_4acca(__ptr: *mut vector_string, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_vector_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut vector_Declaration_ptr, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_usize_ptr {
    #[inline]
    pub unsafe fn __Cr_new_usize_ptr_usize_a8fa4(__ptr: *mut usize, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Annotation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Annotation, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Binding_LocalLabel_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Binding_LocalLabel, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_BitField_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BitField, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_BitFieldDeclaration_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut BitFieldDeclaration, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Block_ptr_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut *mut Block, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Block, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Builtin_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Builtin, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ClassFieldExpression_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ClassFieldExpression, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ConditionalAnnotation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ConditionalAnnotation, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Declarable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Declarable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Declaration_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Declaration, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_DefinitionLocation_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut DefinitionLocation, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EnumDescription_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EnumDescription, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Entry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EnumDescription_Entry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_EnumEntry_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut EnumEntry, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Expression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Expression, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Field_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Field, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_GenericCallable_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut GenericCallable, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_GenericParameter_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GenericParameter, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_GenericType_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut GenericType, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_KytheInlineMetadata_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut GlobalContext_KytheInlineMetadata, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_Identifier_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Identifier, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Instruction_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Instruction, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Item_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Item, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LabelAndTypes_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LabelAndTypes, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_LabelDeclaration_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut LabelDeclaration, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Macro_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Macro, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_MatchedInput_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut MatchedInput, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Method_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Method, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_NameAndExpression_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut NameAndExpression, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_NameAndTypeExpression_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut NameAndTypeExpression, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Namespace_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Namespace, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ObjectSlotKind_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ObjectSlotKind, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_ParseResult_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut ParseResult, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_RuntimeFunction_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut RuntimeFunction, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Signature_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Signature, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SourceId_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SourceId, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_SourcePosition_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut SourcePosition, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Statement, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_StructFieldExpression_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut StructFieldExpression, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Symbol_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_Symbol_ptr_ptr_usize_4a991(__ptr: *mut *mut Symbol, __count: usize) -> Self {
        Self { ptr: __ptr, count: __count }
    }
}

impl __allocation_result_TorqueMessage_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TorqueMessage, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TryHandler_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TryHandler, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TypeAlias_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TypeAlias, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TypeChecker_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TypeChecker, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TypeConstraint_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TypeConstraint, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TypeExpression_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut TypeExpression, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TypeswitchCase_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TypeswitchCase, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Value_ptr_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut *mut Value, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_VisitResult_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut VisitResult, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_Parameter_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut Function_Parameter, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_TemplateParameter_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut TemplateParameter, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

impl __allocation_result_JsonValue_ptr {
    #[inline]
    pub unsafe fn new(__ptr: *mut JsonValue, __count: usize) -> Self { Self { ptr: __ptr, count: __count } }
}

#[inline]
pub unsafe fn __allocate_at_least_3dcb(
    __alloc: *mut allocator_const_JsonObject_ptr,
    __n: usize,
) -> __allocation_result_JsonObject_ptr_ptr {
    __allocation_result_JsonObject_ptr_ptr::new(allocator_const_JsonObject_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d2e4(
    __alloc: *mut allocator_const_AggregateType_ptr,
    __n: usize,
) -> __allocation_result_AggregateType_ptr_ptr {
    __allocation_result_AggregateType_ptr_ptr::new(allocator_const_AggregateType_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c33b(
    __alloc: *mut allocator_const_BuiltinPointerType_ptr,
    __n: usize,
) -> __allocation_result_BuiltinPointerType_ptr_ptr {
    __allocation_result_BuiltinPointerType_ptr_ptr::new(
        allocator_const_BuiltinPointerType_ptr::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_da13(
    __alloc: *mut allocator_const_ClassType_ptr,
    __n: usize,
) -> __allocation_result_ClassType_ptr_ptr {
    __allocation_result_ClassType_ptr_ptr::new(allocator_const_ClassType_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a9b0(
    __alloc: *mut allocator_const_ExternMacro_ptr,
    __n: usize,
) -> __allocation_result_ExternMacro_ptr_ptr {
    __allocation_result_ExternMacro_ptr_ptr::new(allocator_const_ExternMacro_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7885(
    __alloc: *mut allocator_const_Item_ptr,
    __n: usize,
) -> __allocation_result_Item_ptr_ptr {
    __allocation_result_Item_ptr_ptr::new(allocator_const_Item_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_db4b(
    __alloc: *mut allocator_const_Type_ptr,
    __n: usize,
) -> __allocation_result_Type_ptr_ptr {
    __allocation_result_Type_ptr_ptr::new(allocator_const_Type_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_13f7(
    __alloc: *mut allocator_optional_const_Type_ptr,
    __n: usize,
) -> __allocation_result_optional_const_Type_ptr_ptr {
    __allocation_result_optional_const_Type_ptr_ptr::new(allocator_optional_const_Type_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_427f(
    __alloc: *mut allocator_pair_string_string,
    __n: usize,
) -> __allocation_result_pair_string_string_ptr {
    __allocation_result_pair_string_string_ptr::__Cr_new_pair_string_string_ptr_usize_bcf0f(
        allocator_pair_string_string::__Cr_allocate_usize_52114(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e7c6(
    __alloc: *mut allocator_pair_string_JsonValue,
    __n: usize,
) -> __allocation_result_pair_string_JsonValue_ptr {
    __allocation_result_pair_string_JsonValue_ptr::new(allocator_pair_string_JsonValue::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_58e2(
    __alloc: *mut allocator_pair_GenericCallable_ptr_string,
    __n: usize,
) -> __allocation_result_b425 {
    __allocation_result_b425::new(allocator_pair_GenericCallable_ptr_string::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1ab9(__alloc: *mut allocator_6962, __n: usize) -> __allocation_result_9197 {
    __allocation_result_9197::new(allocator_6962::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b9df(
    __alloc: *mut allocator_pair_TorqueMacro_ptr_SourceId,
    __n: usize,
) -> __allocation_result_ed0a {
    __allocation_result_ed0a::new(allocator_pair_TorqueMacro_ptr_SourceId::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e182(
    __alloc: *mut allocator_string_ptr,
    __n: usize,
) -> __allocation_result_string_ptr_ptr {
    __allocation_result_string_ptr_ptr::__Cr_new_string_ptr_ptr_usize_0d032(
        allocator_string_ptr::__Cr_allocate_usize_19a63(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_string_bb20(
    __alloc: *mut allocator_string,
    __n: usize,
) -> __allocation_result_string_ptr {
    __allocation_result_string_ptr::__Cr_new_string_ptr_usize_052d3(
        allocator_string::__Cr_allocate_usize_c4c42(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_e70f(
    __alloc: *mut allocator_unique_ptr_InstanceTypeTree,
    __n: usize,
) -> __allocation_result_unique_ptr_InstanceTypeTree_ptr {
    __allocation_result_unique_ptr_InstanceTypeTree_ptr::new(
        allocator_unique_ptr_InstanceTypeTree::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_6440(
    __alloc: *mut allocator_unique_ptr_AggregateType,
    __n: usize,
) -> __allocation_result_unique_ptr_AggregateType_ptr {
    __allocation_result_unique_ptr_AggregateType_ptr::new(
        allocator_unique_ptr_AggregateType::allocate(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_8561(
    __alloc: *mut allocator_unique_ptr_AstNode,
    __n: usize,
) -> __allocation_result_unique_ptr_AstNode_ptr {
    __allocation_result_unique_ptr_AstNode_ptr::new(allocator_unique_ptr_AstNode::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_079f(
    __alloc: *mut allocator_unique_ptr_Binding_LocalLabel,
    __n: usize,
) -> __allocation_result_90cc {
    __allocation_result_90cc::new(allocator_unique_ptr_Binding_LocalLabel::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5650(
    __alloc: *mut allocator_unique_ptr_Binding_LocalValue,
    __n: usize,
) -> __allocation_result_f09e {
    __allocation_result_f09e::new(allocator_unique_ptr_Binding_LocalValue::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_86ee(
    __alloc: *mut allocator_unique_ptr_BitFieldStructType,
    __n: usize,
) -> __allocation_result_6e04 {
    __allocation_result_6e04::new(allocator_unique_ptr_BitFieldStructType::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_4117(
    __alloc: *mut allocator_unique_ptr_Declarable,
    __n: usize,
) -> __allocation_result_unique_ptr_Declarable_ptr {
    __allocation_result_unique_ptr_Declarable_ptr::new(allocator_unique_ptr_Declarable::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ffd0(
    __alloc: *mut allocator_unique_ptr_Namespace,
    __n: usize,
) -> __allocation_result_unique_ptr_Namespace_ptr {
    __allocation_result_unique_ptr_Namespace_ptr::new(allocator_unique_ptr_Namespace::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d478(
    __alloc: *mut allocator_unique_ptr_Rule,
    __n: usize,
) -> __allocation_result_unique_ptr_Rule_ptr {
    __allocation_result_unique_ptr_Rule_ptr::new(allocator_unique_ptr_Rule::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c560(
    __alloc: *mut allocator_unique_ptr_Symbol,
    __n: usize,
) -> __allocation_result_unique_ptr_Symbol_ptr {
    __allocation_result_unique_ptr_Symbol_ptr::new(allocator_unique_ptr_Symbol::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ccb9(
    __alloc: *mut allocator_unique_ptr_Type,
    __n: usize,
) -> __allocation_result_unique_ptr_Type_ptr {
    __allocation_result_unique_ptr_Type_ptr::new(allocator_unique_ptr_Type::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3060(
    __alloc: *mut allocator_vector_string,
    __n: usize,
) -> __allocation_result_vector_string_ptr {
    __allocation_result_vector_string_ptr::__Cr_new_vector_string_ptr_usize_4acca(
        allocator_vector_string::__Cr_allocate_usize_8af99(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_8104(
    __alloc: *mut allocator_vector_Declaration_ptr,
    __n: usize,
) -> __allocation_result_vector_Declaration_ptr_ptr {
    __allocation_result_vector_Declaration_ptr_ptr::new(allocator_vector_Declaration_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_usize_ac25(
    __alloc: *mut allocator_usize,
    __n: usize,
) -> __allocation_result_usize_ptr {
    __allocation_result_usize_ptr::__Cr_new_usize_ptr_usize_a8fa4(
        allocator_usize::__Cr_allocate_usize_6a4a4(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_9bd1(
    __alloc: *mut allocator_Annotation,
    __n: usize,
) -> __allocation_result_Annotation_ptr {
    __allocation_result_Annotation_ptr::new(allocator_Annotation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ae27(
    __alloc: *mut allocator_Binding_LocalLabel_ptr,
    __n: usize,
) -> __allocation_result_Binding_LocalLabel_ptr_ptr {
    __allocation_result_Binding_LocalLabel_ptr_ptr::new(allocator_Binding_LocalLabel_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2fb9(
    __alloc: *mut allocator_BitField,
    __n: usize,
) -> __allocation_result_BitField_ptr {
    __allocation_result_BitField_ptr::new(allocator_BitField::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_7b8d(
    __alloc: *mut allocator_BitFieldDeclaration,
    __n: usize,
) -> __allocation_result_BitFieldDeclaration_ptr {
    __allocation_result_BitFieldDeclaration_ptr::new(allocator_BitFieldDeclaration::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_2d70(
    __alloc: *mut allocator_Block_ptr_ptr,
    __n: usize,
) -> __allocation_result_Block_ptr_ptr_ptr {
    __allocation_result_Block_ptr_ptr_ptr::new(allocator_Block_ptr_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c973(
    __alloc: *mut allocator_Block_ptr,
    __n: usize,
) -> __allocation_result_Block_ptr_ptr {
    __allocation_result_Block_ptr_ptr::new(allocator_Block_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c733(
    __alloc: *mut allocator_Builtin_ptr,
    __n: usize,
) -> __allocation_result_Builtin_ptr_ptr {
    __allocation_result_Builtin_ptr_ptr::new(allocator_Builtin_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_24ba(
    __alloc: *mut allocator_ClassFieldExpression,
    __n: usize,
) -> __allocation_result_ClassFieldExpression_ptr {
    __allocation_result_ClassFieldExpression_ptr::new(allocator_ClassFieldExpression::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_cc60(
    __alloc: *mut allocator_ConditionalAnnotation,
    __n: usize,
) -> __allocation_result_ConditionalAnnotation_ptr {
    __allocation_result_ConditionalAnnotation_ptr::new(allocator_ConditionalAnnotation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e627(
    __alloc: *mut allocator_Declarable_ptr,
    __n: usize,
) -> __allocation_result_Declarable_ptr_ptr {
    __allocation_result_Declarable_ptr_ptr::new(allocator_Declarable_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8dc6(
    __alloc: *mut allocator_Declaration_ptr,
    __n: usize,
) -> __allocation_result_Declaration_ptr_ptr {
    __allocation_result_Declaration_ptr_ptr::new(allocator_Declaration_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_81c3(
    __alloc: *mut allocator_DefinitionLocation,
    __n: usize,
) -> __allocation_result_DefinitionLocation_ptr {
    __allocation_result_DefinitionLocation_ptr::new(allocator_DefinitionLocation::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Entry_de42(
    __alloc: *mut allocator_Entry,
    __n: usize,
) -> __allocation_result_Entry_ptr {
    __allocation_result_Entry_ptr::new(allocator_Entry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5ff9(
    __alloc: *mut allocator_EnumDescription,
    __n: usize,
) -> __allocation_result_EnumDescription_ptr {
    __allocation_result_EnumDescription_ptr::new(allocator_EnumDescription::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_ca7c(
    __alloc: *mut allocator_EnumEntry,
    __n: usize,
) -> __allocation_result_EnumEntry_ptr {
    __allocation_result_EnumEntry_ptr::new(allocator_EnumEntry::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5454(
    __alloc: *mut allocator_Expression_ptr,
    __n: usize,
) -> __allocation_result_Expression_ptr_ptr {
    __allocation_result_Expression_ptr_ptr::new(allocator_Expression_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Field_4c7d(
    __alloc: *mut allocator_Field,
    __n: usize,
) -> __allocation_result_Field_ptr {
    __allocation_result_Field_ptr::new(allocator_Field::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b186(
    __alloc: *mut allocator_GenericCallable_ptr,
    __n: usize,
) -> __allocation_result_GenericCallable_ptr_ptr {
    __allocation_result_GenericCallable_ptr_ptr::new(allocator_GenericCallable_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_702a(
    __alloc: *mut allocator_GenericParameter,
    __n: usize,
) -> __allocation_result_GenericParameter_ptr {
    __allocation_result_GenericParameter_ptr::new(allocator_GenericParameter::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_fe93(
    __alloc: *mut allocator_GenericType_ptr,
    __n: usize,
) -> __allocation_result_GenericType_ptr_ptr {
    __allocation_result_GenericType_ptr_ptr::new(allocator_GenericType_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_b100(
    __alloc: *mut allocator_KytheInlineMetadata,
    __n: usize,
) -> __allocation_result_KytheInlineMetadata_ptr {
    __allocation_result_KytheInlineMetadata_ptr::new(allocator_KytheInlineMetadata::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_8fac(
    __alloc: *mut allocator_Identifier_ptr,
    __n: usize,
) -> __allocation_result_Identifier_ptr_ptr {
    __allocation_result_Identifier_ptr_ptr::new(allocator_Identifier_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_67d5(
    __alloc: *mut allocator_Instruction,
    __n: usize,
) -> __allocation_result_Instruction_ptr {
    __allocation_result_Instruction_ptr::new(allocator_Instruction::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_allocator_Item_2d3c(
    __alloc: *mut allocator_Item,
    __n: usize,
) -> __allocation_result_Item_ptr {
    __allocation_result_Item_ptr::new(allocator_Item::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_bca9(
    __alloc: *mut allocator_LabelAndTypes,
    __n: usize,
) -> __allocation_result_LabelAndTypes_ptr {
    __allocation_result_LabelAndTypes_ptr::new(allocator_LabelAndTypes::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_714e(
    __alloc: *mut allocator_LabelDeclaration,
    __n: usize,
) -> __allocation_result_LabelDeclaration_ptr {
    __allocation_result_LabelDeclaration_ptr::new(allocator_LabelDeclaration::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c990(
    __alloc: *mut allocator_Macro_ptr,
    __n: usize,
) -> __allocation_result_Macro_ptr_ptr {
    __allocation_result_Macro_ptr_ptr::new(allocator_Macro_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_c004(
    __alloc: *mut allocator_MatchedInput,
    __n: usize,
) -> __allocation_result_MatchedInput_ptr {
    __allocation_result_MatchedInput_ptr::new(allocator_MatchedInput::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_790e(
    __alloc: *mut allocator_Method_ptr,
    __n: usize,
) -> __allocation_result_Method_ptr_ptr {
    __allocation_result_Method_ptr_ptr::new(allocator_Method_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d2a9(
    __alloc: *mut allocator_NameAndExpression,
    __n: usize,
) -> __allocation_result_NameAndExpression_ptr {
    __allocation_result_NameAndExpression_ptr::new(allocator_NameAndExpression::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0768(
    __alloc: *mut allocator_NameAndTypeExpression,
    __n: usize,
) -> __allocation_result_NameAndTypeExpression_ptr {
    __allocation_result_NameAndTypeExpression_ptr::new(allocator_NameAndTypeExpression::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_f638(
    __alloc: *mut allocator_Namespace_ptr,
    __n: usize,
) -> __allocation_result_Namespace_ptr_ptr {
    __allocation_result_Namespace_ptr_ptr::new(allocator_Namespace_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_baa3(
    __alloc: *mut allocator_ObjectSlotKind,
    __n: usize,
) -> __allocation_result_ObjectSlotKind_ptr {
    __allocation_result_ObjectSlotKind_ptr::new(allocator_ObjectSlotKind::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a8bf(
    __alloc: *mut allocator_ParseResult,
    __n: usize,
) -> __allocation_result_ParseResult_ptr {
    __allocation_result_ParseResult_ptr::new(allocator_ParseResult::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_a5a4(
    __alloc: *mut allocator_RuntimeFunction_ptr,
    __n: usize,
) -> __allocation_result_RuntimeFunction_ptr_ptr {
    __allocation_result_RuntimeFunction_ptr_ptr::new(allocator_RuntimeFunction_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0b41(
    __alloc: *mut allocator_Signature,
    __n: usize,
) -> __allocation_result_Signature_ptr {
    __allocation_result_Signature_ptr::new(allocator_Signature::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3a45(
    __alloc: *mut allocator_SourceId,
    __n: usize,
) -> __allocation_result_SourceId_ptr {
    __allocation_result_SourceId_ptr::new(allocator_SourceId::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_dd5f(
    __alloc: *mut allocator_SourcePosition,
    __n: usize,
) -> __allocation_result_SourcePosition_ptr {
    __allocation_result_SourcePosition_ptr::new(allocator_SourcePosition::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_9bf3(
    __alloc: *mut allocator_Statement_ptr,
    __n: usize,
) -> __allocation_result_Statement_ptr_ptr {
    __allocation_result_Statement_ptr_ptr::new(allocator_Statement_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_075e(
    __alloc: *mut allocator_StructFieldExpression,
    __n: usize,
) -> __allocation_result_StructFieldExpression_ptr {
    __allocation_result_StructFieldExpression_ptr::new(allocator_StructFieldExpression::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_0745(
    __alloc: *mut allocator_Symbol_ptr,
    __n: usize,
) -> __allocation_result_Symbol_ptr_ptr {
    __allocation_result_Symbol_ptr_ptr::__Cr_new_Symbol_ptr_ptr_usize_4a991(
        allocator_Symbol_ptr::__Cr_allocate_usize_af695(__alloc, __n),
        __n,
    )
}

#[inline]
pub unsafe fn __allocate_at_least_66b0(
    __alloc: *mut allocator_TorqueMessage,
    __n: usize,
) -> __allocation_result_TorqueMessage_ptr {
    __allocation_result_TorqueMessage_ptr::new(allocator_TorqueMessage::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_670c(
    __alloc: *mut allocator_TryHandler_ptr,
    __n: usize,
) -> __allocation_result_TryHandler_ptr_ptr {
    __allocation_result_TryHandler_ptr_ptr::new(allocator_TryHandler_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_88c0(
    __alloc: *mut allocator_TypeAlias_ptr,
    __n: usize,
) -> __allocation_result_TypeAlias_ptr_ptr {
    __allocation_result_TypeAlias_ptr_ptr::new(allocator_TypeAlias_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_3aa3(
    __alloc: *mut allocator_TypeChecker,
    __n: usize,
) -> __allocation_result_TypeChecker_ptr {
    __allocation_result_TypeChecker_ptr::new(allocator_TypeChecker::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_63f8(
    __alloc: *mut allocator_TypeConstraint,
    __n: usize,
) -> __allocation_result_TypeConstraint_ptr {
    __allocation_result_TypeConstraint_ptr::new(allocator_TypeConstraint::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_def3(
    __alloc: *mut allocator_TypeExpression_ptr,
    __n: usize,
) -> __allocation_result_TypeExpression_ptr_ptr {
    __allocation_result_TypeExpression_ptr_ptr::new(allocator_TypeExpression_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_69fd(
    __alloc: *mut allocator_TypeswitchCase,
    __n: usize,
) -> __allocation_result_TypeswitchCase_ptr {
    __allocation_result_TypeswitchCase_ptr::new(allocator_TypeswitchCase::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_d89e(
    __alloc: *mut allocator_Value_ptr,
    __n: usize,
) -> __allocation_result_Value_ptr_ptr {
    __allocation_result_Value_ptr_ptr::new(allocator_Value_ptr::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_5921(
    __alloc: *mut allocator_VisitResult,
    __n: usize,
) -> __allocation_result_VisitResult_ptr {
    __allocation_result_VisitResult_ptr::new(allocator_VisitResult::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_1079(
    __alloc: *mut allocator_Parameter,
    __n: usize,
) -> __allocation_result_Parameter_ptr {
    __allocation_result_Parameter_ptr::new(allocator_Parameter::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_e1a1(
    __alloc: *mut allocator_TemplateParameter,
    __n: usize,
) -> __allocation_result_TemplateParameter_ptr {
    __allocation_result_TemplateParameter_ptr::new(allocator_TemplateParameter::allocate(__alloc, __n), __n)
}

#[inline]
pub unsafe fn __allocate_at_least_6d5b(
    __alloc: *mut allocator_JsonValue,
    __n: usize,
) -> __allocation_result_JsonValue_ptr {
    __allocation_result_JsonValue_ptr::new(allocator_JsonValue::allocate(__alloc, __n), __n)
}
