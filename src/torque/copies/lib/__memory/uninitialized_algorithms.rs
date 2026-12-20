// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_17d7, _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__memory::allocator::{allocator_pair_string_string, allocator_string, allocator_usize};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string,
};
use crate::lib::__memory::pointer_traits::{__to_address_pair_string_string, __to_address_string};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::copy::{
    copy_0359, copy_208d, copy_3290, copy_338c, copy_38fd, copy_5387, copy_991f, copy_c0cd, copy_c4b5,
    copy_const_SourceId_ptr_SourceId_ptr, copy_const_Type_ptr_ptr_Type_ptr_ptr, copy_ea42, copy_f3af, copy_fa45,
    copy_faf7,
};
use crate::src::torque::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_0dca, __rewrap_iter_1d47, __rewrap_iter_1f39, __rewrap_iter_3976, __rewrap_iter_3f03,
    __rewrap_iter_4007, __rewrap_iter_59bd, __rewrap_iter_78a2, __rewrap_iter_7c9e, __rewrap_iter_8105,
    __rewrap_iter_9859, __rewrap_iter_Block_ptr_ptr_f1a4, __rewrap_iter_Field_ptr_1311,
    __rewrap_iter_Instruction_ptr_91d3, __rewrap_iter_SourceId_ptr_db97, __rewrap_iter_Symbol_ptr_ptr_19ac,
    __rewrap_iter_TypeChecker_ptr_79cc, __rewrap_iter_Type_ptr_ptr_4b5a, __rewrap_iter_VisitResult_ptr_5113,
    __rewrap_iter_a3d1, __rewrap_iter_c71b, __rewrap_iter_cbd2, __rewrap_iter_cfcd, __rewrap_iter_d52a,
    __rewrap_iter_string_ptr_e357, __unwrap_iter_0684, __unwrap_iter_1c3d, __unwrap_iter_39b1, __unwrap_iter_42fb,
    __unwrap_iter_5050, __unwrap_iter_50f1, __unwrap_iter_565a, __unwrap_iter_5a94, __unwrap_iter_6ecf,
    __unwrap_iter_7c48, __unwrap_iter_9561, __unwrap_iter_Block_ptr_ptr_26c3, __unwrap_iter_Field_ptr_44fe,
    __unwrap_iter_Instruction_ptr_c4c1, __unwrap_iter_SourceId_ptr_b31f, __unwrap_iter_Symbol_ptr_ptr_4467,
    __unwrap_iter_TypeChecker_ptr_e456, __unwrap_iter_Type_ptr_ptr_396e, __unwrap_iter_VisitResult_ptr_108b,
    __unwrap_iter_adcb, __unwrap_iter_dae5, __unwrap_iter_e61f, __unwrap_iter_eac9, __unwrap_iter_f1db,
    __unwrap_iter_string_ptr_8fdb,
};
use crate::src::torque::copies::lib::__algorithm::unwrap_range::{
    __unwrap_range_0434, __unwrap_range_12d5, __unwrap_range_149e, __unwrap_range_1d9c, __unwrap_range_1e64,
    __unwrap_range_2044, __unwrap_range_2d25, __unwrap_range_2eff, __unwrap_range_3975, __unwrap_range_3f21,
    __unwrap_range_52ef, __unwrap_range_569a, __unwrap_range_5a79, __unwrap_range_6ffe, __unwrap_range_841a,
    __unwrap_range_8979, __unwrap_range_8dff, __unwrap_range_990c, __unwrap_range_9a39, __unwrap_range_b051,
    __unwrap_range_b20c, __unwrap_range_b248, __unwrap_range_b982, __unwrap_range_const_string_ptr_f41a,
    __unwrap_range_d71d, __unwrap_range_d77b, __unwrap_range_dc94, __unwrap_range_edfc, __unwrap_range_ef7e,
    __unwrap_range_f98b, __unwrap_range_fd50,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    op_ne_ce6a, reverse_iterator_Annotation_ptr, reverse_iterator_BitField_ptr,
    reverse_iterator_ClassFieldExpression_ptr, reverse_iterator_ConditionalAnnotation_ptr, reverse_iterator_Entry_ptr,
    reverse_iterator_EnumDescription_ptr, reverse_iterator_EnumEntry_ptr, reverse_iterator_Field_ptr,
    reverse_iterator_Instruction_ptr, reverse_iterator_JsonValue_ptr, reverse_iterator_KytheInlineMetadata_ptr,
    reverse_iterator_LabelAndTypes_ptr, reverse_iterator_LabelDeclaration_ptr, reverse_iterator_Parameter_ptr,
    reverse_iterator_ParseResult_ptr, reverse_iterator_Signature_ptr, reverse_iterator_TemplateParameter_ptr,
    reverse_iterator_TorqueMessage_ptr, reverse_iterator_TypeChecker_ptr, reverse_iterator_VisitResult_ptr,
    reverse_iterator_b9b8, reverse_iterator_pair_string_JsonValue_ptr, reverse_iterator_pair_string_string_ptr,
    reverse_iterator_string_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_Instruction_ptr, __wrap_iter_TypeChecker_ptr,
    __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr, __wrap_iter_const_Type_ptr_ptr,
};
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_6962, allocator_Annotation, allocator_Binding_LocalLabel_ptr, allocator_BitField,
    allocator_BitFieldDeclaration, allocator_Block_ptr, allocator_Builtin_ptr, allocator_ClassFieldExpression,
    allocator_ConditionalAnnotation, allocator_Declarable_ptr, allocator_Declaration_ptr, allocator_DefinitionLocation,
    allocator_Entry, allocator_EnumDescription, allocator_EnumEntry, allocator_Expression_ptr, allocator_Field,
    allocator_GenericCallable_ptr, allocator_GenericParameter, allocator_GenericType_ptr, allocator_Identifier_ptr,
    allocator_Instruction, allocator_Item, allocator_JsonValue, allocator_KytheInlineMetadata, allocator_LabelAndTypes,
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
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_182f, allocator_traits_allocator_Annotation, allocator_traits_allocator_BitField,
    allocator_traits_allocator_ClassFieldExpression, allocator_traits_allocator_ConditionalAnnotation,
    allocator_traits_allocator_Entry, allocator_traits_allocator_EnumDescription, allocator_traits_allocator_EnumEntry,
    allocator_traits_allocator_Field, allocator_traits_allocator_Instruction, allocator_traits_allocator_JsonValue,
    allocator_traits_allocator_KytheInlineMetadata, allocator_traits_allocator_LabelAndTypes,
    allocator_traits_allocator_LabelDeclaration, allocator_traits_allocator_Parameter,
    allocator_traits_allocator_ParseResult, allocator_traits_allocator_Signature,
    allocator_traits_allocator_TemplateParameter, allocator_traits_allocator_TorqueMessage,
    allocator_traits_allocator_TypeChecker, allocator_traits_allocator_VisitResult,
    allocator_traits_allocator_pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__memory::destroy::{
    __allocator_destroy_1a93, __allocator_destroy_209f, __allocator_destroy_27f6, __allocator_destroy_2c69,
    __allocator_destroy_2edf, __allocator_destroy_2fc3, __allocator_destroy_36f9, __allocator_destroy_4497,
    __allocator_destroy_4542, __allocator_destroy_4ae7, __allocator_destroy_50f4, __allocator_destroy_52e1,
    __allocator_destroy_5de6, __allocator_destroy_5fce, __allocator_destroy_71d5, __allocator_destroy_729f,
    __allocator_destroy_74f2, __allocator_destroy_8266, __allocator_destroy_84d2, __allocator_destroy_86f9,
    __allocator_destroy_8737, __allocator_destroy_8785, __allocator_destroy_890a, __allocator_destroy_8ae8,
    __allocator_destroy_9296, __allocator_destroy_95b4, __allocator_destroy_a459, __allocator_destroy_a9cb,
    __allocator_destroy_allocator_Entry_08cf, __allocator_destroy_allocator_Entry_d839,
    __allocator_destroy_allocator_Field_9fff, __allocator_destroy_allocator_Field_eece,
    __allocator_destroy_allocator_string_ab01, __allocator_destroy_c393, __allocator_destroy_c6fa,
    __allocator_destroy_c915, __allocator_destroy_d879, __allocator_destroy_d8f0, __allocator_destroy_d98c,
    __allocator_destroy_dcc8, __allocator_destroy_e79e, __allocator_destroy_f595, __allocator_destroy_f789,
    __allocator_destroy_ffe9,
};
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6,
    __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69, __to_address_19b4, __to_address_Annotation,
    __to_address_Binding_LocalLabel_ptr, __to_address_BitField, __to_address_BitFieldDeclaration,
    __to_address_Block_ptr, __to_address_Builtin_ptr, __to_address_ClassFieldExpression,
    __to_address_ConditionalAnnotation, __to_address_Declarable_ptr, __to_address_Declaration_ptr,
    __to_address_DefinitionLocation, __to_address_Entry, __to_address_EnumDescription, __to_address_EnumEntry,
    __to_address_Expression_ptr, __to_address_Field, __to_address_GenericCallable_ptr, __to_address_GenericParameter,
    __to_address_GenericType_ptr, __to_address_Identifier_ptr, __to_address_Instruction, __to_address_Item,
    __to_address_JsonValue, __to_address_KytheInlineMetadata, __to_address_LabelAndTypes,
    __to_address_LabelDeclaration, __to_address_Macro_ptr, __to_address_MatchedInput, __to_address_Method_ptr,
    __to_address_NameAndExpression, __to_address_NameAndTypeExpression, __to_address_Namespace_ptr,
    __to_address_ObjectSlotKind, __to_address_Parameter, __to_address_ParseResult, __to_address_RuntimeFunction_ptr,
    __to_address_Signature, __to_address_SourceId, __to_address_SourcePosition, __to_address_Statement_ptr,
    __to_address_StructFieldExpression, __to_address_Symbol_ptr, __to_address_TemplateParameter,
    __to_address_TorqueMessage, __to_address_TryHandler_ptr, __to_address_TypeAlias_ptr, __to_address_TypeChecker,
    __to_address_TypeConstraint, __to_address_TypeExpression_ptr, __to_address_TypeswitchCase, __to_address_Value_ptr,
    __to_address_VisitResult, __to_address_const_AggregateType_ptr, __to_address_const_BuiltinPointerType_ptr,
    __to_address_const_ClassType_ptr, __to_address_const_ExternMacro_ptr, __to_address_const_Item_ptr,
    __to_address_optional_const_Type_ptr, __to_address_pair_GenericCallable_ptr_string,
    __to_address_pair_TorqueMacro_ptr_SourceId, __to_address_pair_string_JsonValue,
    __to_address_unique_ptr_AggregateType, __to_address_unique_ptr_AstNode, __to_address_unique_ptr_Binding_LocalLabel,
    __to_address_unique_ptr_Binding_LocalValue, __to_address_unique_ptr_BitFieldStructType,
    __to_address_unique_ptr_Declarable, __to_address_unique_ptr_InstanceTypeTree, __to_address_unique_ptr_Namespace,
    __to_address_unique_ptr_Rule, __to_address_unique_ptr_Symbol, __to_address_unique_ptr_Type, __to_address_usize,
    __to_address_vector_Declaration_ptr, __to_address_vector_string,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__optional::optional::optional_const_Type_ptr;
use crate::src::torque::copies::lib::__utility::exception_guard::{
    __exception_guard_exceptions_001d, __exception_guard_exceptions_0ec0, __exception_guard_exceptions_2e44,
    __exception_guard_exceptions_340f, __exception_guard_exceptions_38ce, __exception_guard_exceptions_4a56,
    __exception_guard_exceptions_54c9, __exception_guard_exceptions_6585, __exception_guard_exceptions_65a3,
    __exception_guard_exceptions_8247, __exception_guard_exceptions_8a0b, __exception_guard_exceptions_8b16,
    __exception_guard_exceptions_952b, __exception_guard_exceptions_964e, __exception_guard_exceptions_9842,
    __exception_guard_exceptions_9d08, __exception_guard_exceptions_a36b, __exception_guard_exceptions_a860,
    __exception_guard_exceptions_ab63, __exception_guard_exceptions_abc2, __exception_guard_exceptions_b514,
    __exception_guard_exceptions_b9ae, __exception_guard_exceptions_bcbd, __exception_guard_exceptions_ebb0,
    __make_exception_guard_027b, __make_exception_guard_0545, __make_exception_guard_181e, __make_exception_guard_19c7,
    __make_exception_guard_1edc, __make_exception_guard_2447, __make_exception_guard_2817, __make_exception_guard_302b,
    __make_exception_guard_391a, __make_exception_guard_43f0, __make_exception_guard_8e2b, __make_exception_guard_90e0,
    __make_exception_guard_92f3, __make_exception_guard_9588, __make_exception_guard_a424, __make_exception_guard_b44a,
    __make_exception_guard_cab6, __make_exception_guard_d23e, __make_exception_guard_d27a, __make_exception_guard_e2fa,
    __make_exception_guard_eabe, __make_exception_guard_ee65, __make_exception_guard_f541, __make_exception_guard_f9b4,
};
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
pub struct _AllocatorDestroyRangeReverse_a3a9 {
    pub __alloc_: *mut allocator_pair_string_JsonValue,
    pub __first_: *mut *mut pair_string_JsonValue,
    pub __last_: *mut *mut pair_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7652 {
    pub __alloc_: *mut allocator_pair_GenericCallable_ptr_string,
    pub __first_: *mut *mut pair_GenericCallable_ptr_string,
    pub __last_: *mut *mut pair_GenericCallable_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0e26 {
    pub __alloc_: *mut allocator_Annotation,
    pub __first_: *mut *mut Annotation,
    pub __last_: *mut *mut Annotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr {
    pub __alloc_: *mut allocator_BitField,
    pub __first_: *mut *mut BitField,
    pub __last_: *mut *mut BitField,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_2935 {
    pub __alloc_: *mut allocator_ClassFieldExpression,
    pub __first_: *mut *mut ClassFieldExpression,
    pub __last_: *mut *mut ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9be8 {
    pub __alloc_: *mut allocator_ConditionalAnnotation,
    pub __first_: *mut *mut ConditionalAnnotation,
    pub __last_: *mut *mut ConditionalAnnotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr {
    pub __alloc_: *mut allocator_Entry,
    pub __first_: *mut *mut EnumDescription_Entry,
    pub __last_: *mut *mut EnumDescription_Entry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_a9cb {
    pub __alloc_: *mut allocator_EnumDescription,
    pub __first_: *mut *mut EnumDescription,
    pub __last_: *mut *mut EnumDescription,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_9d57 {
    pub __alloc_: *mut allocator_EnumEntry,
    pub __first_: *mut *mut EnumEntry,
    pub __last_: *mut *mut EnumEntry,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr {
    pub __alloc_: *mut allocator_Field,
    pub __first_: *mut *mut Field,
    pub __last_: *mut *mut Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_eb67 {
    pub __alloc_: *mut allocator_KytheInlineMetadata,
    pub __first_: *mut *mut GlobalContext_KytheInlineMetadata,
    pub __last_: *mut *mut GlobalContext_KytheInlineMetadata,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_acf6 {
    pub __alloc_: *mut allocator_Instruction,
    pub __first_: *mut *mut Instruction,
    pub __last_: *mut *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_e252 {
    pub __alloc_: *mut allocator_LabelAndTypes,
    pub __first_: *mut *mut LabelAndTypes,
    pub __last_: *mut *mut LabelAndTypes,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_80ea {
    pub __alloc_: *mut allocator_LabelDeclaration,
    pub __first_: *mut *mut LabelDeclaration,
    pub __last_: *mut *mut LabelDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_40bd {
    pub __alloc_: *mut allocator_ParseResult,
    pub __first_: *mut *mut ParseResult,
    pub __last_: *mut *mut ParseResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_d905 {
    pub __alloc_: *mut allocator_Signature,
    pub __first_: *mut *mut Signature,
    pub __last_: *mut *mut Signature,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_7fb3 {
    pub __alloc_: *mut allocator_TorqueMessage,
    pub __first_: *mut *mut TorqueMessage,
    pub __last_: *mut *mut TorqueMessage,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_8d96 {
    pub __alloc_: *mut allocator_TypeChecker,
    pub __first_: *mut *mut TypeChecker,
    pub __last_: *mut *mut TypeChecker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0ac5 {
    pub __alloc_: *mut allocator_VisitResult,
    pub __first_: *mut *mut VisitResult,
    pub __last_: *mut *mut VisitResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_ed95 {
    pub __alloc_: *mut allocator_Parameter,
    pub __first_: *mut *mut Function_Parameter,
    pub __last_: *mut *mut Function_Parameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_0965 {
    pub __alloc_: *mut allocator_TemplateParameter,
    pub __first_: *mut *mut TemplateParameter,
    pub __last_: *mut *mut TemplateParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct _AllocatorDestroyRangeReverse_6ada {
    pub __alloc_: *mut allocator_JsonValue,
    pub __first_: *mut *mut JsonValue,
    pub __last_: *mut *mut JsonValue,
}

impl _AllocatorDestroyRangeReverse_17d7 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_pair_string_string_ref_pair_string_st_ad953(
        __alloc: *mut allocator_pair_string_string,
        __first: *mut *mut pair_string_string,
        __last: *mut *mut pair_string_string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a3a9 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_string_JsonValue,
        __first: *mut *mut pair_string_JsonValue,
        __last: *mut *mut pair_string_JsonValue,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7652 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_pair_GenericCallable_ptr_string,
        __first: *mut *mut pair_GenericCallable_ptr_string,
        __last: *mut *mut pair_GenericCallable_ptr_string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__69d39(
        __alloc: *mut allocator_string,
        __first: *mut *mut string,
        __last: *mut *mut string,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0e26 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Annotation,
        __first: *mut *mut Annotation,
        __last: *mut *mut Annotation,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_BitField,
        __first: *mut *mut BitField,
        __last: *mut *mut BitField,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_2935 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ClassFieldExpression,
        __first: *mut *mut ClassFieldExpression,
        __last: *mut *mut ClassFieldExpression,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9be8 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ConditionalAnnotation,
        __first: *mut *mut ConditionalAnnotation,
        __last: *mut *mut ConditionalAnnotation,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Entry,
        __first: *mut *mut EnumDescription_Entry,
        __last: *mut *mut EnumDescription_Entry,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_a9cb {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_EnumDescription,
        __first: *mut *mut EnumDescription,
        __last: *mut *mut EnumDescription,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_9d57 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_EnumEntry,
        __first: *mut *mut EnumEntry,
        __last: *mut *mut EnumEntry,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr {
    #[inline]
    pub unsafe fn new(__alloc: *mut allocator_Field, __first: *mut *mut Field, __last: *mut *mut Field) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_eb67 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_KytheInlineMetadata,
        __first: *mut *mut GlobalContext_KytheInlineMetadata,
        __last: *mut *mut GlobalContext_KytheInlineMetadata,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_acf6 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Instruction,
        __first: *mut *mut Instruction,
        __last: *mut *mut Instruction,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_e252 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_LabelAndTypes,
        __first: *mut *mut LabelAndTypes,
        __last: *mut *mut LabelAndTypes,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_80ea {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_LabelDeclaration,
        __first: *mut *mut LabelDeclaration,
        __last: *mut *mut LabelDeclaration,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_40bd {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_ParseResult,
        __first: *mut *mut ParseResult,
        __last: *mut *mut ParseResult,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_d905 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Signature,
        __first: *mut *mut Signature,
        __last: *mut *mut Signature,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_7fb3 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TorqueMessage,
        __first: *mut *mut TorqueMessage,
        __last: *mut *mut TorqueMessage,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_8d96 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TypeChecker,
        __first: *mut *mut TypeChecker,
        __last: *mut *mut TypeChecker,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0ac5 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_VisitResult,
        __first: *mut *mut VisitResult,
        __last: *mut *mut VisitResult,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_ed95 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_Parameter,
        __first: *mut *mut Function_Parameter,
        __last: *mut *mut Function_Parameter,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_0965 {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_TemplateParameter,
        __first: *mut *mut TemplateParameter,
        __last: *mut *mut TemplateParameter,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_6ada {
    #[inline]
    pub unsafe fn new(
        __alloc: *mut allocator_JsonValue,
        __first: *mut *mut JsonValue,
        __last: *mut *mut JsonValue,
    ) -> Self {
        Self { __alloc_: __alloc, __first_: __first, __last_: __last }
    }
}

impl _AllocatorDestroyRangeReverse_17d7 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_c915(
            (*this).__alloc_,
            reverse_iterator_pair_string_string_ptr::new(*(*this).__last_),
            reverse_iterator_pair_string_string_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_a3a9 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_4ae7(
            (*this).__alloc_,
            reverse_iterator_pair_string_JsonValue_ptr::new(*(*this).__last_),
            reverse_iterator_pair_string_JsonValue_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_7652 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_5fce(
            (*this).__alloc_,
            reverse_iterator_b9b8::new(*(*this).__last_),
            reverse_iterator_b9b8::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_allocator_string_string_ptr {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_allocator_string_ab01(
            (*this).__alloc_,
            reverse_iterator_string_ptr::new(*(*this).__last_),
            reverse_iterator_string_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_0e26 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_2fc3(
            (*this).__alloc_,
            reverse_iterator_Annotation_ptr::new(*(*this).__last_),
            reverse_iterator_Annotation_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_d879(
            (*this).__alloc_,
            reverse_iterator_BitField_ptr::new(*(*this).__last_),
            reverse_iterator_BitField_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_2935 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_8785(
            (*this).__alloc_,
            reverse_iterator_ClassFieldExpression_ptr::new(*(*this).__last_),
            reverse_iterator_ClassFieldExpression_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_9be8 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_f595(
            (*this).__alloc_,
            reverse_iterator_ConditionalAnnotation_ptr::new(*(*this).__last_),
            reverse_iterator_ConditionalAnnotation_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_allocator_Entry_d839(
            (*this).__alloc_,
            reverse_iterator_Entry_ptr::new(*(*this).__last_),
            reverse_iterator_Entry_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_a9cb {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_1a93(
            (*this).__alloc_,
            reverse_iterator_EnumDescription_ptr::new(*(*this).__last_),
            reverse_iterator_EnumDescription_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_9d57 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_71d5(
            (*this).__alloc_,
            reverse_iterator_EnumEntry_ptr::new(*(*this).__last_),
            reverse_iterator_EnumEntry_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_allocator_Field_eece(
            (*this).__alloc_,
            reverse_iterator_Field_ptr::new(*(*this).__last_),
            reverse_iterator_Field_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_eb67 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_36f9(
            (*this).__alloc_,
            reverse_iterator_KytheInlineMetadata_ptr::new(*(*this).__last_),
            reverse_iterator_KytheInlineMetadata_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_acf6 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_2edf(
            (*this).__alloc_,
            reverse_iterator_Instruction_ptr::new(*(*this).__last_),
            reverse_iterator_Instruction_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_e252 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_f789(
            (*this).__alloc_,
            reverse_iterator_LabelAndTypes_ptr::new(*(*this).__last_),
            reverse_iterator_LabelAndTypes_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_80ea {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_a459(
            (*this).__alloc_,
            reverse_iterator_LabelDeclaration_ptr::new(*(*this).__last_),
            reverse_iterator_LabelDeclaration_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_40bd {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_c393(
            (*this).__alloc_,
            reverse_iterator_ParseResult_ptr::new(*(*this).__last_),
            reverse_iterator_ParseResult_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_d905 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_8737(
            (*this).__alloc_,
            reverse_iterator_Signature_ptr::new(*(*this).__last_),
            reverse_iterator_Signature_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_7fb3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_52e1(
            (*this).__alloc_,
            reverse_iterator_TorqueMessage_ptr::new(*(*this).__last_),
            reverse_iterator_TorqueMessage_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_8d96 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_84d2(
            (*this).__alloc_,
            reverse_iterator_TypeChecker_ptr::new(*(*this).__last_),
            reverse_iterator_TypeChecker_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_0ac5 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_9296(
            (*this).__alloc_,
            reverse_iterator_VisitResult_ptr::new(*(*this).__last_),
            reverse_iterator_VisitResult_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_ed95 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_d8f0(
            (*this).__alloc_,
            reverse_iterator_Parameter_ptr::new(*(*this).__last_),
            reverse_iterator_Parameter_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_0965 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_50f4(
            (*this).__alloc_,
            reverse_iterator_TemplateParameter_ptr::new(*(*this).__last_),
            reverse_iterator_TemplateParameter_ptr::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_6ada {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        __allocator_destroy_890a(
            (*this).__alloc_,
            reverse_iterator_JsonValue_ptr::new(*(*this).__last_),
            reverse_iterator_JsonValue_ptr::new(*(*this).__first_),
        );
    }
}

// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
//
// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5e39(
    __alloc: *mut allocator_pair_string_string,
    mut __first1: *const pair_string_string,
    __last1: *const pair_string_string,
    mut __first2: *mut pair_string_string,
) -> *mut pair_string_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_54c9);
    __make_exception_guard_ee65(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_17d7::__Cr_new_allocator_pair_string_string_ref_pair_string_st_ad953(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_pair_string_string::construct_3ddb(
            *__alloc,
            __to_address_pair_string_string(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_54c9::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0d2e(
    __alloc: *mut allocator_pair_GenericCallable_ptr_string,
    mut __first1: *const pair_GenericCallable_ptr_string,
    __last1: *const pair_GenericCallable_ptr_string,
    mut __first2: *mut pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_b9ae);
    __make_exception_guard_2817(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7652::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_182f::construct_a5df(
            *__alloc,
            __to_address_pair_GenericCallable_ptr_string(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_b9ae::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_7917(
    __alloc: *mut allocator_string,
    mut __first1: *const string,
    __last1: *const string,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_0ec0);
    __make_exception_guard_92f3(&raw mut guard, _AllocatorDestroyRangeReverse_allocator_string_string_ptr::__Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__69d39(__alloc, &raw mut destruct_first, &raw mut __first2));
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_f786d(*__alloc, __to_address_string(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_0ec0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_0fe5(
    __alloc: *mut allocator_string,
    mut __first1: reverse_iterator___wrap_iter_string_ptr,
    __last1: reverse_iterator___wrap_iter_string_ptr,
    mut __first2: *mut string,
) -> *mut string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_0ec0);
    __make_exception_guard_92f3(&raw mut guard, _AllocatorDestroyRangeReverse_allocator_string_string_ptr::__Cr_new_allocator_string_ref_string_ptr_ref_string_ptr__69d39(__alloc, &raw mut destruct_first, &raw mut __first2));
    let ___guard = rt::guard(&raw mut guard);
    while op_ne_ce6a(__first1, __last1) {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_8bd7b(*__alloc, __to_address_string(__first2), __first1.__Cr_op_deref_const_c21f4());
        reverse_iterator___wrap_iter_string_ptr::op_inc(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_0ec0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5cb4(
    __alloc: *mut allocator_ClassFieldExpression,
    mut __first1: *const ClassFieldExpression,
    __last1: *const ClassFieldExpression,
    mut __first2: *mut ClassFieldExpression,
) -> *mut ClassFieldExpression {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_340f);
    __make_exception_guard_2447(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2935::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_ClassFieldExpression::construct_9e27(
            *__alloc,
            __to_address_ClassFieldExpression(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_340f::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4217(
    __alloc: *mut allocator_ConditionalAnnotation,
    mut __first1: *const ConditionalAnnotation,
    __last1: *const ConditionalAnnotation,
    mut __first2: *mut ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_964e);
    __make_exception_guard_eabe(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9be8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_ConditionalAnnotation::construct_021b(
            *__alloc,
            __to_address_ConditionalAnnotation(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_964e::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Field_bfd6(
    __alloc: *mut allocator_Field,
    mut __first1: *const Field,
    __last1: *const Field,
    mut __first2: *mut Field,
) -> *mut Field {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_bcbd);
    __make_exception_guard_f9b4(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_Field::construct_Field_Field_ref_0(*__alloc, __to_address_Field(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_bcbd::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bbd0(
    __alloc: *mut allocator_Instruction,
    mut __first1: *mut Instruction,
    __last1: *mut Instruction,
    mut __first2: *mut Instruction,
) -> *mut Instruction {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_a860);
    __make_exception_guard_f541(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_acf6::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_Instruction::construct_Instruction_Instruction_ref_0(
            *__alloc,
            __to_address_Instruction(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_a860::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_355d(
    __alloc: *mut allocator_LabelDeclaration,
    mut __first1: *const LabelDeclaration,
    __last1: *const LabelDeclaration,
    mut __first2: *mut LabelDeclaration,
) -> *mut LabelDeclaration {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_8b16);
    __make_exception_guard_027b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_80ea::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_LabelDeclaration::construct_LabelDeclaration_109a(
            *__alloc,
            __to_address_LabelDeclaration(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_8b16::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4320(
    __alloc: *mut allocator_TypeChecker,
    mut __first1: *const TypeChecker,
    __last1: *const TypeChecker,
    mut __first2: *mut TypeChecker,
) -> *mut TypeChecker {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_b514);
    __make_exception_guard_181e(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8d96::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_TypeChecker::__Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_4281d(*__alloc, __to_address_TypeChecker(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_b514::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_76ad(
    __alloc: *mut allocator_TypeChecker,
    mut __first1: *mut TypeChecker,
    __last1: *mut TypeChecker,
    mut __first2: *mut TypeChecker,
) -> *mut TypeChecker {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_b514);
    __make_exception_guard_181e(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8d96::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_TypeChecker::__Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_e0b3b(*__alloc, __to_address_TypeChecker(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_b514::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_42c8(
    __alloc: *mut allocator_VisitResult,
    mut __first1: *const VisitResult,
    __last1: *const VisitResult,
    mut __first2: *mut VisitResult,
) -> *mut VisitResult {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_ebb0);
    __make_exception_guard_8e2b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0ac5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_VisitResult::__Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_afe9c(*__alloc, __to_address_VisitResult(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_ebb0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1481(
    __alloc: *mut allocator_VisitResult,
    mut __first1: *mut VisitResult,
    __last1: *mut VisitResult,
    mut __first2: *mut VisitResult,
) -> *mut VisitResult {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_ebb0);
    __make_exception_guard_8e2b(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0ac5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_VisitResult::__Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_0fe2a(*__alloc, __to_address_VisitResult(__first2), __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_ebb0::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1c1f(
    __alloc: *mut allocator_TemplateParameter,
    mut __first1: *const TemplateParameter,
    __last1: *const TemplateParameter,
    mut __first2: *mut TemplateParameter,
) -> *mut TemplateParameter {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions_ab63);
    __make_exception_guard_9588(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0965::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let ___guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_TemplateParameter::construct_c2bd(
            *__alloc,
            __to_address_TemplateParameter(__first2),
            __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions_ab63::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e078(
    p1: allocator_const_JsonObject_ptr,
    __first1: *const *const JsonObject,
    __last1: *const *const JsonObject,
    __first2: *mut *const JsonObject,
) -> *mut *const JsonObject {
    copy_0359(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_8310(
    p1: allocator_const_Type_ptr,
    __first1: *const *const Type,
    __last1: *const *const Type,
    __first2: *mut *const Type,
) -> *mut *const Type {
    copy_const_Type_ptr_ptr_Type_ptr_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_733b(
    p1: allocator_Binding_LocalLabel_ptr,
    __first1: *const *mut Binding_LocalLabel,
    __last1: *const *mut Binding_LocalLabel,
    __first2: *mut *mut Binding_LocalLabel,
) -> *mut *mut Binding_LocalLabel {
    copy_f3af(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_e516(
    p1: allocator_Block_ptr,
    __first1: *const *mut Block,
    __last1: *const *mut Block,
    __first2: *mut *mut Block,
) -> *mut *mut Block {
    copy_3290(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_77fc(
    p1: allocator_Declarable_ptr,
    __first1: *const *mut Declarable,
    __last1: *const *mut Declarable,
    __first2: *mut *mut Declarable,
) -> *mut *mut Declarable {
    copy_38fd(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_738d(
    p1: allocator_Declaration_ptr,
    __first1: *mut *mut Declaration,
    __last1: *mut *mut Declaration,
    __first2: *mut *mut Declaration,
) -> *mut *mut Declaration {
    copy_5387(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ad7f(
    p1: allocator_Declaration_ptr,
    __first1: *const *mut Declaration,
    __last1: *const *mut Declaration,
    __first2: *mut *mut Declaration,
) -> *mut *mut Declaration {
    copy_c0cd(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_ada4(
    p1: allocator_DefinitionLocation,
    __first1: *const DefinitionLocation,
    __last1: *const DefinitionLocation,
    __first2: *mut DefinitionLocation,
) -> *mut DefinitionLocation {
    copy_ea42(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a009(
    p1: allocator_Expression_ptr,
    __first1: *const *mut Expression,
    __last1: *const *mut Expression,
    __first2: *mut *mut Expression,
) -> *mut *mut Expression {
    copy_fa45(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_d212(
    p1: allocator_GenericParameter,
    __first1: *const GenericParameter,
    __last1: *const GenericParameter,
    __first2: *mut GenericParameter,
) -> *mut GenericParameter {
    copy_338c(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_7813(
    p1: allocator_Identifier_ptr,
    __first1: *const *mut Identifier,
    __last1: *const *mut Identifier,
    __first2: *mut *mut Identifier,
) -> *mut *mut Identifier {
    copy_faf7(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_66e3(
    p1: allocator_SourceId,
    __first1: *const SourceId,
    __last1: *const SourceId,
    __first2: *mut SourceId,
) -> *mut SourceId {
    copy_const_SourceId_ptr_SourceId_ptr(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_a02d(
    p1: allocator_Statement_ptr,
    __first1: *const *mut Statement,
    __last1: *const *mut Statement,
    __first2: *mut *mut Statement,
) -> *mut *mut Statement {
    copy_208d(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_014b(
    p1: allocator_Symbol_ptr,
    __first1: *const *mut Symbol,
    __last1: *const *mut Symbol,
    __first2: *mut *mut Symbol,
) -> *mut *mut Symbol {
    copy_c4b5(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_20dc(
    p1: allocator_TypeExpression_ptr,
    __first1: *const *mut TypeExpression,
    __last1: *const *mut TypeExpression,
    __first2: *mut *mut TypeExpression,
) -> *mut *mut TypeExpression {
    copy_991f(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9322(
    __alloc: allocator_const_JsonObject_ptr,
    __first1: *const *const JsonObject,
    __last1: *const *const JsonObject,
    __first2: *mut *const JsonObject,
) -> *mut *const JsonObject {
    let unwrapped_range = __unwrap_range_dc94(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e078(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_f1db(__first2),
    );
    __rewrap_iter_0dca(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_08e4(
    __alloc: allocator_const_Type_ptr,
    __first1: *const *const Type,
    __last1: *const *const Type,
    __first2: *mut *const Type,
) -> *mut *const Type {
    let unwrapped_range = __unwrap_range_2d25(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8310(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Type_ptr_ptr_396e(__first2),
    );
    __rewrap_iter_Type_ptr_ptr_4b5a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_73b7(
    __alloc: allocator_const_Type_ptr,
    __first1: __wrap_iter_const_Type_ptr_ptr,
    __last1: __wrap_iter_const_Type_ptr_ptr,
    __first2: *mut *const Type,
) -> *mut *const Type {
    let unwrapped_range = __unwrap_range_990c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_8310(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Type_ptr_ptr_396e(__first2),
    );
    __rewrap_iter_Type_ptr_ptr_4b5a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_56f9(
    __alloc: *mut allocator_pair_string_string,
    __first1: *const pair_string_string,
    __last1: *const pair_string_string,
    __first2: *mut pair_string_string,
) -> *mut pair_string_string {
    let unwrapped_range = __unwrap_range_8dff(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5e39(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_50f1(__first2),
    );
    __rewrap_iter_1d47(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0be2(
    __alloc: *mut allocator_pair_GenericCallable_ptr_string,
    __first1: *const pair_GenericCallable_ptr_string,
    __last1: *const pair_GenericCallable_ptr_string,
    __first2: *mut pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    let unwrapped_range = __unwrap_range_6ffe(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_0d2e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_42fb(__first2),
    );
    __rewrap_iter_1f39(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_83e5(
    __alloc: *mut allocator_string,
    __first1: *const string,
    __last1: *const string,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_const_string_ptr_f41a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_7917(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_8fdb(__first2),
    );
    __rewrap_iter_string_ptr_e357(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_3d8c(
    __alloc: *mut allocator_string,
    __first1: __wrap_iter_const_string_ptr,
    __last1: __wrap_iter_const_string_ptr,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_d77b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_7917(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_8fdb(__first2),
    );
    __rewrap_iter_string_ptr_e357(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_0dda(
    __alloc: *mut allocator_string,
    __first1: reverse_iterator___wrap_iter_string_ptr,
    __last1: reverse_iterator___wrap_iter_string_ptr,
    __first2: *mut string,
) -> *mut string {
    let unwrapped_range = __unwrap_range_8979(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_string_0fe5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_string_ptr_8fdb(__first2),
    );
    __rewrap_iter_string_ptr_e357(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7eca(
    __alloc: allocator_Binding_LocalLabel_ptr,
    __first1: *const *mut Binding_LocalLabel,
    __last1: *const *mut Binding_LocalLabel,
    __first2: *mut *mut Binding_LocalLabel,
) -> *mut *mut Binding_LocalLabel {
    let unwrapped_range = __unwrap_range_1e64(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_733b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_39b1(__first2),
    );
    __rewrap_iter_c71b(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0a8b(
    __alloc: allocator_Block_ptr,
    __first1: *const *mut Block,
    __last1: *const *mut Block,
    __first2: *mut *mut Block,
) -> *mut *mut Block {
    let unwrapped_range = __unwrap_range_fd50(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_e516(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Block_ptr_ptr_26c3(__first2),
    );
    __rewrap_iter_Block_ptr_ptr_f1a4(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_22b5(
    __alloc: *mut allocator_ClassFieldExpression,
    __first1: *const ClassFieldExpression,
    __last1: *const ClassFieldExpression,
    __first2: *mut ClassFieldExpression,
) -> *mut ClassFieldExpression {
    let unwrapped_range = __unwrap_range_2eff(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_5cb4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_7c48(__first2),
    );
    __rewrap_iter_cbd2(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8f84(
    __alloc: *mut allocator_ConditionalAnnotation,
    __first1: *const ConditionalAnnotation,
    __last1: *const ConditionalAnnotation,
    __first2: *mut ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    let unwrapped_range = __unwrap_range_841a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4217(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_6ecf(__first2),
    );
    __rewrap_iter_cfcd(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_bc13(
    __alloc: allocator_Declarable_ptr,
    __first1: *const *mut Declarable,
    __last1: *const *mut Declarable,
    __first2: *mut *mut Declarable,
) -> *mut *mut Declarable {
    let unwrapped_range = __unwrap_range_b982(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_77fc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5a94(__first2),
    );
    __rewrap_iter_59bd(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_553a(
    __alloc: allocator_Declaration_ptr,
    __first1: __wrap_iter_Declaration_ptr_ptr,
    __last1: __wrap_iter_Declaration_ptr_ptr,
    __first2: *mut *mut Declaration,
) -> *mut *mut Declaration {
    let unwrapped_range = __unwrap_range_569a(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_738d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_eac9(__first2),
    );
    __rewrap_iter_4007(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4135(
    __alloc: allocator_Declaration_ptr,
    __first1: *const *mut Declaration,
    __last1: *const *mut Declaration,
    __first2: *mut *mut Declaration,
) -> *mut *mut Declaration {
    let unwrapped_range = __unwrap_range_3975(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ad7f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_eac9(__first2),
    );
    __rewrap_iter_4007(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_d173(
    __alloc: allocator_DefinitionLocation,
    __first1: *const DefinitionLocation,
    __last1: *const DefinitionLocation,
    __first2: *mut DefinitionLocation,
) -> *mut DefinitionLocation {
    let unwrapped_range = __unwrap_range_b051(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_ada4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_adcb(__first2),
    );
    __rewrap_iter_d52a(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7305(
    __alloc: allocator_Expression_ptr,
    __first1: *const *mut Expression,
    __last1: *const *mut Expression,
    __first2: *mut *mut Expression,
) -> *mut *mut Expression {
    let unwrapped_range = __unwrap_range_2044(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a009(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_dae5(__first2),
    );
    __rewrap_iter_9859(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Field_d7aa(
    __alloc: *mut allocator_Field,
    __first1: __wrap_iter_const_Field_ptr,
    __last1: __wrap_iter_const_Field_ptr,
    __first2: *mut Field,
) -> *mut Field {
    let unwrapped_range = __unwrap_range_5a79(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_allocator_Field_bfd6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Field_ptr_44fe(__first2),
    );
    __rewrap_iter_Field_ptr_1311(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4361(
    __alloc: allocator_GenericParameter,
    __first1: *const GenericParameter,
    __last1: *const GenericParameter,
    __first2: *mut GenericParameter,
) -> *mut GenericParameter {
    let unwrapped_range = __unwrap_range_12d5(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_d212(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_565a(__first2),
    );
    __rewrap_iter_a3d1(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9cbf(
    __alloc: allocator_Identifier_ptr,
    __first1: *const *mut Identifier,
    __last1: *const *mut Identifier,
    __first2: *mut *mut Identifier,
) -> *mut *mut Identifier {
    let unwrapped_range = __unwrap_range_edfc(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_7813(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_5050(__first2),
    );
    __rewrap_iter_3f03(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7f41(
    __alloc: *mut allocator_Instruction,
    __first1: __wrap_iter_Instruction_ptr,
    __last1: __wrap_iter_Instruction_ptr,
    __first2: *mut Instruction,
) -> *mut Instruction {
    let unwrapped_range = __unwrap_range_149e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_bbd0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Instruction_ptr_c4c1(__first2),
    );
    __rewrap_iter_Instruction_ptr_91d3(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_28a3(
    __alloc: *mut allocator_LabelDeclaration,
    __first1: *const LabelDeclaration,
    __last1: *const LabelDeclaration,
    __first2: *mut LabelDeclaration,
) -> *mut LabelDeclaration {
    let unwrapped_range = __unwrap_range_d71d(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_355d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_9561(__first2),
    );
    __rewrap_iter_7c9e(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_733c(
    __alloc: allocator_SourceId,
    __first1: *const SourceId,
    __last1: *const SourceId,
    __first2: *mut SourceId,
) -> *mut SourceId {
    let unwrapped_range = __unwrap_range_b20c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_66e3(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_SourceId_ptr_b31f(__first2),
    );
    __rewrap_iter_SourceId_ptr_db97(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_4d7a(
    __alloc: allocator_Statement_ptr,
    __first1: *const *mut Statement,
    __last1: *const *mut Statement,
    __first2: *mut *mut Statement,
) -> *mut *mut Statement {
    let unwrapped_range = __unwrap_range_3f21(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_a02d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_e61f(__first2),
    );
    __rewrap_iter_3976(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_1422(
    __alloc: allocator_Symbol_ptr,
    __first1: *const *mut Symbol,
    __last1: *const *mut Symbol,
    __first2: *mut *mut Symbol,
) -> *mut *mut Symbol {
    let unwrapped_range = __unwrap_range_b248(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_014b(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_Symbol_ptr_ptr_4467(__first2),
    );
    __rewrap_iter_Symbol_ptr_ptr_19ac(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ded7(
    __alloc: *mut allocator_TypeChecker,
    __first1: *const TypeChecker,
    __last1: *const TypeChecker,
    __first2: *mut TypeChecker,
) -> *mut TypeChecker {
    let unwrapped_range = __unwrap_range_0434(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_4320(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_TypeChecker_ptr_e456(__first2),
    );
    __rewrap_iter_TypeChecker_ptr_79cc(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5582(
    __alloc: *mut allocator_TypeChecker,
    __first1: __wrap_iter_TypeChecker_ptr,
    __last1: __wrap_iter_TypeChecker_ptr,
    __first2: *mut TypeChecker,
) -> *mut TypeChecker {
    let unwrapped_range = __unwrap_range_f98b(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_76ad(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_TypeChecker_ptr_e456(__first2),
    );
    __rewrap_iter_TypeChecker_ptr_79cc(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_415f(
    __alloc: allocator_TypeExpression_ptr,
    __first1: *const *mut TypeExpression,
    __last1: *const *mut TypeExpression,
    __first2: *mut *mut TypeExpression,
) -> *mut *mut TypeExpression {
    let unwrapped_range = __unwrap_range_52ef(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_20dc(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_0684(__first2),
    );
    __rewrap_iter_78a2(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8279(
    __alloc: *mut allocator_VisitResult,
    __first1: *const VisitResult,
    __last1: *const VisitResult,
    __first2: *mut VisitResult,
) -> *mut VisitResult {
    let unwrapped_range = __unwrap_range_1d9c(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_42c8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_VisitResult_ptr_108b(__first2),
    );
    __rewrap_iter_VisitResult_ptr_5113(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9ffc(
    __alloc: *mut allocator_VisitResult,
    __first1: __wrap_iter_VisitResult_ptr,
    __last1: __wrap_iter_VisitResult_ptr,
    __first2: *mut VisitResult,
) -> *mut VisitResult {
    let unwrapped_range = __unwrap_range_9a39(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1481(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_VisitResult_ptr_108b(__first2),
    );
    __rewrap_iter_VisitResult_ptr_5113(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_93d0(
    __alloc: *mut allocator_TemplateParameter,
    __first1: *const TemplateParameter,
    __last1: *const TemplateParameter,
    __first2: *mut TemplateParameter,
) -> *mut TemplateParameter {
    let unwrapped_range = __unwrap_range_ef7e(__first1, __last1);
    let result = __uninitialized_allocator_copy_impl_1c1f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __unwrap_iter_1c3d(__first2),
    );
    __rewrap_iter_8105(__first2, result)
}

// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
//
// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
// Postconditions: __result contains the objects from [__first, __last) and
//                 [__first, __last) doesn't contain any objects
//
// The strong exception guarantee is provided if any of the following are true:
// - is_nothrow_move_constructible<_ValueType>
// - is_copy_constructible<_ValueType>
// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1458(
    __alloc: *mut allocator_const_JsonObject_ptr,
    __first: *mut *const JsonObject,
    __last: *mut *const JsonObject,
    __result: *mut *const JsonObject,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(__result) as *mut rt::c_void,
        __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(__first) as *const rt::c_void,
        size_of::<*const JsonObject>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a052(
    __alloc: *mut allocator_const_AggregateType_ptr,
    __first: *mut *const AggregateType,
    __last: *mut *const AggregateType,
    __result: *mut *const AggregateType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_AggregateType_ptr(__result) as *mut rt::c_void,
        __to_address_const_AggregateType_ptr(__first) as *const rt::c_void,
        size_of::<*const AggregateType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_96de(
    __alloc: *mut allocator_const_BuiltinPointerType_ptr,
    __first: *mut *const BuiltinPointerType,
    __last: *mut *const BuiltinPointerType,
    __result: *mut *const BuiltinPointerType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_BuiltinPointerType_ptr(__result) as *mut rt::c_void,
        __to_address_const_BuiltinPointerType_ptr(__first) as *const rt::c_void,
        size_of::<*const BuiltinPointerType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_6424(
    __alloc: *mut allocator_const_ClassType_ptr,
    __first: *mut *const ClassType,
    __last: *mut *const ClassType,
    __result: *mut *const ClassType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_ClassType_ptr(__result) as *mut rt::c_void,
        __to_address_const_ClassType_ptr(__first) as *const rt::c_void,
        size_of::<*const ClassType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c415(
    __alloc: *mut allocator_const_ExternMacro_ptr,
    __first: *mut *const ExternMacro,
    __last: *mut *const ExternMacro,
    __result: *mut *const ExternMacro,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_ExternMacro_ptr(__result) as *mut rt::c_void,
        __to_address_const_ExternMacro_ptr(__first) as *const rt::c_void,
        size_of::<*const ExternMacro>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3f14(
    __alloc: *mut allocator_const_Item_ptr,
    __first: *mut *const Item,
    __last: *mut *const Item,
    __result: *mut *const Item,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_const_Item_ptr(__result) as *mut rt::c_void,
        __to_address_const_Item_ptr(__first) as *const rt::c_void,
        size_of::<*const Item>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a5ef(
    __alloc: *mut allocator_const_Type_ptr,
    __first: *mut *const Type,
    __last: *mut *const Type,
    __result: *mut *const Type,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(__result) as *mut rt::c_void,
        __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(__first) as *const rt::c_void,
        size_of::<*const Type>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ad41(
    __alloc: *mut allocator_optional_const_Type_ptr,
    __first: *mut optional_const_Type_ptr,
    __last: *mut optional_const_Type_ptr,
    __result: *mut optional_const_Type_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_optional_const_Type_ptr(__result) as *mut rt::c_void,
        __to_address_optional_const_Type_ptr(__first) as *const rt::c_void,
        size_of::<optional_const_Type_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_faa3(
    __alloc: *mut allocator_pair_string_string,
    __first: *mut pair_string_string,
    __last: *mut pair_string_string,
    __result: *mut pair_string_string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_string_string(__result) as *mut rt::c_void,
        __to_address_pair_string_string(__first) as *const rt::c_void,
        size_of::<pair_string_string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_17a3(
    __alloc: *mut allocator_pair_string_JsonValue,
    __first: *mut pair_string_JsonValue,
    __last: *mut pair_string_JsonValue,
    mut __result: *mut pair_string_JsonValue,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_6585);
        __make_exception_guard_391a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a3a9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_pair_string_JsonValue::construct_4988(
                *__alloc,
                __to_address_pair_string_JsonValue(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_6585::__complete(&raw mut guard);
        __allocator_destroy_74f2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7db1(
    __alloc: *mut allocator_pair_GenericCallable_ptr_string,
    __first: *mut pair_GenericCallable_ptr_string,
    __last: *mut pair_GenericCallable_ptr_string,
    __result: *mut pair_GenericCallable_ptr_string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_GenericCallable_ptr_string(__result) as *mut rt::c_void,
        __to_address_pair_GenericCallable_ptr_string(__first) as *const rt::c_void,
        size_of::<pair_GenericCallable_ptr_string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_739a(
    __alloc: *mut allocator_6962,
    __first: *mut pair_SourcePosition_SourcePosition,
    __last: *mut pair_SourcePosition_SourcePosition,
    __result: *mut pair_SourcePosition_SourcePosition,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_19b4(__result) as *mut rt::c_void,
        __to_address_19b4(__first) as *const rt::c_void,
        size_of::<pair_SourcePosition_SourcePosition>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4e54(
    __alloc: *mut allocator_pair_TorqueMacro_ptr_SourceId,
    __first: *mut pair_TorqueMacro_ptr_SourceId,
    __last: *mut pair_TorqueMacro_ptr_SourceId,
    __result: *mut pair_TorqueMacro_ptr_SourceId,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_pair_TorqueMacro_ptr_SourceId(__result) as *mut rt::c_void,
        __to_address_pair_TorqueMacro_ptr_SourceId(__first) as *const rt::c_void,
        size_of::<pair_TorqueMacro_ptr_SourceId>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_string_string_ptr(
    __alloc: *mut allocator_string,
    __first: *mut string,
    __last: *mut string,
    __result: *mut string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_string(__result) as *mut rt::c_void,
        __to_address_string(__first) as *const rt::c_void,
        size_of::<string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5db7(
    __alloc: *mut allocator_unique_ptr_InstanceTypeTree,
    __first: *mut unique_ptr_InstanceTypeTree,
    __last: *mut unique_ptr_InstanceTypeTree,
    __result: *mut unique_ptr_InstanceTypeTree,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_InstanceTypeTree(__result) as *mut rt::c_void,
        __to_address_unique_ptr_InstanceTypeTree(__first) as *const rt::c_void,
        size_of::<unique_ptr_InstanceTypeTree>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_12f7(
    __alloc: *mut allocator_unique_ptr_AggregateType,
    __first: *mut unique_ptr_AggregateType,
    __last: *mut unique_ptr_AggregateType,
    __result: *mut unique_ptr_AggregateType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_AggregateType(__result) as *mut rt::c_void,
        __to_address_unique_ptr_AggregateType(__first) as *const rt::c_void,
        size_of::<unique_ptr_AggregateType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9b40(
    __alloc: *mut allocator_unique_ptr_AstNode,
    __first: *mut unique_ptr_AstNode,
    __last: *mut unique_ptr_AstNode,
    __result: *mut unique_ptr_AstNode,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_AstNode(__result) as *mut rt::c_void,
        __to_address_unique_ptr_AstNode(__first) as *const rt::c_void,
        size_of::<unique_ptr_AstNode>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_65bd(
    __alloc: *mut allocator_unique_ptr_Binding_LocalLabel,
    __first: *mut unique_ptr_Binding_LocalLabel,
    __last: *mut unique_ptr_Binding_LocalLabel,
    __result: *mut unique_ptr_Binding_LocalLabel,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Binding_LocalLabel(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Binding_LocalLabel(__first) as *const rt::c_void,
        size_of::<unique_ptr_Binding_LocalLabel>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4f7d(
    __alloc: *mut allocator_unique_ptr_Binding_LocalValue,
    __first: *mut unique_ptr_Binding_LocalValue,
    __last: *mut unique_ptr_Binding_LocalValue,
    __result: *mut unique_ptr_Binding_LocalValue,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Binding_LocalValue(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Binding_LocalValue(__first) as *const rt::c_void,
        size_of::<unique_ptr_Binding_LocalValue>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a47d(
    __alloc: *mut allocator_unique_ptr_BitFieldStructType,
    __first: *mut unique_ptr_BitFieldStructType,
    __last: *mut unique_ptr_BitFieldStructType,
    __result: *mut unique_ptr_BitFieldStructType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_BitFieldStructType(__result) as *mut rt::c_void,
        __to_address_unique_ptr_BitFieldStructType(__first) as *const rt::c_void,
        size_of::<unique_ptr_BitFieldStructType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_232d(
    __alloc: *mut allocator_unique_ptr_Declarable,
    __first: *mut unique_ptr_Declarable,
    __last: *mut unique_ptr_Declarable,
    __result: *mut unique_ptr_Declarable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Declarable(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Declarable(__first) as *const rt::c_void,
        size_of::<unique_ptr_Declarable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_88a5(
    __alloc: *mut allocator_unique_ptr_Namespace,
    __first: *mut unique_ptr_Namespace,
    __last: *mut unique_ptr_Namespace,
    __result: *mut unique_ptr_Namespace,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Namespace(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Namespace(__first) as *const rt::c_void,
        size_of::<unique_ptr_Namespace>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_98d3(
    __alloc: *mut allocator_unique_ptr_Rule,
    __first: *mut unique_ptr_Rule,
    __last: *mut unique_ptr_Rule,
    __result: *mut unique_ptr_Rule,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Rule(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Rule(__first) as *const rt::c_void,
        size_of::<unique_ptr_Rule>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_c0ea(
    __alloc: *mut allocator_unique_ptr_Symbol,
    __first: *mut unique_ptr_Symbol,
    __last: *mut unique_ptr_Symbol,
    __result: *mut unique_ptr_Symbol,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Symbol(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Symbol(__first) as *const rt::c_void,
        size_of::<unique_ptr_Symbol>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_fc5c(
    __alloc: *mut allocator_unique_ptr_Type,
    __first: *mut unique_ptr_Type,
    __last: *mut unique_ptr_Type,
    __result: *mut unique_ptr_Type,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_unique_ptr_Type(__result) as *mut rt::c_void,
        __to_address_unique_ptr_Type(__first) as *const rt::c_void,
        size_of::<unique_ptr_Type>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9eab(
    __alloc: *mut allocator_vector_string,
    __first: *mut vector_string,
    __last: *mut vector_string,
    __result: *mut vector_string,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_string(__result) as *mut rt::c_void,
        __to_address_vector_string(__first) as *const rt::c_void,
        size_of::<vector_string>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0a2d(
    __alloc: *mut allocator_vector_Declaration_ptr,
    __first: *mut vector_Declaration_ptr,
    __last: *mut vector_Declaration_ptr,
    __result: *mut vector_Declaration_ptr,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_vector_Declaration_ptr(__result) as *mut rt::c_void,
        __to_address_vector_Declaration_ptr(__first) as *const rt::c_void,
        size_of::<vector_Declaration_ptr>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_usize_usize_ptr(
    __alloc: *mut allocator_usize,
    __first: *mut usize,
    __last: *mut usize,
    __result: *mut usize,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_usize(__result) as *mut rt::c_void,
        __to_address_usize(__first) as *const rt::c_void,
        size_of::<usize>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ce07(
    __alloc: *mut allocator_Annotation,
    __first: *mut Annotation,
    __last: *mut Annotation,
    mut __result: *mut Annotation,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_9842);
        __make_exception_guard_0545(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0e26::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Annotation::construct_Annotation_Annotation_0(
                *__alloc,
                __to_address_Annotation(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_9842::__complete(&raw mut guard);
        __allocator_destroy_e79e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_dc0a(
    __alloc: *mut allocator_Binding_LocalLabel_ptr,
    __first: *mut *mut Binding_LocalLabel,
    __last: *mut *mut Binding_LocalLabel,
    __result: *mut *mut Binding_LocalLabel,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Binding_LocalLabel_ptr(__result) as *mut rt::c_void,
        __to_address_Binding_LocalLabel_ptr(__first) as *const rt::c_void,
        size_of::<*mut Binding_LocalLabel>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_BitField_BitField_ptr(
    __alloc: *mut allocator_BitField,
    __first: *mut BitField,
    __last: *mut BitField,
    mut __result: *mut BitField,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_4a56);
        __make_exception_guard_e2fa(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_BitField::construct_BitField_BitField_0(
                *__alloc,
                __to_address_BitField(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_4a56::__complete(&raw mut guard);
        __allocator_destroy_5de6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5c8f(
    __alloc: *mut allocator_BitFieldDeclaration,
    __first: *mut BitFieldDeclaration,
    __last: *mut BitFieldDeclaration,
    __result: *mut BitFieldDeclaration,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_BitFieldDeclaration(__result) as *mut rt::c_void,
        __to_address_BitFieldDeclaration(__first) as *const rt::c_void,
        size_of::<BitFieldDeclaration>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f3fb(
    __alloc: *mut allocator_Block_ptr,
    __first: *mut *mut Block,
    __last: *mut *mut Block,
    __result: *mut *mut Block,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Block_ptr(__result) as *mut rt::c_void,
        __to_address_Block_ptr(__first) as *const rt::c_void,
        size_of::<*mut Block>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_628a(
    __alloc: *mut allocator_Builtin_ptr,
    __first: *mut *mut Builtin,
    __last: *mut *mut Builtin,
    __result: *mut *mut Builtin,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Builtin_ptr(__result) as *mut rt::c_void,
        __to_address_Builtin_ptr(__first) as *const rt::c_void,
        size_of::<*mut Builtin>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5caa(
    __alloc: *mut allocator_ClassFieldExpression,
    __first: *mut ClassFieldExpression,
    __last: *mut ClassFieldExpression,
    mut __result: *mut ClassFieldExpression,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_340f);
        __make_exception_guard_2447(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2935::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ClassFieldExpression::construct_cf45(
                *__alloc,
                __to_address_ClassFieldExpression(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_340f::__complete(&raw mut guard);
        __allocator_destroy_209f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4571(
    __alloc: *mut allocator_ConditionalAnnotation,
    __first: *mut ConditionalAnnotation,
    __last: *mut ConditionalAnnotation,
    mut __result: *mut ConditionalAnnotation,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_964e);
        __make_exception_guard_eabe(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9be8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ConditionalAnnotation::construct_c359(
                *__alloc,
                __to_address_ConditionalAnnotation(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_964e::__complete(&raw mut guard);
        __allocator_destroy_2c69(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0618(
    __alloc: *mut allocator_Declarable_ptr,
    __first: *mut *mut Declarable,
    __last: *mut *mut Declarable,
    __result: *mut *mut Declarable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Declarable_ptr(__result) as *mut rt::c_void,
        __to_address_Declarable_ptr(__first) as *const rt::c_void,
        size_of::<*mut Declarable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_d587(
    __alloc: *mut allocator_Declaration_ptr,
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __result: *mut *mut Declaration,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Declaration_ptr(__result) as *mut rt::c_void,
        __to_address_Declaration_ptr(__first) as *const rt::c_void,
        size_of::<*mut Declaration>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ba9b(
    __alloc: *mut allocator_DefinitionLocation,
    __first: *mut DefinitionLocation,
    __last: *mut DefinitionLocation,
    __result: *mut DefinitionLocation,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_DefinitionLocation(__result) as *mut rt::c_void,
        __to_address_DefinitionLocation(__first) as *const rt::c_void,
        size_of::<DefinitionLocation>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
    __alloc: *mut allocator_Entry,
    __first: *mut EnumDescription_Entry,
    __last: *mut EnumDescription_Entry,
    mut __result: *mut EnumDescription_Entry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_8a0b);
        __make_exception_guard_302b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Entry::construct_Entry_Entry_0(*__alloc, __to_address_Entry(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_8a0b::__complete(&raw mut guard);
        __allocator_destroy_allocator_Entry_08cf(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2335(
    __alloc: *mut allocator_EnumDescription,
    __first: *mut EnumDescription,
    __last: *mut EnumDescription,
    mut __result: *mut EnumDescription,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_a36b);
        __make_exception_guard_1edc(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a9cb::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_EnumDescription::construct_EnumDescription_94f3(
                *__alloc,
                __to_address_EnumDescription(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_a36b::__complete(&raw mut guard);
        __allocator_destroy_8ae8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_81f1(
    __alloc: *mut allocator_EnumEntry,
    __first: *mut EnumEntry,
    __last: *mut EnumEntry,
    mut __result: *mut EnumEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_8247);
        __make_exception_guard_b44a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9d57::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_EnumEntry::construct_EnumEntry_EnumEntry_0(
                *__alloc,
                __to_address_EnumEntry(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_8247::__complete(&raw mut guard);
        __allocator_destroy_27f6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_620c(
    __alloc: *mut allocator_Expression_ptr,
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Expression_ptr(__result) as *mut rt::c_void,
        __to_address_Expression_ptr(__first) as *const rt::c_void,
        size_of::<*mut Expression>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Field_Field_ptr(
    __alloc: *mut allocator_Field,
    __first: *mut Field,
    __last: *mut Field,
    mut __result: *mut Field,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_bcbd);
        __make_exception_guard_f9b4(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Field::construct_Field_Field_0(*__alloc, __to_address_Field(__result), iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_bcbd::__complete(&raw mut guard);
        __allocator_destroy_allocator_Field_9fff(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1325(
    __alloc: *mut allocator_GenericCallable_ptr,
    __first: *mut *mut GenericCallable,
    __last: *mut *mut GenericCallable,
    __result: *mut *mut GenericCallable,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_GenericCallable_ptr(__result) as *mut rt::c_void,
        __to_address_GenericCallable_ptr(__first) as *const rt::c_void,
        size_of::<*mut GenericCallable>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4ead(
    __alloc: *mut allocator_GenericParameter,
    __first: *mut GenericParameter,
    __last: *mut GenericParameter,
    __result: *mut GenericParameter,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_GenericParameter(__result) as *mut rt::c_void,
        __to_address_GenericParameter(__first) as *const rt::c_void,
        size_of::<GenericParameter>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_474f(
    __alloc: *mut allocator_GenericType_ptr,
    __first: *mut *mut GenericType,
    __last: *mut *mut GenericType,
    __result: *mut *mut GenericType,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_GenericType_ptr(__result) as *mut rt::c_void,
        __to_address_GenericType_ptr(__first) as *const rt::c_void,
        size_of::<*mut GenericType>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_48f1(
    __alloc: *mut allocator_KytheInlineMetadata,
    __first: *mut GlobalContext_KytheInlineMetadata,
    __last: *mut GlobalContext_KytheInlineMetadata,
    mut __result: *mut GlobalContext_KytheInlineMetadata,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_001d);
        __make_exception_guard_d27a(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_eb67::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_KytheInlineMetadata::construct_a497(
                *__alloc,
                __to_address_KytheInlineMetadata(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_001d::__complete(&raw mut guard);
        __allocator_destroy_729f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_7101(
    __alloc: *mut allocator_Identifier_ptr,
    __first: *mut *mut Identifier,
    __last: *mut *mut Identifier,
    __result: *mut *mut Identifier,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Identifier_ptr(__result) as *mut rt::c_void,
        __to_address_Identifier_ptr(__first) as *const rt::c_void,
        size_of::<*mut Identifier>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_832b(
    __alloc: *mut allocator_Instruction,
    __first: *mut Instruction,
    __last: *mut Instruction,
    mut __result: *mut Instruction,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_a860);
        __make_exception_guard_f541(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_acf6::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Instruction::construct_Instruction_Instruction_0(
                *__alloc,
                __to_address_Instruction(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_a860::__complete(&raw mut guard);
        __allocator_destroy_ffe9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Item_Item_ptr(
    __alloc: *mut allocator_Item,
    __first: *mut Item,
    __last: *mut Item,
    __result: *mut Item,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Item(__result) as *mut rt::c_void,
        __to_address_Item(__first) as *const rt::c_void,
        size_of::<Item>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cc8f(
    __alloc: *mut allocator_LabelAndTypes,
    __first: *mut LabelAndTypes,
    __last: *mut LabelAndTypes,
    mut __result: *mut LabelAndTypes,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_abc2);
        __make_exception_guard_d23e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e252::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_LabelAndTypes::construct_LabelAndTypes_LabelAndTypes_0(
                *__alloc,
                __to_address_LabelAndTypes(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_abc2::__complete(&raw mut guard);
        __allocator_destroy_4542(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3d7d(
    __alloc: *mut allocator_LabelDeclaration,
    __first: *mut LabelDeclaration,
    __last: *mut LabelDeclaration,
    mut __result: *mut LabelDeclaration,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_8b16);
        __make_exception_guard_027b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_80ea::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_LabelDeclaration::construct_LabelDeclaration_9a45(
                *__alloc,
                __to_address_LabelDeclaration(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_8b16::__complete(&raw mut guard);
        __allocator_destroy_8266(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3cce(
    __alloc: *mut allocator_Macro_ptr,
    __first: *mut *mut Macro,
    __last: *mut *mut Macro,
    __result: *mut *mut Macro,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Macro_ptr(__result) as *mut rt::c_void,
        __to_address_Macro_ptr(__first) as *const rt::c_void,
        size_of::<*mut Macro>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_940a(
    __alloc: *mut allocator_MatchedInput,
    __first: *mut MatchedInput,
    __last: *mut MatchedInput,
    __result: *mut MatchedInput,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_MatchedInput(__result) as *mut rt::c_void,
        __to_address_MatchedInput(__first) as *const rt::c_void,
        size_of::<MatchedInput>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a777(
    __alloc: *mut allocator_Method_ptr,
    __first: *mut *mut Method,
    __last: *mut *mut Method,
    __result: *mut *mut Method,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Method_ptr(__result) as *mut rt::c_void,
        __to_address_Method_ptr(__first) as *const rt::c_void,
        size_of::<*mut Method>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_02b4(
    __alloc: *mut allocator_NameAndExpression,
    __first: *mut NameAndExpression,
    __last: *mut NameAndExpression,
    __result: *mut NameAndExpression,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_NameAndExpression(__result) as *mut rt::c_void,
        __to_address_NameAndExpression(__first) as *const rt::c_void,
        size_of::<NameAndExpression>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ff95(
    __alloc: *mut allocator_NameAndTypeExpression,
    __first: *mut NameAndTypeExpression,
    __last: *mut NameAndTypeExpression,
    __result: *mut NameAndTypeExpression,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_NameAndTypeExpression(__result) as *mut rt::c_void,
        __to_address_NameAndTypeExpression(__first) as *const rt::c_void,
        size_of::<NameAndTypeExpression>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e7d7(
    __alloc: *mut allocator_Namespace_ptr,
    __first: *mut *mut Namespace,
    __last: *mut *mut Namespace,
    __result: *mut *mut Namespace,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Namespace_ptr(__result) as *mut rt::c_void,
        __to_address_Namespace_ptr(__first) as *const rt::c_void,
        size_of::<*mut Namespace>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_445d(
    __alloc: *mut allocator_ObjectSlotKind,
    __first: *mut ObjectSlotKind,
    __last: *mut ObjectSlotKind,
    __result: *mut ObjectSlotKind,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_ObjectSlotKind(__result) as *mut rt::c_void,
        __to_address_ObjectSlotKind(__first) as *const rt::c_void,
        size_of::<ObjectSlotKind>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0b1b(
    __alloc: *mut allocator_ParseResult,
    __first: *mut ParseResult,
    __last: *mut ParseResult,
    mut __result: *mut ParseResult,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_952b);
        __make_exception_guard_a424(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_40bd::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_ParseResult::construct_ParseResult_ParseResult_0(
                *__alloc,
                __to_address_ParseResult(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_952b::__complete(&raw mut guard);
        __allocator_destroy_c6fa(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ff92(
    __alloc: *mut allocator_RuntimeFunction_ptr,
    __first: *mut *mut RuntimeFunction,
    __last: *mut *mut RuntimeFunction,
    __result: *mut *mut RuntimeFunction,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_RuntimeFunction_ptr(__result) as *mut rt::c_void,
        __to_address_RuntimeFunction_ptr(__first) as *const rt::c_void,
        size_of::<*mut RuntimeFunction>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e4b7(
    __alloc: *mut allocator_Signature,
    __first: *mut Signature,
    __last: *mut Signature,
    mut __result: *mut Signature,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_2e44);
        __make_exception_guard_19c7(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d905::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Signature::construct_Signature_Signature_0(
                *__alloc,
                __to_address_Signature(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_2e44::__complete(&raw mut guard);
        __allocator_destroy_86f9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_SourceId_SourceId_ptr(
    __alloc: *mut allocator_SourceId,
    __first: *mut SourceId,
    __last: *mut SourceId,
    __result: *mut SourceId,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SourceId(__result) as *mut rt::c_void,
        __to_address_SourceId(__first) as *const rt::c_void,
        size_of::<SourceId>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0b52(
    __alloc: *mut allocator_SourcePosition,
    __first: *mut SourcePosition,
    __last: *mut SourcePosition,
    __result: *mut SourcePosition,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_SourcePosition(__result) as *mut rt::c_void,
        __to_address_SourcePosition(__first) as *const rt::c_void,
        size_of::<SourcePosition>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ebe4(
    __alloc: *mut allocator_Statement_ptr,
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Statement_ptr(__result) as *mut rt::c_void,
        __to_address_Statement_ptr(__first) as *const rt::c_void,
        size_of::<*mut Statement>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a62a(
    __alloc: *mut allocator_StructFieldExpression,
    __first: *mut StructFieldExpression,
    __last: *mut StructFieldExpression,
    __result: *mut StructFieldExpression,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_StructFieldExpression(__result) as *mut rt::c_void,
        __to_address_StructFieldExpression(__first) as *const rt::c_void,
        size_of::<StructFieldExpression>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5a7e(
    __alloc: *mut allocator_Symbol_ptr,
    __first: *mut *mut Symbol,
    __last: *mut *mut Symbol,
    __result: *mut *mut Symbol,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Symbol_ptr(__result) as *mut rt::c_void,
        __to_address_Symbol_ptr(__first) as *const rt::c_void,
        size_of::<*mut Symbol>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_882c(
    __alloc: *mut allocator_TorqueMessage,
    __first: *mut TorqueMessage,
    __last: *mut TorqueMessage,
    mut __result: *mut TorqueMessage,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_65a3);
        __make_exception_guard_43f0(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7fb3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TorqueMessage::construct_TorqueMessage_TorqueMessage_0(
                *__alloc,
                __to_address_TorqueMessage(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_65a3::__complete(&raw mut guard);
        __allocator_destroy_4497(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_98b8(
    __alloc: *mut allocator_TryHandler_ptr,
    __first: *mut *mut TryHandler,
    __last: *mut *mut TryHandler,
    __result: *mut *mut TryHandler,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TryHandler_ptr(__result) as *mut rt::c_void,
        __to_address_TryHandler_ptr(__first) as *const rt::c_void,
        size_of::<*mut TryHandler>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e889(
    __alloc: *mut allocator_TypeAlias_ptr,
    __first: *mut *mut TypeAlias,
    __last: *mut *mut TypeAlias,
    __result: *mut *mut TypeAlias,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TypeAlias_ptr(__result) as *mut rt::c_void,
        __to_address_TypeAlias_ptr(__first) as *const rt::c_void,
        size_of::<*mut TypeAlias>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f76b(
    __alloc: *mut allocator_TypeChecker,
    __first: *mut TypeChecker,
    __last: *mut TypeChecker,
    mut __result: *mut TypeChecker,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_b514);
        __make_exception_guard_181e(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8d96::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_TypeChecker::construct_TypeChecker_TypeChecker_0(
                *__alloc,
                __to_address_TypeChecker(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_b514::__complete(&raw mut guard);
        __allocator_destroy_d98c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_95ee(
    __alloc: *mut allocator_TypeConstraint,
    __first: *mut TypeConstraint,
    __last: *mut TypeConstraint,
    __result: *mut TypeConstraint,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TypeConstraint(__result) as *mut rt::c_void,
        __to_address_TypeConstraint(__first) as *const rt::c_void,
        size_of::<TypeConstraint>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_1c01(
    __alloc: *mut allocator_TypeExpression_ptr,
    __first: *mut *mut TypeExpression,
    __last: *mut *mut TypeExpression,
    __result: *mut *mut TypeExpression,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TypeExpression_ptr(__result) as *mut rt::c_void,
        __to_address_TypeExpression_ptr(__first) as *const rt::c_void,
        size_of::<*mut TypeExpression>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5491(
    __alloc: *mut allocator_TypeswitchCase,
    __first: *mut TypeswitchCase,
    __last: *mut TypeswitchCase,
    __result: *mut TypeswitchCase,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_TypeswitchCase(__result) as *mut rt::c_void,
        __to_address_TypeswitchCase(__first) as *const rt::c_void,
        size_of::<TypeswitchCase>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_9af8(
    __alloc: *mut allocator_Value_ptr,
    __first: *mut *mut Value,
    __last: *mut *mut Value,
    __result: *mut *mut Value,
) {
    // Casting to void* to suppress clang complaining that this is technically UB.
    rt::memcpy(
        __to_address_Value_ptr(__result) as *mut rt::c_void,
        __to_address_Value_ptr(__first) as *const rt::c_void,
        size_of::<*mut Value>().wrapping_mul(rt::ptr_diff(__last, __first) as usize),
    );
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8053(
    __alloc: *mut allocator_VisitResult,
    __first: *mut VisitResult,
    __last: *mut VisitResult,
    mut __result: *mut VisitResult,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_ebb0);
        __make_exception_guard_8e2b(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0ac5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_VisitResult::construct_VisitResult_VisitResult_0(
                *__alloc,
                __to_address_VisitResult(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_ebb0::__complete(&raw mut guard);
        __allocator_destroy_a9cb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_35aa(
    __alloc: *mut allocator_Parameter,
    __first: *mut Function_Parameter,
    __last: *mut Function_Parameter,
    mut __result: *mut Function_Parameter,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_38ce);
        __make_exception_guard_90e0(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ed95::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_Parameter::construct_Parameter_Parameter_0(
                *__alloc,
                __to_address_Parameter(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_38ce::__complete(&raw mut guard);
        __allocator_destroy_dcc8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a0b9(
    __alloc: *mut allocator_JsonValue,
    __first: *mut JsonValue,
    __last: *mut JsonValue,
    mut __result: *mut JsonValue,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions_9d08);
        __make_exception_guard_cab6(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6ada::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let ___guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits_allocator_JsonValue::construct_JsonValue_JsonValue_0(
                *__alloc,
                __to_address_JsonValue(__result),
                iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions_9d08::__complete(&raw mut guard);
        __allocator_destroy_95b4(__alloc, __first, __last);
    }
}
