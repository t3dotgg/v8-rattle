// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::lib::__iterator::move_iterator::{move_iterator_string_ptr, move_iterator_string_ptr_ptr};
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__memory::allocator::{
    allocator_pair_string_string, allocator_string, allocator_string_ptr, allocator_usize,
};
use crate::lib::__memory::allocator_traits::{allocator_traits_allocator_string, allocator_traits_allocator_string_ptr};
use crate::lib::__memory::pointer_traits::{__to_address_pair_string_string, __to_address_string};
use crate::lib::__split_buffer::{
    __split_buffer_511f, __split_buffer_pointer_layout_1e63, __split_buffer_size_layout_9e88,
    __split_buffer_size_layout_a64d, __split_buffer_size_layout_fe78, __split_buffer_string_a8b6,
    __split_buffer_string_a8b6__ConstructTransaction, __split_buffer_string_ptr_3201,
    __split_buffer_string_ptr_3201__ConstructTransaction, __split_buffer_usize_3b9e,
};
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__type_traits::is_trivially_destructible::is_trivially_destructible_string_ptr;
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::move_::{
    move__3eb2, move__Type_ptr_ptr_Type_ptr_ptr, move__f592, move__f63f, move__string_ptr_ptr_string_ptr_ptr,
    move__string_ptr_string_ptr,
};
use crate::src::torque::copies::lib::__algorithm::move_backward::{
    move_backward_8139, move_backward_string_ptr_ptr_string_ptr_ptr,
};
use crate::src::torque::copies::lib::__iterator::distance::{
    distance_move_iterator_Block_ptr_ptr_ptr, distance_move_iterator_Identifier_ptr_ptr,
    distance_move_iterator_JsonObject_ptr_ptr, distance_move_iterator_Type_ptr_ptr, distance_move_iterator_string_ptr,
    distance_move_iterator_string_ptr_ptr,
};
use crate::src::torque::copies::lib::__iterator::move_iterator::{
    move_iterator_Block_ptr_ptr_ptr, move_iterator_Identifier_ptr_ptr, move_iterator_JsonObject_ptr_ptr,
    move_iterator_Type_ptr_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_Instruction_ptr, __wrap_iter_TypeChecker_ptr,
    __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
};
use crate::src::torque::copies::lib::__memory::allocate_at_least::{
    __allocate_at_least_0745, __allocate_at_least_075e, __allocate_at_least_0768, __allocate_at_least_079f,
    __allocate_at_least_0b41, __allocate_at_least_1079, __allocate_at_least_13f7, __allocate_at_least_1ab9,
    __allocate_at_least_24ba, __allocate_at_least_2d70, __allocate_at_least_2fb9, __allocate_at_least_3060,
    __allocate_at_least_3a45, __allocate_at_least_3aa3, __allocate_at_least_3dcb, __allocate_at_least_4117,
    __allocate_at_least_427f, __allocate_at_least_5454, __allocate_at_least_5650, __allocate_at_least_58e2,
    __allocate_at_least_5921, __allocate_at_least_5ff9, __allocate_at_least_63f8, __allocate_at_least_6440,
    __allocate_at_least_66b0, __allocate_at_least_670c, __allocate_at_least_67d5, __allocate_at_least_69fd,
    __allocate_at_least_6d5b, __allocate_at_least_702a, __allocate_at_least_714e, __allocate_at_least_7885,
    __allocate_at_least_790e, __allocate_at_least_7b8d, __allocate_at_least_8104, __allocate_at_least_81c3,
    __allocate_at_least_8561, __allocate_at_least_86ee, __allocate_at_least_88c0, __allocate_at_least_8dc6,
    __allocate_at_least_8fac, __allocate_at_least_9bd1, __allocate_at_least_9bf3, __allocate_at_least_a5a4,
    __allocate_at_least_a8bf, __allocate_at_least_a9b0, __allocate_at_least_ae27,
    __allocate_at_least_allocator_Entry_de42, __allocate_at_least_allocator_Field_4c7d,
    __allocate_at_least_allocator_Item_2d3c, __allocate_at_least_allocator_string_bb20,
    __allocate_at_least_allocator_usize_ac25, __allocate_at_least_b100, __allocate_at_least_b186,
    __allocate_at_least_b9df, __allocate_at_least_baa3, __allocate_at_least_bca9, __allocate_at_least_c004,
    __allocate_at_least_c33b, __allocate_at_least_c560, __allocate_at_least_c733, __allocate_at_least_c973,
    __allocate_at_least_c990, __allocate_at_least_ca7c, __allocate_at_least_cc60, __allocate_at_least_ccb9,
    __allocate_at_least_d2a9, __allocate_at_least_d2e4, __allocate_at_least_d478, __allocate_at_least_d89e,
    __allocate_at_least_da13, __allocate_at_least_db4b, __allocate_at_least_dd5f, __allocate_at_least_def3,
    __allocate_at_least_e182, __allocate_at_least_e627, __allocate_at_least_e70f, __allocate_at_least_e7c6,
    __allocate_at_least_f638, __allocate_at_least_fe93, __allocate_at_least_ffd0,
};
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
    allocator_TorqueMessage, allocator_TryHandler_ptr, allocator_TypeAlias_ptr, allocator_TypeChecker,
    allocator_TypeConstraint, allocator_TypeExpression_ptr, allocator_TypeswitchCase, allocator_Value_ptr,
    allocator_VisitResult, allocator_const_AggregateType_ptr, allocator_const_BuiltinPointerType_ptr,
    allocator_const_ClassType_ptr, allocator_const_ExternMacro_ptr, allocator_const_Item_ptr,
    allocator_const_JsonObject_ptr, allocator_const_Type_ptr, allocator_optional_const_Type_ptr,
    allocator_pair_GenericCallable_ptr_string, allocator_pair_TorqueMacro_ptr_SourceId,
    allocator_pair_string_JsonValue, allocator_unique_ptr_AggregateType, allocator_unique_ptr_AstNode,
    allocator_unique_ptr_Binding_LocalLabel, allocator_unique_ptr_Binding_LocalValue,
    allocator_unique_ptr_BitFieldStructType, allocator_unique_ptr_Declarable, allocator_unique_ptr_InstanceTypeTree,
    allocator_unique_ptr_Namespace, allocator_unique_ptr_Rule, allocator_unique_ptr_Symbol, allocator_unique_ptr_Type,
    allocator_vector_Declaration_ptr, allocator_vector_string,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_182f, allocator_traits_1fc9, allocator_traits_2940, allocator_traits_3088, allocator_traits_3b30,
    allocator_traits_65ad, allocator_traits_7751, allocator_traits_ac68, allocator_traits_allocator_Annotation,
    allocator_traits_allocator_Binding_LocalLabel_ptr, allocator_traits_allocator_BitField,
    allocator_traits_allocator_BitFieldDeclaration, allocator_traits_allocator_Block_ptr,
    allocator_traits_allocator_Block_ptr_ptr, allocator_traits_allocator_Builtin_ptr,
    allocator_traits_allocator_ClassFieldExpression, allocator_traits_allocator_ConditionalAnnotation,
    allocator_traits_allocator_Declarable_ptr, allocator_traits_allocator_Declaration_ptr,
    allocator_traits_allocator_DefinitionLocation, allocator_traits_allocator_Entry,
    allocator_traits_allocator_EnumDescription, allocator_traits_allocator_EnumEntry,
    allocator_traits_allocator_Expression_ptr, allocator_traits_allocator_Field,
    allocator_traits_allocator_GenericCallable_ptr, allocator_traits_allocator_GenericParameter,
    allocator_traits_allocator_GenericType_ptr, allocator_traits_allocator_Identifier_ptr,
    allocator_traits_allocator_Instruction, allocator_traits_allocator_Item, allocator_traits_allocator_JsonValue,
    allocator_traits_allocator_KytheInlineMetadata, allocator_traits_allocator_LabelAndTypes,
    allocator_traits_allocator_LabelDeclaration, allocator_traits_allocator_Macro_ptr,
    allocator_traits_allocator_MatchedInput, allocator_traits_allocator_Method_ptr,
    allocator_traits_allocator_NameAndExpression, allocator_traits_allocator_NameAndTypeExpression,
    allocator_traits_allocator_Namespace_ptr, allocator_traits_allocator_ObjectSlotKind,
    allocator_traits_allocator_Parameter, allocator_traits_allocator_ParseResult,
    allocator_traits_allocator_RuntimeFunction_ptr, allocator_traits_allocator_Signature,
    allocator_traits_allocator_SourceId, allocator_traits_allocator_SourcePosition,
    allocator_traits_allocator_Statement_ptr, allocator_traits_allocator_StructFieldExpression,
    allocator_traits_allocator_Symbol_ptr, allocator_traits_allocator_TorqueMessage,
    allocator_traits_allocator_TryHandler_ptr, allocator_traits_allocator_TypeAlias_ptr,
    allocator_traits_allocator_TypeChecker, allocator_traits_allocator_TypeConstraint,
    allocator_traits_allocator_TypeExpression_ptr, allocator_traits_allocator_TypeswitchCase,
    allocator_traits_allocator_Value_ptr, allocator_traits_allocator_VisitResult,
    allocator_traits_allocator_const_ClassType_ptr, allocator_traits_allocator_const_ExternMacro_ptr,
    allocator_traits_allocator_const_Item_ptr, allocator_traits_allocator_const_JsonObject_ptr,
    allocator_traits_allocator_const_Type_ptr, allocator_traits_allocator_pair_string_JsonValue,
    allocator_traits_allocator_unique_ptr_AstNode, allocator_traits_allocator_unique_ptr_Declarable,
    allocator_traits_allocator_unique_ptr_Namespace, allocator_traits_allocator_unique_ptr_Rule,
    allocator_traits_allocator_unique_ptr_Symbol, allocator_traits_allocator_unique_ptr_Type,
    allocator_traits_allocator_vector_Declaration_ptr, allocator_traits_allocator_vector_string, allocator_traits_d086,
    allocator_traits_d24b, allocator_traits_faab,
};
use crate::src::torque::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6,
    __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69, __to_address_19b4, __to_address_Annotation,
    __to_address_Binding_LocalLabel_ptr, __to_address_BitField, __to_address_BitFieldDeclaration,
    __to_address_Block_ptr, __to_address_Block_ptr_ptr, __to_address_Builtin_ptr, __to_address_ClassFieldExpression,
    __to_address_ConditionalAnnotation, __to_address_Declarable_ptr, __to_address_Declaration_ptr,
    __to_address_DefinitionLocation, __to_address_Entry, __to_address_EnumDescription, __to_address_EnumEntry,
    __to_address_Expression_ptr, __to_address_Field, __to_address_GenericCallable_ptr, __to_address_GenericParameter,
    __to_address_GenericType_ptr, __to_address_Identifier_ptr, __to_address_Instruction, __to_address_Item,
    __to_address_JsonValue, __to_address_KytheInlineMetadata, __to_address_LabelAndTypes,
    __to_address_LabelDeclaration, __to_address_Macro_ptr, __to_address_MatchedInput, __to_address_Method_ptr,
    __to_address_NameAndExpression, __to_address_NameAndTypeExpression, __to_address_Namespace_ptr,
    __to_address_ObjectSlotKind, __to_address_Parameter, __to_address_ParseResult, __to_address_RuntimeFunction_ptr,
    __to_address_Signature, __to_address_SourceId, __to_address_SourcePosition, __to_address_Statement_ptr,
    __to_address_StructFieldExpression, __to_address_Symbol_ptr, __to_address_TorqueMessage,
    __to_address_TryHandler_ptr, __to_address_TypeAlias_ptr, __to_address_TypeChecker, __to_address_TypeConstraint,
    __to_address_TypeExpression_ptr, __to_address_TypeswitchCase, __to_address_Value_ptr, __to_address_VisitResult,
    __to_address_const_AggregateType_ptr, __to_address_const_BuiltinPointerType_ptr, __to_address_const_ClassType_ptr,
    __to_address_const_ExternMacro_ptr, __to_address_const_Item_ptr, __to_address_optional_const_Type_ptr,
    __to_address_pair_GenericCallable_ptr_string, __to_address_pair_TorqueMacro_ptr_SourceId,
    __to_address_pair_string_JsonValue, __to_address_string_ptr, __to_address_unique_ptr_AggregateType,
    __to_address_unique_ptr_AstNode, __to_address_unique_ptr_Binding_LocalLabel,
    __to_address_unique_ptr_Binding_LocalValue, __to_address_unique_ptr_BitFieldStructType,
    __to_address_unique_ptr_Declarable, __to_address_unique_ptr_InstanceTypeTree, __to_address_unique_ptr_Namespace,
    __to_address_unique_ptr_Rule, __to_address_unique_ptr_Symbol, __to_address_unique_ptr_Type, __to_address_usize,
    __to_address_vector_Declaration_ptr, __to_address_vector_string,
};
use crate::src::torque::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_relocate_02b4, __uninitialized_allocator_relocate_0618,
    __uninitialized_allocator_relocate_0a2d, __uninitialized_allocator_relocate_0b1b,
    __uninitialized_allocator_relocate_0b52, __uninitialized_allocator_relocate_12f7,
    __uninitialized_allocator_relocate_1325, __uninitialized_allocator_relocate_1458,
    __uninitialized_allocator_relocate_17a3, __uninitialized_allocator_relocate_1c01,
    __uninitialized_allocator_relocate_232d, __uninitialized_allocator_relocate_2335,
    __uninitialized_allocator_relocate_35aa, __uninitialized_allocator_relocate_3cce,
    __uninitialized_allocator_relocate_3d7d, __uninitialized_allocator_relocate_3f14,
    __uninitialized_allocator_relocate_445d, __uninitialized_allocator_relocate_4571,
    __uninitialized_allocator_relocate_474f, __uninitialized_allocator_relocate_48f1,
    __uninitialized_allocator_relocate_4e54, __uninitialized_allocator_relocate_4ead,
    __uninitialized_allocator_relocate_4f7d, __uninitialized_allocator_relocate_5491,
    __uninitialized_allocator_relocate_5a7e, __uninitialized_allocator_relocate_5c8f,
    __uninitialized_allocator_relocate_5caa, __uninitialized_allocator_relocate_5db7,
    __uninitialized_allocator_relocate_620c, __uninitialized_allocator_relocate_628a,
    __uninitialized_allocator_relocate_6424, __uninitialized_allocator_relocate_65bd,
    __uninitialized_allocator_relocate_7101, __uninitialized_allocator_relocate_739a,
    __uninitialized_allocator_relocate_7db1, __uninitialized_allocator_relocate_8053,
    __uninitialized_allocator_relocate_81f1, __uninitialized_allocator_relocate_832b,
    __uninitialized_allocator_relocate_882c, __uninitialized_allocator_relocate_88a5,
    __uninitialized_allocator_relocate_940a, __uninitialized_allocator_relocate_95ee,
    __uninitialized_allocator_relocate_96de, __uninitialized_allocator_relocate_98b8,
    __uninitialized_allocator_relocate_98d3, __uninitialized_allocator_relocate_9af8,
    __uninitialized_allocator_relocate_9b40, __uninitialized_allocator_relocate_9eab,
    __uninitialized_allocator_relocate_a052, __uninitialized_allocator_relocate_a0b9,
    __uninitialized_allocator_relocate_a47d, __uninitialized_allocator_relocate_a5ef,
    __uninitialized_allocator_relocate_a62a, __uninitialized_allocator_relocate_a777,
    __uninitialized_allocator_relocate_ad41, __uninitialized_allocator_relocate_allocator_BitField_BitField_ptr,
    __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr,
    __uninitialized_allocator_relocate_allocator_Field_Field_ptr,
    __uninitialized_allocator_relocate_allocator_Item_Item_ptr,
    __uninitialized_allocator_relocate_allocator_SourceId_SourceId_ptr,
    __uninitialized_allocator_relocate_allocator_string_string_ptr,
    __uninitialized_allocator_relocate_allocator_usize_usize_ptr, __uninitialized_allocator_relocate_ba9b,
    __uninitialized_allocator_relocate_c0ea, __uninitialized_allocator_relocate_c415,
    __uninitialized_allocator_relocate_cc8f, __uninitialized_allocator_relocate_ce07,
    __uninitialized_allocator_relocate_d587, __uninitialized_allocator_relocate_dc0a,
    __uninitialized_allocator_relocate_e4b7, __uninitialized_allocator_relocate_e7d7,
    __uninitialized_allocator_relocate_e889, __uninitialized_allocator_relocate_ebe4,
    __uninitialized_allocator_relocate_f3fb, __uninitialized_allocator_relocate_f76b,
    __uninitialized_allocator_relocate_faa3, __uninitialized_allocator_relocate_fc5c,
    __uninitialized_allocator_relocate_ff92, __uninitialized_allocator_relocate_ff95,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__optional::optional::optional_const_Type_ptr;
use crate::src::torque::copies::lib::__type_traits::is_trivially_destructible::is_trivially_destructible_Block_ptr_ptr;
use crate::src::torque::copies::lib::__utility::pair::{
    pair_GenericCallable_ptr_string, pair_SourcePosition_SourcePosition, pair_TorqueMacro_ptr_SourceId,
    pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__utility::swap::{
    swap_0362, swap_4d05, swap_AggregateType_ptr_ptr, swap_Annotation_ptr, swap_Binding_LocalLabel_ptr_ptr,
    swap_BitFieldDeclaration_ptr, swap_BitField_ptr, swap_Block_ptr_ptr, swap_Block_ptr_ptr_ptr,
    swap_BuiltinPointerType_ptr_ptr, swap_Builtin_ptr_ptr, swap_ClassFieldExpression_ptr, swap_ClassType_ptr_ptr,
    swap_ConditionalAnnotation_ptr, swap_Declarable_ptr_ptr, swap_Declaration_ptr_ptr, swap_DefinitionLocation_ptr,
    swap_Entry_ptr, swap_EnumDescription_ptr, swap_EnumEntry_ptr, swap_Expression_ptr_ptr, swap_ExternMacro_ptr_ptr,
    swap_Field_ptr, swap_GenericCallable_ptr_ptr, swap_GenericParameter_ptr, swap_GenericType_ptr_ptr,
    swap_Identifier_ptr_ptr, swap_Instruction_ptr, swap_Item_ptr, swap_Item_ptr_ptr, swap_JsonObject_ptr_ptr,
    swap_JsonValue_ptr, swap_KytheInlineMetadata_ptr, swap_LabelAndTypes_ptr, swap_LabelDeclaration_ptr,
    swap_Macro_ptr_ptr, swap_MatchedInput_ptr, swap_Method_ptr_ptr, swap_NameAndExpression_ptr,
    swap_NameAndTypeExpression_ptr, swap_Namespace_ptr_ptr, swap_ObjectSlotKind_ptr, swap_Parameter_ptr,
    swap_ParseResult_ptr, swap_RuntimeFunction_ptr_ptr, swap_Signature_ptr, swap_SourceId_ptr, swap_SourcePosition_ptr,
    swap_Statement_ptr_ptr, swap_StructFieldExpression_ptr, swap_Symbol_ptr_ptr, swap_TorqueMessage_ptr,
    swap_TryHandler_ptr_ptr, swap_TypeAlias_ptr_ptr, swap_TypeChecker_ptr, swap_TypeConstraint_ptr,
    swap_TypeExpression_ptr_ptr, swap_Type_ptr_ptr, swap_TypeswitchCase_ptr, swap_Value_ptr_ptr, swap_VisitResult_ptr,
    swap_a635, swap_ad13, swap_efad, swap_fd57, swap_optional_const_Type_ptr_ptr, swap_pair_string_JsonValue_ptr,
    swap_pair_string_string_ptr, swap_string_ptr, swap_string_ptr_ptr, swap_unique_ptr_AggregateType_ptr,
    swap_unique_ptr_AstNode_ptr, swap_unique_ptr_Declarable_ptr, swap_unique_ptr_InstanceTypeTree_ptr,
    swap_unique_ptr_Namespace_ptr, swap_unique_ptr_Rule_ptr, swap_unique_ptr_Symbol_ptr, swap_unique_ptr_Type_ptr,
    swap_usize, swap_usize_ptr, swap_vector_Declaration_ptr_ptr, swap_vector_string_ptr,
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
pub struct __split_buffer_pointer_layout_d925 {
    pub __front_cap_: *mut *mut *mut Block,
    pub __begin_: *mut *mut *mut Block,
    pub __end_: *mut *mut *mut Block,
    pub __back_cap_: *mut *mut *mut Block,
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_new_3f20b() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut string>(),
            __begin_: std::ptr::null_mut::<*mut string>(),
            __end_: std::ptr::null_mut::<*mut string>(),
            __back_cap_: std::ptr::null_mut::<*mut string>(),
        }
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut *mut Block>(),
            __begin_: std::ptr::null_mut::<*mut *mut Block>(),
            __end_: std::ptr::null_mut::<*mut *mut Block>(),
            __back_cap_: std::ptr::null_mut::<*mut *mut Block>(),
        }
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_string_ptr_ref_51928(__alloc: allocator_string_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut string>(),
            __begin_: std::ptr::null_mut::<*mut string>(),
            __end_: std::ptr::null_mut::<*mut string>(),
            __back_cap_: std::ptr::null_mut::<*mut string>(),
        }
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn new_allocator_Block_ptr_ptr_ref(__alloc: allocator_Block_ptr_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut *mut Block>(),
            __begin_: std::ptr::null_mut::<*mut *mut Block>(),
            __end_: std::ptr::null_mut::<*mut *mut Block>(),
            __back_cap_: std::ptr::null_mut::<*mut *mut Block>(),
        }
    }

    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut *mut Block { (*this).__front_cap_ }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut *mut Block { (*this).__begin_ }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut *mut Block { (*this).__end_ }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_size_const_47261(this: *const Self) -> usize {
        rt::ptr_diff((*this).__end_, (*this).__begin_) as usize
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).__end_, (*this).__begin_) as usize }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr_empty_const_ab63a(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { (*this).__begin_ == (*this).__end_ }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__front_cap_) as usize
    }

    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Block_ptr_ptr {
        this as *mut allocator_Block_ptr_ptr
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_data_string_ptr_ptr_16129(this: *mut Self, __new_first: *mut *mut string) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut *mut Block) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_83188(
        this: *mut Self,
        __new_begin: *mut *mut string,
        __new_end: *mut *mut string,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn __set_valid_range_Block_ptr_ptr_ptr(
        this: *mut Self,
        __new_begin: *mut *mut *mut Block,
        __new_end: *mut *mut *mut Block,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = __new_end;
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_valid_range_string_ptr_ptr_usize_c4454(
        this: *mut Self,
        __new_begin: *mut *mut string,
        __new_size: usize,
    ) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut *mut Block, __new_size: usize) {
        (*this).__begin_ = __new_begin;
        (*this).__end_ = (*this).__begin_.add(__new_size);
    }

    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut *mut Block) { (*this).__end_ = __new_end; }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___set_capacity_usize_f52f7(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) {
        (*this).__back_cap_ = (*this).__front_cap_.add(__new_capacity);
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___front_spare_const_daa5d(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn __Cr___back_spare_const_2dbde(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__back_cap_, (*this).__end_) as usize
    }
}

impl __split_buffer_pointer_layout_1e63 {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut string { (*this).__end_.sub(1) }

    #[inline]
    pub unsafe fn __Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_cea36(
        this: *mut Self,
        __other: *mut Self,
    ) {
        swap_string_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_string_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_string_ptr_ptr(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        swap_string_ptr_ptr(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }
}

impl __split_buffer_pointer_layout_d925 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Block_ptr_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Block_ptr_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_Block_ptr_ptr_ptr(&raw mut (*this).__back_cap_, &raw mut (*__other).__back_cap_);
        swap_Block_ptr_ptr_ptr(&raw mut (*this).__end_, &raw mut (*__other).__end_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_465a {
    pub __front_cap_: *mut *const JsonObject,
    pub __begin_: *mut *const JsonObject,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_3733 {
    pub __front_cap_: *mut *const AggregateType,
    pub __begin_: *mut *const AggregateType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_81de {
    pub __front_cap_: *mut *const BuiltinPointerType,
    pub __begin_: *mut *const BuiltinPointerType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_78c4 {
    pub __front_cap_: *mut *const ClassType,
    pub __begin_: *mut *const ClassType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_269e {
    pub __front_cap_: *mut *const ExternMacro,
    pub __begin_: *mut *const ExternMacro,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_84e5 {
    pub __front_cap_: *mut *const Item,
    pub __begin_: *mut *const Item,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_1c0f {
    pub __front_cap_: *mut *const Type,
    pub __begin_: *mut *const Type,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_3066 {
    pub __front_cap_: *mut optional_const_Type_ptr,
    pub __begin_: *mut optional_const_Type_ptr,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_2232 {
    pub __front_cap_: *mut pair_string_JsonValue,
    pub __begin_: *mut pair_string_JsonValue,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5661 {
    pub __front_cap_: *mut pair_GenericCallable_ptr_string,
    pub __begin_: *mut pair_GenericCallable_ptr_string,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_47fb {
    pub __front_cap_: *mut pair_SourcePosition_SourcePosition,
    pub __begin_: *mut pair_SourcePosition_SourcePosition,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_bb55 {
    pub __front_cap_: *mut pair_TorqueMacro_ptr_SourceId,
    pub __begin_: *mut pair_TorqueMacro_ptr_SourceId,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_6b53 {
    pub __front_cap_: *mut unique_ptr_InstanceTypeTree,
    pub __begin_: *mut unique_ptr_InstanceTypeTree,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_84d2 {
    pub __front_cap_: *mut unique_ptr_AggregateType,
    pub __begin_: *mut unique_ptr_AggregateType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d7f5 {
    pub __front_cap_: *mut unique_ptr_AstNode,
    pub __begin_: *mut unique_ptr_AstNode,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0fa1 {
    pub __front_cap_: *mut unique_ptr_Binding_LocalLabel,
    pub __begin_: *mut unique_ptr_Binding_LocalLabel,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_e019 {
    pub __front_cap_: *mut unique_ptr_Binding_LocalValue,
    pub __begin_: *mut unique_ptr_Binding_LocalValue,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_a633 {
    pub __front_cap_: *mut unique_ptr_BitFieldStructType,
    pub __begin_: *mut unique_ptr_BitFieldStructType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_c04d {
    pub __front_cap_: *mut unique_ptr_Declarable,
    pub __begin_: *mut unique_ptr_Declarable,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_c008 {
    pub __front_cap_: *mut unique_ptr_Namespace,
    pub __begin_: *mut unique_ptr_Namespace,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ac24 {
    pub __front_cap_: *mut unique_ptr_Rule,
    pub __begin_: *mut unique_ptr_Rule,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0e43 {
    pub __front_cap_: *mut unique_ptr_Symbol,
    pub __begin_: *mut unique_ptr_Symbol,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_cafb {
    pub __front_cap_: *mut unique_ptr_Type,
    pub __begin_: *mut unique_ptr_Type,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_b95a {
    pub __front_cap_: *mut vector_string,
    pub __begin_: *mut vector_string,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_93f9 {
    pub __front_cap_: *mut vector_Declaration_ptr,
    pub __begin_: *mut vector_Declaration_ptr,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_3f83 {
    pub __front_cap_: *mut Annotation,
    pub __begin_: *mut Annotation,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_eb8b {
    pub __front_cap_: *mut *mut Binding_LocalLabel,
    pub __begin_: *mut *mut Binding_LocalLabel,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_97b6 {
    pub __front_cap_: *mut BitField,
    pub __begin_: *mut BitField,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_de63 {
    pub __front_cap_: *mut BitFieldDeclaration,
    pub __begin_: *mut BitFieldDeclaration,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_6196 {
    pub __front_cap_: *mut *mut Block,
    pub __begin_: *mut *mut Block,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_3a46 {
    pub __front_cap_: *mut *mut Builtin,
    pub __begin_: *mut *mut Builtin,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_1150 {
    pub __front_cap_: *mut ClassFieldExpression,
    pub __begin_: *mut ClassFieldExpression,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5929 {
    pub __front_cap_: *mut ConditionalAnnotation,
    pub __begin_: *mut ConditionalAnnotation,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_39ae {
    pub __front_cap_: *mut *mut Declarable,
    pub __begin_: *mut *mut Declarable,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_caff {
    pub __front_cap_: *mut *mut Declaration,
    pub __begin_: *mut *mut Declaration,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_1092 {
    pub __front_cap_: *mut DefinitionLocation,
    pub __begin_: *mut DefinitionLocation,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_05c1 {
    pub __front_cap_: *mut EnumDescription,
    pub __begin_: *mut EnumDescription,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_662f {
    pub __front_cap_: *mut EnumDescription_Entry,
    pub __begin_: *mut EnumDescription_Entry,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_56bd {
    pub __front_cap_: *mut EnumEntry,
    pub __begin_: *mut EnumEntry,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_f717 {
    pub __front_cap_: *mut *mut Expression,
    pub __begin_: *mut *mut Expression,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_d14c {
    pub __front_cap_: *mut Field,
    pub __begin_: *mut Field,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5860 {
    pub __front_cap_: *mut *mut GenericCallable,
    pub __begin_: *mut *mut GenericCallable,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_726a {
    pub __front_cap_: *mut GenericParameter,
    pub __begin_: *mut GenericParameter,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0eff {
    pub __front_cap_: *mut *mut GenericType,
    pub __begin_: *mut *mut GenericType,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_0254 {
    pub __front_cap_: *mut GlobalContext_KytheInlineMetadata,
    pub __begin_: *mut GlobalContext_KytheInlineMetadata,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_e357 {
    pub __front_cap_: *mut *mut Identifier,
    pub __begin_: *mut *mut Identifier,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5ad0 {
    pub __front_cap_: *mut Instruction,
    pub __begin_: *mut Instruction,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_76cd {
    pub __front_cap_: *mut Item,
    pub __begin_: *mut Item,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7aaa {
    pub __front_cap_: *mut LabelAndTypes,
    pub __begin_: *mut LabelAndTypes,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_2ffe {
    pub __front_cap_: *mut LabelDeclaration,
    pub __begin_: *mut LabelDeclaration,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_39a3 {
    pub __front_cap_: *mut *mut Macro,
    pub __begin_: *mut *mut Macro,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_794c {
    pub __front_cap_: *mut MatchedInput,
    pub __begin_: *mut MatchedInput,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_c292 {
    pub __front_cap_: *mut *mut Method,
    pub __begin_: *mut *mut Method,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_776f {
    pub __front_cap_: *mut NameAndExpression,
    pub __begin_: *mut NameAndExpression,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5e94 {
    pub __front_cap_: *mut NameAndTypeExpression,
    pub __begin_: *mut NameAndTypeExpression,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_8e14 {
    pub __front_cap_: *mut *mut Namespace,
    pub __begin_: *mut *mut Namespace,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_e353 {
    pub __front_cap_: *mut ObjectSlotKind,
    pub __begin_: *mut ObjectSlotKind,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7fc1 {
    pub __front_cap_: *mut ParseResult,
    pub __begin_: *mut ParseResult,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_f30a {
    pub __front_cap_: *mut *mut RuntimeFunction,
    pub __begin_: *mut *mut RuntimeFunction,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_5f2e {
    pub __front_cap_: *mut Signature,
    pub __begin_: *mut Signature,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_b18e {
    pub __front_cap_: *mut SourceId,
    pub __begin_: *mut SourceId,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7ae8 {
    pub __front_cap_: *mut SourcePosition,
    pub __begin_: *mut SourcePosition,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_6971 {
    pub __front_cap_: *mut *mut Statement,
    pub __begin_: *mut *mut Statement,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ec21 {
    pub __front_cap_: *mut StructFieldExpression,
    pub __begin_: *mut StructFieldExpression,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_b8d1 {
    pub __front_cap_: *mut *mut Symbol,
    pub __begin_: *mut *mut Symbol,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_b980 {
    pub __front_cap_: *mut TorqueMessage,
    pub __begin_: *mut TorqueMessage,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_7b2c {
    pub __front_cap_: *mut *mut TryHandler,
    pub __begin_: *mut *mut TryHandler,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_9b46 {
    pub __front_cap_: *mut *mut TypeAlias,
    pub __begin_: *mut *mut TypeAlias,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_6238 {
    pub __front_cap_: *mut TypeChecker,
    pub __begin_: *mut TypeChecker,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_9fdb {
    pub __front_cap_: *mut TypeConstraint,
    pub __begin_: *mut TypeConstraint,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_839c {
    pub __front_cap_: *mut *mut TypeExpression,
    pub __begin_: *mut *mut TypeExpression,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_3087 {
    pub __front_cap_: *mut TypeswitchCase,
    pub __begin_: *mut TypeswitchCase,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_c901 {
    pub __front_cap_: *mut *mut Value,
    pub __begin_: *mut *mut Value,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_a00d {
    pub __front_cap_: *mut VisitResult,
    pub __begin_: *mut VisitResult,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_ce14 {
    pub __front_cap_: *mut Function_Parameter,
    pub __begin_: *mut Function_Parameter,
    pub __size_: usize,
    pub __cap_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_size_layout_f3d5 {
    pub __front_cap_: *mut JsonValue,
    pub __begin_: *mut JsonValue,
    pub __size_: usize,
    pub __cap_: usize,
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_JsonObject_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const JsonObject>(),
            __begin_: std::ptr::null_mut::<*const JsonObject>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_AggregateType_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const AggregateType>(),
            __begin_: std::ptr::null_mut::<*const AggregateType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_BuiltinPointerType_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const BuiltinPointerType>(),
            __begin_: std::ptr::null_mut::<*const BuiltinPointerType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_ClassType_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const ClassType>(),
            __begin_: std::ptr::null_mut::<*const ClassType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_ExternMacro_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const ExternMacro>(),
            __begin_: std::ptr::null_mut::<*const ExternMacro>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_Item_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const Item>(),
            __begin_: std::ptr::null_mut::<*const Item>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn new(__alloc: allocator_const_Type_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*const Type>(),
            __begin_: std::ptr::null_mut::<*const Type>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_optional_const_Type_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<optional_const_Type_ptr>(),
            __begin_: std::ptr::null_mut::<optional_const_Type_ptr>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr_new_allocator_pair_string_string_ref_85ae6(__alloc: allocator_pair_string_string) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_string_string>(),
            __begin_: std::ptr::null_mut::<pair_string_string>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_string_JsonValue) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_string_JsonValue>(),
            __begin_: std::ptr::null_mut::<pair_string_JsonValue>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_GenericCallable_ptr_string) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_GenericCallable_ptr_string>(),
            __begin_: std::ptr::null_mut::<pair_GenericCallable_ptr_string>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn new(__alloc: allocator_6962) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_SourcePosition_SourcePosition>(),
            __begin_: std::ptr::null_mut::<pair_SourcePosition_SourcePosition>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_pair_TorqueMacro_ptr_SourceId) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<pair_TorqueMacro_ptr_SourceId>(),
            __begin_: std::ptr::null_mut::<pair_TorqueMacro_ptr_SourceId>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_string_ref_f9055(__alloc: allocator_string) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<string>(),
            __begin_: std::ptr::null_mut::<string>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_InstanceTypeTree) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_InstanceTypeTree>(),
            __begin_: std::ptr::null_mut::<unique_ptr_InstanceTypeTree>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_AggregateType) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_AggregateType>(),
            __begin_: std::ptr::null_mut::<unique_ptr_AggregateType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_AstNode) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_AstNode>(),
            __begin_: std::ptr::null_mut::<unique_ptr_AstNode>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Binding_LocalLabel) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Binding_LocalLabel>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Binding_LocalLabel>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Binding_LocalValue) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Binding_LocalValue>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Binding_LocalValue>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_BitFieldStructType) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_BitFieldStructType>(),
            __begin_: std::ptr::null_mut::<unique_ptr_BitFieldStructType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Declarable) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Declarable>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Declarable>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Namespace) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Namespace>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Namespace>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Rule) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Rule>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Rule>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Symbol) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Symbol>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Symbol>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn new(__alloc: allocator_unique_ptr_Type) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<unique_ptr_Type>(),
            __begin_: std::ptr::null_mut::<unique_ptr_Type>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_vector_string) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<vector_string>(),
            __begin_: std::ptr::null_mut::<vector_string>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_vector_Declaration_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<vector_Declaration_ptr>(),
            __begin_: std::ptr::null_mut::<vector_Declaration_ptr>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr_new_allocator_usize_ref_47201(__alloc: allocator_usize) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<usize>(),
            __begin_: std::ptr::null_mut::<usize>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Annotation) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Annotation>(),
            __begin_: std::ptr::null_mut::<Annotation>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Binding_LocalLabel_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Binding_LocalLabel>(),
            __begin_: std::ptr::null_mut::<*mut Binding_LocalLabel>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_BitField) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BitField>(),
            __begin_: std::ptr::null_mut::<BitField>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_BitFieldDeclaration) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<BitFieldDeclaration>(),
            __begin_: std::ptr::null_mut::<BitFieldDeclaration>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Block_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Block>(),
            __begin_: std::ptr::null_mut::<*mut Block>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Builtin_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Builtin>(),
            __begin_: std::ptr::null_mut::<*mut Builtin>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ClassFieldExpression) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ClassFieldExpression>(),
            __begin_: std::ptr::null_mut::<ClassFieldExpression>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ConditionalAnnotation) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ConditionalAnnotation>(),
            __begin_: std::ptr::null_mut::<ConditionalAnnotation>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Declarable_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Declarable>(),
            __begin_: std::ptr::null_mut::<*mut Declarable>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Declaration_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Declaration>(),
            __begin_: std::ptr::null_mut::<*mut Declaration>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_DefinitionLocation) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<DefinitionLocation>(),
            __begin_: std::ptr::null_mut::<DefinitionLocation>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_EnumDescription) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<EnumDescription>(),
            __begin_: std::ptr::null_mut::<EnumDescription>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Entry) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<EnumDescription_Entry>(),
            __begin_: std::ptr::null_mut::<EnumDescription_Entry>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn new(__alloc: allocator_EnumEntry) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<EnumEntry>(),
            __begin_: std::ptr::null_mut::<EnumEntry>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Expression_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Expression>(),
            __begin_: std::ptr::null_mut::<*mut Expression>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Field) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Field>(),
            __begin_: std::ptr::null_mut::<Field>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_GenericCallable_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut GenericCallable>(),
            __begin_: std::ptr::null_mut::<*mut GenericCallable>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_GenericParameter) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<GenericParameter>(),
            __begin_: std::ptr::null_mut::<GenericParameter>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn new(__alloc: allocator_GenericType_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut GenericType>(),
            __begin_: std::ptr::null_mut::<*mut GenericType>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_KytheInlineMetadata) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<GlobalContext_KytheInlineMetadata>(),
            __begin_: std::ptr::null_mut::<GlobalContext_KytheInlineMetadata>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Identifier_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Identifier>(),
            __begin_: std::ptr::null_mut::<*mut Identifier>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Instruction) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Instruction>(),
            __begin_: std::ptr::null_mut::<Instruction>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Item) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Item>(),
            __begin_: std::ptr::null_mut::<Item>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn new(__alloc: allocator_LabelAndTypes) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<LabelAndTypes>(),
            __begin_: std::ptr::null_mut::<LabelAndTypes>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn new(__alloc: allocator_LabelDeclaration) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<LabelDeclaration>(),
            __begin_: std::ptr::null_mut::<LabelDeclaration>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Macro_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Macro>(),
            __begin_: std::ptr::null_mut::<*mut Macro>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn new(__alloc: allocator_MatchedInput) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<MatchedInput>(),
            __begin_: std::ptr::null_mut::<MatchedInput>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Method_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Method>(),
            __begin_: std::ptr::null_mut::<*mut Method>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn new(__alloc: allocator_NameAndExpression) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<NameAndExpression>(),
            __begin_: std::ptr::null_mut::<NameAndExpression>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_NameAndTypeExpression) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<NameAndTypeExpression>(),
            __begin_: std::ptr::null_mut::<NameAndTypeExpression>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Namespace_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Namespace>(),
            __begin_: std::ptr::null_mut::<*mut Namespace>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ObjectSlotKind) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ObjectSlotKind>(),
            __begin_: std::ptr::null_mut::<ObjectSlotKind>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_ParseResult) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<ParseResult>(),
            __begin_: std::ptr::null_mut::<ParseResult>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn new(__alloc: allocator_RuntimeFunction_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut RuntimeFunction>(),
            __begin_: std::ptr::null_mut::<*mut RuntimeFunction>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Signature) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Signature>(),
            __begin_: std::ptr::null_mut::<Signature>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn new(__alloc: allocator_SourceId) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<SourceId>(),
            __begin_: std::ptr::null_mut::<SourceId>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_SourcePosition) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<SourcePosition>(),
            __begin_: std::ptr::null_mut::<SourcePosition>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Statement_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Statement>(),
            __begin_: std::ptr::null_mut::<*mut Statement>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_StructFieldExpression) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<StructFieldExpression>(),
            __begin_: std::ptr::null_mut::<StructFieldExpression>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Symbol_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Symbol>(),
            __begin_: std::ptr::null_mut::<*mut Symbol>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TorqueMessage) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TorqueMessage>(),
            __begin_: std::ptr::null_mut::<TorqueMessage>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TryHandler_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut TryHandler>(),
            __begin_: std::ptr::null_mut::<*mut TryHandler>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TypeAlias_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut TypeAlias>(),
            __begin_: std::ptr::null_mut::<*mut TypeAlias>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TypeChecker) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TypeChecker>(),
            __begin_: std::ptr::null_mut::<TypeChecker>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TypeConstraint) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TypeConstraint>(),
            __begin_: std::ptr::null_mut::<TypeConstraint>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TypeExpression_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut TypeExpression>(),
            __begin_: std::ptr::null_mut::<*mut TypeExpression>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_TypeswitchCase) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<TypeswitchCase>(),
            __begin_: std::ptr::null_mut::<TypeswitchCase>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Value_ptr) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<*mut Value>(),
            __begin_: std::ptr::null_mut::<*mut Value>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn new(__alloc: allocator_VisitResult) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<VisitResult>(),
            __begin_: std::ptr::null_mut::<VisitResult>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_Parameter) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<Function_Parameter>(),
            __begin_: std::ptr::null_mut::<Function_Parameter>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn new(__alloc: allocator_JsonValue) -> Self {
        Self {
            __front_cap_: std::ptr::null_mut::<JsonValue>(),
            __begin_: std::ptr::null_mut::<JsonValue>(),
            __size_: 0,
            __cap_: 0,
        }
    }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const JsonObject { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const AggregateType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const BuiltinPointerType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const ClassType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const ExternMacro { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const Item { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *const Type { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut optional_const_Type_ptr { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_GenericCallable_ptr_string { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_SourcePosition_SourcePosition { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut pair_TorqueMacro_ptr_SourceId { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_InstanceTypeTree { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_AggregateType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_AstNode { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Binding_LocalLabel { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Binding_LocalValue { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_BitFieldStructType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Declarable { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Namespace { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Rule { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Symbol { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut unique_ptr_Type { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut vector_string { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut vector_Declaration_ptr { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Annotation { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Binding_LocalLabel { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BitField { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut BitFieldDeclaration { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Block { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Builtin { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ClassFieldExpression { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ConditionalAnnotation { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Declarable { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Declaration { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut DefinitionLocation { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut EnumDescription { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut EnumDescription_Entry { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut EnumEntry { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Expression { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Field { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut GenericCallable { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut GenericParameter { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut GenericType { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut GlobalContext_KytheInlineMetadata { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Identifier { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Instruction { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Item { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut LabelAndTypes { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut LabelDeclaration { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Macro { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut MatchedInput { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Method { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut NameAndExpression { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut NameAndTypeExpression { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Namespace { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ObjectSlotKind { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut ParseResult { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut RuntimeFunction { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Signature { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut SourceId { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut SourcePosition { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Statement { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut StructFieldExpression { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Symbol { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TorqueMessage { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut TryHandler { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut TypeAlias { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TypeChecker { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TypeConstraint { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut TypeExpression { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut TypeswitchCase { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut *mut Value { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut VisitResult { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut Function_Parameter { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __front_cap(this: *mut Self) -> *mut JsonValue { (*this).__front_cap_ }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const JsonObject { (*this).__begin_ }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const AggregateType { (*this).__begin_ }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const BuiltinPointerType { (*this).__begin_ }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const ClassType { (*this).__begin_ }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const ExternMacro { (*this).__begin_ }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const Item { (*this).__begin_ }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *const Type { (*this).__begin_ }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut optional_const_Type_ptr { (*this).__begin_ }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__begin_ }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_GenericCallable_ptr_string { (*this).__begin_ }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_SourcePosition_SourcePosition { (*this).__begin_ }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut pair_TorqueMacro_ptr_SourceId { (*this).__begin_ }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_InstanceTypeTree { (*this).__begin_ }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_AggregateType { (*this).__begin_ }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_AstNode { (*this).__begin_ }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Binding_LocalLabel { (*this).__begin_ }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Binding_LocalValue { (*this).__begin_ }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_BitFieldStructType { (*this).__begin_ }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Declarable { (*this).__begin_ }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Namespace { (*this).__begin_ }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Rule { (*this).__begin_ }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Symbol { (*this).__begin_ }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut unique_ptr_Type { (*this).__begin_ }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut vector_string { (*this).__begin_ }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut vector_Declaration_ptr { (*this).__begin_ }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Annotation { (*this).__begin_ }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Binding_LocalLabel { (*this).__begin_ }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BitField { (*this).__begin_ }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut BitFieldDeclaration { (*this).__begin_ }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Block { (*this).__begin_ }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Builtin { (*this).__begin_ }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ClassFieldExpression { (*this).__begin_ }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ConditionalAnnotation { (*this).__begin_ }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Declarable { (*this).__begin_ }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Declaration { (*this).__begin_ }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut DefinitionLocation { (*this).__begin_ }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut EnumDescription { (*this).__begin_ }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut EnumDescription_Entry { (*this).__begin_ }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut EnumEntry { (*this).__begin_ }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Expression { (*this).__begin_ }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Field { (*this).__begin_ }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut GenericCallable { (*this).__begin_ }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut GenericParameter { (*this).__begin_ }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut GenericType { (*this).__begin_ }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut GlobalContext_KytheInlineMetadata { (*this).__begin_ }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Identifier { (*this).__begin_ }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Instruction { (*this).__begin_ }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Item { (*this).__begin_ }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut LabelAndTypes { (*this).__begin_ }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut LabelDeclaration { (*this).__begin_ }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Macro { (*this).__begin_ }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut MatchedInput { (*this).__begin_ }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Method { (*this).__begin_ }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut NameAndExpression { (*this).__begin_ }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut NameAndTypeExpression { (*this).__begin_ }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Namespace { (*this).__begin_ }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ObjectSlotKind { (*this).__begin_ }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut ParseResult { (*this).__begin_ }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut RuntimeFunction { (*this).__begin_ }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Signature { (*this).__begin_ }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut SourceId { (*this).__begin_ }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut SourcePosition { (*this).__begin_ }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Statement { (*this).__begin_ }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut StructFieldExpression { (*this).__begin_ }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Symbol { (*this).__begin_ }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TorqueMessage { (*this).__begin_ }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut TryHandler { (*this).__begin_ }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut TypeAlias { (*this).__begin_ }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TypeChecker { (*this).__begin_ }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TypeConstraint { (*this).__begin_ }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut TypeExpression { (*this).__begin_ }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut TypeswitchCase { (*this).__begin_ }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut *mut Value { (*this).__begin_ }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut VisitResult { (*this).__begin_ }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut Function_Parameter { (*this).__begin_ }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> *mut JsonValue { (*this).__begin_ }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const JsonObject { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const AggregateType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const BuiltinPointerType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const ClassType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const ExternMacro { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const Item { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *const Type { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut optional_const_Type_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_string_JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_GenericCallable_ptr_string { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_SourcePosition_SourcePosition {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut pair_TorqueMacro_ptr_SourceId { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_InstanceTypeTree { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_AggregateType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_AstNode { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Binding_LocalLabel { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Binding_LocalValue { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_BitFieldStructType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Declarable { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Namespace { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Rule { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Symbol { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut unique_ptr_Type { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut vector_string { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut vector_Declaration_ptr { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Annotation { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Binding_LocalLabel { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BitField { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut BitFieldDeclaration { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Block { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Builtin { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ClassFieldExpression { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ConditionalAnnotation { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Declarable { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Declaration { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut DefinitionLocation { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut EnumDescription { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut EnumDescription_Entry { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut EnumEntry { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Expression { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Field { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut GenericCallable { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut GenericParameter { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut GenericType { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut GlobalContext_KytheInlineMetadata {
        (*this).__begin_.add((*this).__size_)
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Identifier { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Instruction { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Item { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut LabelAndTypes { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut LabelDeclaration { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Macro { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut MatchedInput { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Method { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut NameAndExpression { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut NameAndTypeExpression { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Namespace { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ObjectSlotKind { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut ParseResult { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut RuntimeFunction { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Signature { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut SourceId { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut SourcePosition { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Statement { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut StructFieldExpression { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Symbol { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TorqueMessage { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut TryHandler { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut TypeAlias { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TypeChecker { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TypeConstraint { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut TypeExpression { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut TypeswitchCase { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut *mut Value { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut VisitResult { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut Function_Parameter { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> *mut JsonValue { (*this).__begin_.add((*this).__size_) }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize { (*this).__cap_ }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_JsonObject_ptr {
        this as *mut allocator_const_JsonObject_ptr
    }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_AggregateType_ptr {
        this as *mut allocator_const_AggregateType_ptr
    }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_BuiltinPointerType_ptr {
        this as *mut allocator_const_BuiltinPointerType_ptr
    }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_ClassType_ptr {
        this as *mut allocator_const_ClassType_ptr
    }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_ExternMacro_ptr {
        this as *mut allocator_const_ExternMacro_ptr
    }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_Item_ptr {
        this as *mut allocator_const_Item_ptr
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_const_Type_ptr {
        this as *mut allocator_const_Type_ptr
    }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_optional_const_Type_ptr {
        this as *mut allocator_optional_const_Type_ptr
    }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_string_JsonValue {
        this as *mut allocator_pair_string_JsonValue
    }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_GenericCallable_ptr_string {
        this as *mut allocator_pair_GenericCallable_ptr_string
    }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_6962 { this as *mut allocator_6962 }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_pair_TorqueMacro_ptr_SourceId {
        this as *mut allocator_pair_TorqueMacro_ptr_SourceId
    }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_InstanceTypeTree {
        this as *mut allocator_unique_ptr_InstanceTypeTree
    }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_AggregateType {
        this as *mut allocator_unique_ptr_AggregateType
    }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_AstNode {
        this as *mut allocator_unique_ptr_AstNode
    }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Binding_LocalLabel {
        this as *mut allocator_unique_ptr_Binding_LocalLabel
    }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Binding_LocalValue {
        this as *mut allocator_unique_ptr_Binding_LocalValue
    }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_BitFieldStructType {
        this as *mut allocator_unique_ptr_BitFieldStructType
    }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Declarable {
        this as *mut allocator_unique_ptr_Declarable
    }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Namespace {
        this as *mut allocator_unique_ptr_Namespace
    }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Rule {
        this as *mut allocator_unique_ptr_Rule
    }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Symbol {
        this as *mut allocator_unique_ptr_Symbol
    }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_unique_ptr_Type {
        this as *mut allocator_unique_ptr_Type
    }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_string {
        this as *mut allocator_vector_string
    }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_vector_Declaration_ptr {
        this as *mut allocator_vector_Declaration_ptr
    }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Annotation { this as *mut allocator_Annotation }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Binding_LocalLabel_ptr {
        this as *mut allocator_Binding_LocalLabel_ptr
    }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_BitField { this as *mut allocator_BitField }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_BitFieldDeclaration {
        this as *mut allocator_BitFieldDeclaration
    }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Block_ptr { this as *mut allocator_Block_ptr }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Builtin_ptr { this as *mut allocator_Builtin_ptr }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ClassFieldExpression {
        this as *mut allocator_ClassFieldExpression
    }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ConditionalAnnotation {
        this as *mut allocator_ConditionalAnnotation
    }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Declarable_ptr {
        this as *mut allocator_Declarable_ptr
    }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Declaration_ptr {
        this as *mut allocator_Declaration_ptr
    }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_DefinitionLocation {
        this as *mut allocator_DefinitionLocation
    }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_EnumDescription {
        this as *mut allocator_EnumDescription
    }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Entry { this as *mut allocator_Entry }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_EnumEntry { this as *mut allocator_EnumEntry }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Expression_ptr {
        this as *mut allocator_Expression_ptr
    }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Field { this as *mut allocator_Field }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_GenericCallable_ptr {
        this as *mut allocator_GenericCallable_ptr
    }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_GenericParameter {
        this as *mut allocator_GenericParameter
    }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_GenericType_ptr {
        this as *mut allocator_GenericType_ptr
    }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_KytheInlineMetadata {
        this as *mut allocator_KytheInlineMetadata
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Identifier_ptr {
        this as *mut allocator_Identifier_ptr
    }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Instruction { this as *mut allocator_Instruction }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Item { this as *mut allocator_Item }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_LabelAndTypes {
        this as *mut allocator_LabelAndTypes
    }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_LabelDeclaration {
        this as *mut allocator_LabelDeclaration
    }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Macro_ptr { this as *mut allocator_Macro_ptr }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_MatchedInput {
        this as *mut allocator_MatchedInput
    }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Method_ptr { this as *mut allocator_Method_ptr }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_NameAndExpression {
        this as *mut allocator_NameAndExpression
    }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_NameAndTypeExpression {
        this as *mut allocator_NameAndTypeExpression
    }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Namespace_ptr {
        this as *mut allocator_Namespace_ptr
    }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ObjectSlotKind {
        this as *mut allocator_ObjectSlotKind
    }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_ParseResult { this as *mut allocator_ParseResult }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_RuntimeFunction_ptr {
        this as *mut allocator_RuntimeFunction_ptr
    }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Signature { this as *mut allocator_Signature }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_SourceId { this as *mut allocator_SourceId }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_SourcePosition {
        this as *mut allocator_SourcePosition
    }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Statement_ptr {
        this as *mut allocator_Statement_ptr
    }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_StructFieldExpression {
        this as *mut allocator_StructFieldExpression
    }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Symbol_ptr { this as *mut allocator_Symbol_ptr }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TorqueMessage {
        this as *mut allocator_TorqueMessage
    }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TryHandler_ptr {
        this as *mut allocator_TryHandler_ptr
    }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TypeAlias_ptr {
        this as *mut allocator_TypeAlias_ptr
    }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TypeChecker { this as *mut allocator_TypeChecker }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TypeConstraint {
        this as *mut allocator_TypeConstraint
    }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TypeExpression_ptr {
        this as *mut allocator_TypeExpression_ptr
    }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_TypeswitchCase {
        this as *mut allocator_TypeswitchCase
    }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Value_ptr { this as *mut allocator_Value_ptr }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_VisitResult { this as *mut allocator_VisitResult }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_Parameter { this as *mut allocator_Parameter }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __get_allocator(this: *mut Self) -> *mut allocator_JsonValue { this as *mut allocator_JsonValue }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const JsonObject) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const AggregateType) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const BuiltinPointerType) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const ClassType) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const ExternMacro) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const Item) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *const Type) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut optional_const_Type_ptr) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr___set_data_pair_string_string_ptr_89e5a(this: *mut Self, __new_first: *mut pair_string_string) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_string_JsonValue) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_GenericCallable_ptr_string) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_SourcePosition_SourcePosition) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut pair_TorqueMacro_ptr_SourceId) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___set_data_string_ptr_2dc96(this: *mut Self, __new_first: *mut string) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_InstanceTypeTree) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_AggregateType) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_AstNode) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Binding_LocalLabel) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Binding_LocalValue) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_BitFieldStructType) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Declarable) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Namespace) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Rule) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Symbol) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut unique_ptr_Type) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut vector_string) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut vector_Declaration_ptr) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___set_data_usize_ptr_3671d(this: *mut Self, __new_first: *mut usize) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Annotation) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Binding_LocalLabel) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BitField) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut BitFieldDeclaration) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Block) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Builtin) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ClassFieldExpression) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ConditionalAnnotation) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Declarable) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Declaration) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut DefinitionLocation) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut EnumDescription) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut EnumDescription_Entry) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut EnumEntry) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Expression) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Field) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut GenericCallable) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut GenericParameter) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut GenericType) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut GlobalContext_KytheInlineMetadata) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Identifier) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Instruction) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Item) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut LabelAndTypes) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut LabelDeclaration) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Macro) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut MatchedInput) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Method) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut NameAndExpression) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut NameAndTypeExpression) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Namespace) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ObjectSlotKind) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut ParseResult) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut RuntimeFunction) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Signature) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut SourceId) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut SourcePosition) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Statement) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut StructFieldExpression) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Symbol) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TorqueMessage) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut TryHandler) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut TypeAlias) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TypeChecker) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TypeConstraint) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut TypeExpression) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut TypeswitchCase) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut *mut Value) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut VisitResult) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut Function_Parameter) {
        (*this).__front_cap_ = __new_first;
    }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __set_data(this: *mut Self, __new_first: *mut JsonValue) { (*this).__front_cap_ = __new_first; }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const JsonObject,
        __new_end: *mut *const JsonObject,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const AggregateType,
        __new_end: *mut *const AggregateType,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const BuiltinPointerType,
        __new_end: *mut *const BuiltinPointerType,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const ClassType,
        __new_end: *mut *const ClassType,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *const ExternMacro,
        __new_end: *mut *const ExternMacro,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *const Item, __new_end: *mut *const Item) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *const Type, __new_end: *mut *const Type) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut optional_const_Type_ptr,
        __new_end: *mut optional_const_Type_ptr,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr___set_valid_range_pair_string_string_ptr_pair_string_string_ptr_52437(
        this: *mut Self,
        __new_begin: *mut pair_string_string,
        __new_end: *mut pair_string_string,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__Cr___set_sentinel_pair_string_string_ptr_661e8(this, __new_end);
    }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_string_JsonValue,
        __new_end: *mut pair_string_JsonValue,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_GenericCallable_ptr_string,
        __new_end: *mut pair_GenericCallable_ptr_string,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_SourcePosition_SourcePosition,
        __new_end: *mut pair_SourcePosition_SourcePosition,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut pair_TorqueMacro_ptr_SourceId,
        __new_end: *mut pair_TorqueMacro_ptr_SourceId,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___set_valid_range_string_ptr_string_ptr_8c5b7(
        this: *mut Self,
        __new_begin: *mut string,
        __new_end: *mut string,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__Cr___set_sentinel_string_ptr_773ac(this, __new_end);
    }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_InstanceTypeTree,
        __new_end: *mut unique_ptr_InstanceTypeTree,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_AggregateType,
        __new_end: *mut unique_ptr_AggregateType,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_AstNode,
        __new_end: *mut unique_ptr_AstNode,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Binding_LocalLabel,
        __new_end: *mut unique_ptr_Binding_LocalLabel,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Binding_LocalValue,
        __new_end: *mut unique_ptr_Binding_LocalValue,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_BitFieldStructType,
        __new_end: *mut unique_ptr_BitFieldStructType,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Declarable,
        __new_end: *mut unique_ptr_Declarable,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Namespace,
        __new_end: *mut unique_ptr_Namespace,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Rule,
        __new_end: *mut unique_ptr_Rule,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Symbol,
        __new_end: *mut unique_ptr_Symbol,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut unique_ptr_Type,
        __new_end: *mut unique_ptr_Type,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut vector_string, __new_end: *mut vector_string) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut vector_Declaration_ptr,
        __new_end: *mut vector_Declaration_ptr,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___set_valid_range_usize_ptr_usize_ptr_2f1db(
        this: *mut Self,
        __new_begin: *mut usize,
        __new_end: *mut usize,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__Cr___set_sentinel_usize_ptr_6479e(this, __new_end);
    }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Annotation, __new_end: *mut Annotation) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut Binding_LocalLabel,
        __new_end: *mut *mut Binding_LocalLabel,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut BitField, __new_end: *mut BitField) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut BitFieldDeclaration,
        __new_end: *mut BitFieldDeclaration,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Block, __new_end: *mut *mut Block) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Builtin, __new_end: *mut *mut Builtin) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut ClassFieldExpression,
        __new_end: *mut ClassFieldExpression,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut ConditionalAnnotation,
        __new_end: *mut ConditionalAnnotation,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut Declarable,
        __new_end: *mut *mut Declarable,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut Declaration,
        __new_end: *mut *mut Declaration,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut DefinitionLocation,
        __new_end: *mut DefinitionLocation,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut EnumDescription,
        __new_end: *mut EnumDescription,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut EnumDescription_Entry,
        __new_end: *mut EnumDescription_Entry,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut EnumEntry, __new_end: *mut EnumEntry) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut Expression,
        __new_end: *mut *mut Expression,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Field, __new_end: *mut Field) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut GenericCallable,
        __new_end: *mut *mut GenericCallable,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut GenericParameter,
        __new_end: *mut GenericParameter,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut GenericType,
        __new_end: *mut *mut GenericType,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut GlobalContext_KytheInlineMetadata,
        __new_end: *mut GlobalContext_KytheInlineMetadata,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut Identifier,
        __new_end: *mut *mut Identifier,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Instruction, __new_end: *mut Instruction) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Item, __new_end: *mut Item) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut LabelAndTypes, __new_end: *mut LabelAndTypes) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut LabelDeclaration,
        __new_end: *mut LabelDeclaration,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Macro, __new_end: *mut *mut Macro) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut MatchedInput, __new_end: *mut MatchedInput) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Method, __new_end: *mut *mut Method) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut NameAndExpression,
        __new_end: *mut NameAndExpression,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut NameAndTypeExpression,
        __new_end: *mut NameAndTypeExpression,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Namespace, __new_end: *mut *mut Namespace) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut ObjectSlotKind, __new_end: *mut ObjectSlotKind) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut ParseResult, __new_end: *mut ParseResult) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut RuntimeFunction,
        __new_end: *mut *mut RuntimeFunction,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut Signature, __new_end: *mut Signature) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut SourceId, __new_end: *mut SourceId) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut SourcePosition, __new_end: *mut SourcePosition) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Statement, __new_end: *mut *mut Statement) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut StructFieldExpression,
        __new_end: *mut StructFieldExpression,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Symbol, __new_end: *mut *mut Symbol) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut TorqueMessage, __new_end: *mut TorqueMessage) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut TryHandler,
        __new_end: *mut *mut TryHandler,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut TypeAlias, __new_end: *mut *mut TypeAlias) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut TypeChecker, __new_end: *mut TypeChecker) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut TypeConstraint, __new_end: *mut TypeConstraint) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut *mut TypeExpression,
        __new_end: *mut *mut TypeExpression,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut TypeswitchCase, __new_end: *mut TypeswitchCase) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut *mut Value, __new_end: *mut *mut Value) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut VisitResult, __new_end: *mut VisitResult) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __set_valid_range(
        this: *mut Self,
        __new_begin: *mut Function_Parameter,
        __new_end: *mut Function_Parameter,
    ) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __set_valid_range(this: *mut Self, __new_begin: *mut JsonValue, __new_end: *mut JsonValue) {
        (*this).__begin_ = __new_begin;
        Self::__set_sentinel(this, __new_end);
    }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const JsonObject) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const AggregateType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const BuiltinPointerType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const ClassType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const ExternMacro) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const Item) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *const Type) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut optional_const_Type_ptr) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_string_JsonValue) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_GenericCallable_ptr_string) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_SourcePosition_SourcePosition) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut pair_TorqueMacro_ptr_SourceId) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_InstanceTypeTree) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_AggregateType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_AstNode) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Binding_LocalLabel) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Binding_LocalValue) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_BitFieldStructType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Declarable) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Namespace) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Rule) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Symbol) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut unique_ptr_Type) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut vector_string) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut vector_Declaration_ptr) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Annotation) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Binding_LocalLabel) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BitField) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut BitFieldDeclaration) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Block) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Builtin) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ClassFieldExpression) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ConditionalAnnotation) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Declarable) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Declaration) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut DefinitionLocation) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut EnumDescription) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut EnumDescription_Entry) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut EnumEntry) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Expression) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Field) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut GenericCallable) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut GenericParameter) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut GenericType) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut GlobalContext_KytheInlineMetadata) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Identifier) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Instruction) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Item) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut LabelAndTypes) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut LabelDeclaration) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Macro) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut MatchedInput) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Method) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut NameAndExpression) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut NameAndTypeExpression) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Namespace) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ObjectSlotKind) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut ParseResult) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut RuntimeFunction) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Signature) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut SourceId) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut SourcePosition) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Statement) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut StructFieldExpression) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Symbol) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TorqueMessage) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut TryHandler) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut TypeAlias) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TypeChecker) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TypeConstraint) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut TypeExpression) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut TypeswitchCase) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut *mut Value) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut VisitResult) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut Function_Parameter) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __set_sentinel(this: *mut Self, __new_end: *mut JsonValue) {
        (*this).__size_ = rt::ptr_diff(__new_end, (*this).__begin_) as usize;
    }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr___set_capacity_usize_1bf33(this: *mut Self, __new_capacity: usize) {
        (*this).__cap_ = __new_capacity;
    }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___set_capacity_usize_becba(this: *mut Self, __new_capacity: usize) {
        (*this).__cap_ = __new_capacity;
    }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___set_capacity_usize_8aa57(this: *mut Self, __new_capacity: usize) {
        (*this).__cap_ = __new_capacity;
    }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __set_capacity(this: *mut Self, __new_capacity: usize) { (*this).__cap_ = __new_capacity; }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___front_spare_const_8471a(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __front_spare(this: *const Self) -> usize {
        rt::ptr_diff((*this).__begin_, (*this).__front_cap_) as usize
    }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___back_spare_const_241ec(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__Cr___front_spare_const_8471a(this))
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __back_spare(this: *const Self) -> usize {
        // `__cap_ - __end_` tells us the total number of spares when in size-mode. We need to remove
        // the __front_spare from the count.
        (*this).__cap_.wrapping_sub((*this).__size_).wrapping_sub(Self::__front_spare(this))
    }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_JsonObject_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_JsonObject_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Type_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Type_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___swap_without_allocator___split_buffer_size_layout_fe78_ref_4033f(
        this: *mut Self,
        __other: *mut Self,
    ) {
        swap_string_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_string_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        swap_Identifier_ptr_ptr(&raw mut (*this).__front_cap_, &raw mut (*__other).__front_cap_);
        swap_Identifier_ptr_ptr(&raw mut (*this).__begin_, &raw mut (*__other).__begin_);
        swap_usize(&raw mut (*this).__cap_, &raw mut (*__other).__cap_);
        swap_usize(&raw mut (*this).__size_, &raw mut (*__other).__size_);
    }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const JsonObject,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_JsonObject_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const AggregateType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_AggregateType_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const BuiltinPointerType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BuiltinPointerType_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const ClassType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ClassType_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const ExternMacro,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ExternMacro_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const Item,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Item_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *const Type,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Type_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut optional_const_Type_ptr,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_optional_const_Type_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr___swap_layouts_pair_string_string_ptr_ref_usize_ref_usize_ref_aef7c(
        this: *mut Self,
        __begin: *mut *mut pair_string_string,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_pair_string_string_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_string_JsonValue,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_pair_string_JsonValue_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_GenericCallable_ptr_string,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_efad(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_SourcePosition_SourcePosition,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ad13(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut pair_TorqueMacro_ptr_SourceId,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_a635(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___swap_layouts_string_ptr_ref_usize_ref_usize_ref_dec5a(
        this: *mut Self,
        __begin: *mut *mut string,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_string_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_InstanceTypeTree,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_InstanceTypeTree_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_AggregateType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_AggregateType_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_AstNode,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_AstNode_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Binding_LocalLabel,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_0362(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Binding_LocalValue,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_4d05(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_BitFieldStructType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_fd57(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Declarable,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Declarable_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Namespace,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Namespace_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Rule,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Rule_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Symbol,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Symbol_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut unique_ptr_Type,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_unique_ptr_Type_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut vector_string,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_vector_string_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut vector_Declaration_ptr,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_vector_Declaration_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___swap_layouts_usize_ptr_ref_usize_ref_usize_ref_1aa26(
        this: *mut Self,
        __begin: *mut *mut usize,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_usize_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Annotation,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Annotation_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Binding_LocalLabel,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Binding_LocalLabel_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BitField,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BitField_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut BitFieldDeclaration,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_BitFieldDeclaration_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Block,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Block_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Builtin,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Builtin_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ClassFieldExpression,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ClassFieldExpression_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ConditionalAnnotation,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ConditionalAnnotation_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Declarable,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Declarable_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Declaration,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Declaration_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut DefinitionLocation,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_DefinitionLocation_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut EnumDescription,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_EnumDescription_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut EnumDescription_Entry,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Entry_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut EnumEntry,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_EnumEntry_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Expression,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Expression_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Field,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Field_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut GenericCallable,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_GenericCallable_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut GenericParameter,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_GenericParameter_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut GenericType,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_GenericType_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut GlobalContext_KytheInlineMetadata,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_KytheInlineMetadata_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Identifier,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Identifier_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Instruction,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Instruction_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn __swap_layouts(this: *mut Self, __begin: *mut *mut Item, __size: *mut usize, __capacity: *mut usize) {
        swap_Item_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut LabelAndTypes,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_LabelAndTypes_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut LabelDeclaration,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_LabelDeclaration_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Macro,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Macro_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut MatchedInput,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_MatchedInput_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Method,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Method_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut NameAndExpression,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_NameAndExpression_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut NameAndTypeExpression,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_NameAndTypeExpression_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Namespace,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Namespace_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ObjectSlotKind,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ObjectSlotKind_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut ParseResult,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_ParseResult_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut RuntimeFunction,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_RuntimeFunction_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Signature,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Signature_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut SourceId,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_SourceId_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut SourcePosition,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_SourcePosition_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Statement,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Statement_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut StructFieldExpression,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_StructFieldExpression_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Symbol,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Symbol_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TorqueMessage,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TorqueMessage_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut TryHandler,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TryHandler_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut TypeAlias,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TypeAlias_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TypeChecker,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TypeChecker_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TypeConstraint,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TypeConstraint_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut TypeExpression,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TypeExpression_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut TypeswitchCase,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_TypeswitchCase_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut *mut Value,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Value_ptr_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut VisitResult,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_VisitResult_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut Function_Parameter,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_Parameter_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __swap_layouts(
        this: *mut Self,
        __begin: *mut *mut JsonValue,
        __size: *mut usize,
        __capacity: *mut usize,
    ) {
        swap_JsonValue_ptr(&raw mut (*this).__begin_, __begin);
        swap_usize(&raw mut (*this).__size_, __size);
        swap_usize(&raw mut (*this).__cap_, __capacity);
    }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const JsonObject,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const JsonObject = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const JsonObject = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1458(
            this as *mut allocator_const_JsonObject_ptr,
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(*__first),
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(last),
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3733 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const AggregateType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const AggregateType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const AggregateType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a052(
            this as *mut allocator_const_AggregateType_ptr,
            __to_address_const_AggregateType_ptr(*__first),
            __to_address_const_AggregateType_ptr(last),
            __to_address_const_AggregateType_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_81de {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const BuiltinPointerType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const BuiltinPointerType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const BuiltinPointerType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_96de(
            this as *mut allocator_const_BuiltinPointerType_ptr,
            __to_address_const_BuiltinPointerType_ptr(*__first),
            __to_address_const_BuiltinPointerType_ptr(last),
            __to_address_const_BuiltinPointerType_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_78c4 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const ClassType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const ClassType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const ClassType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_6424(
            this as *mut allocator_const_ClassType_ptr,
            __to_address_const_ClassType_ptr(*__first),
            __to_address_const_ClassType_ptr(last),
            __to_address_const_ClassType_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_269e {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *const ExternMacro,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *const ExternMacro = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const ExternMacro = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c415(
            this as *mut allocator_const_ExternMacro_ptr,
            __to_address_const_ExternMacro_ptr(*__first),
            __to_address_const_ExternMacro_ptr(last),
            __to_address_const_ExternMacro_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_84e5 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *const Item, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *const Item = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const Item = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3f14(
            this as *mut allocator_const_Item_ptr,
            __to_address_const_Item_ptr(*__first),
            __to_address_const_Item_ptr(last),
            __to_address_const_Item_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *const Type, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *const Type = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *const Type = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a5ef(
            this as *mut allocator_const_Type_ptr,
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(*__first),
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(last),
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3066 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut optional_const_Type_ptr,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut optional_const_Type_ptr = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut optional_const_Type_ptr = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ad41(
            this as *mut allocator_optional_const_Type_ptr,
            __to_address_optional_const_Type_ptr(*__first),
            __to_address_optional_const_Type_ptr(last),
            __to_address_optional_const_Type_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a64d {
    #[inline]
    pub unsafe fn __Cr___relocate_pair_string_string_ptr_ref_usize_ref_usize_ref_07927(
        this: *mut Self,
        __first: *mut *mut pair_string_string,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_string_string = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_string_string = (*__first).add(*__n);
        __uninitialized_allocator_relocate_faa3(
            this as *mut allocator_pair_string_string,
            __to_address_pair_string_string(*__first),
            __to_address_pair_string_string(last),
            __to_address_pair_string_string(new_begin),
        );
        Self::__Cr___set_valid_range_pair_string_string_ptr_pair_string_string_ptr_52437(
            this,
            new_begin,
            Self::__Cr_end_17b4a(this),
        );
        *__n = 0;
        Self::__Cr___swap_layouts_pair_string_string_ptr_ref_usize_ref_usize_ref_aef7c(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2232 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_string_JsonValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_string_JsonValue = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_string_JsonValue = (*__first).add(*__n);
        __uninitialized_allocator_relocate_17a3(
            this as *mut allocator_pair_string_JsonValue,
            __to_address_pair_string_JsonValue(*__first),
            __to_address_pair_string_JsonValue(last),
            __to_address_pair_string_JsonValue(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5661 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_GenericCallable_ptr_string,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_GenericCallable_ptr_string = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_GenericCallable_ptr_string = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7db1(
            this as *mut allocator_pair_GenericCallable_ptr_string,
            __to_address_pair_GenericCallable_ptr_string(*__first),
            __to_address_pair_GenericCallable_ptr_string(last),
            __to_address_pair_GenericCallable_ptr_string(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_47fb {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_SourcePosition_SourcePosition,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_SourcePosition_SourcePosition =
            (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_SourcePosition_SourcePosition = (*__first).add(*__n);
        __uninitialized_allocator_relocate_739a(
            this as *mut allocator_6962,
            __to_address_19b4(*__first),
            __to_address_19b4(last),
            __to_address_19b4(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_bb55 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut pair_TorqueMacro_ptr_SourceId,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut pair_TorqueMacro_ptr_SourceId = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut pair_TorqueMacro_ptr_SourceId = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4e54(
            this as *mut allocator_pair_TorqueMacro_ptr_SourceId,
            __to_address_pair_TorqueMacro_ptr_SourceId(*__first),
            __to_address_pair_TorqueMacro_ptr_SourceId(last),
            __to_address_pair_TorqueMacro_ptr_SourceId(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___relocate_string_ptr_ref_usize_ref_usize_ref_e0915(
        this: *mut Self,
        __first: *mut *mut string,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut string = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut string = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_string_string_ptr(
            this as *mut allocator_string,
            __to_address_string(*__first),
            __to_address_string(last),
            __to_address_string(new_begin),
        );
        Self::__Cr___set_valid_range_string_ptr_string_ptr_8c5b7(this, new_begin, Self::__Cr_end_7bf85(this));
        *__n = 0;
        Self::__Cr___swap_layouts_string_ptr_ref_usize_ref_usize_ref_dec5a(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6b53 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_InstanceTypeTree,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_InstanceTypeTree = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_InstanceTypeTree = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5db7(
            this as *mut allocator_unique_ptr_InstanceTypeTree,
            __to_address_unique_ptr_InstanceTypeTree(*__first),
            __to_address_unique_ptr_InstanceTypeTree(last),
            __to_address_unique_ptr_InstanceTypeTree(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_84d2 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_AggregateType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_AggregateType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_AggregateType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_12f7(
            this as *mut allocator_unique_ptr_AggregateType,
            __to_address_unique_ptr_AggregateType(*__first),
            __to_address_unique_ptr_AggregateType(last),
            __to_address_unique_ptr_AggregateType(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d7f5 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_AstNode,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_AstNode = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_AstNode = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9b40(
            this as *mut allocator_unique_ptr_AstNode,
            __to_address_unique_ptr_AstNode(*__first),
            __to_address_unique_ptr_AstNode(last),
            __to_address_unique_ptr_AstNode(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0fa1 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Binding_LocalLabel,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Binding_LocalLabel = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Binding_LocalLabel = (*__first).add(*__n);
        __uninitialized_allocator_relocate_65bd(
            this as *mut allocator_unique_ptr_Binding_LocalLabel,
            __to_address_unique_ptr_Binding_LocalLabel(*__first),
            __to_address_unique_ptr_Binding_LocalLabel(last),
            __to_address_unique_ptr_Binding_LocalLabel(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e019 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Binding_LocalValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Binding_LocalValue = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Binding_LocalValue = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4f7d(
            this as *mut allocator_unique_ptr_Binding_LocalValue,
            __to_address_unique_ptr_Binding_LocalValue(*__first),
            __to_address_unique_ptr_Binding_LocalValue(last),
            __to_address_unique_ptr_Binding_LocalValue(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a633 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_BitFieldStructType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_BitFieldStructType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_BitFieldStructType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a47d(
            this as *mut allocator_unique_ptr_BitFieldStructType,
            __to_address_unique_ptr_BitFieldStructType(*__first),
            __to_address_unique_ptr_BitFieldStructType(last),
            __to_address_unique_ptr_BitFieldStructType(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c04d {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Declarable,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Declarable = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Declarable = (*__first).add(*__n);
        __uninitialized_allocator_relocate_232d(
            this as *mut allocator_unique_ptr_Declarable,
            __to_address_unique_ptr_Declarable(*__first),
            __to_address_unique_ptr_Declarable(last),
            __to_address_unique_ptr_Declarable(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c008 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Namespace,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Namespace = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Namespace = (*__first).add(*__n);
        __uninitialized_allocator_relocate_88a5(
            this as *mut allocator_unique_ptr_Namespace,
            __to_address_unique_ptr_Namespace(*__first),
            __to_address_unique_ptr_Namespace(last),
            __to_address_unique_ptr_Namespace(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ac24 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Rule,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Rule = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Rule = (*__first).add(*__n);
        __uninitialized_allocator_relocate_98d3(
            this as *mut allocator_unique_ptr_Rule,
            __to_address_unique_ptr_Rule(*__first),
            __to_address_unique_ptr_Rule(last),
            __to_address_unique_ptr_Rule(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0e43 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Symbol,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Symbol = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Symbol = (*__first).add(*__n);
        __uninitialized_allocator_relocate_c0ea(
            this as *mut allocator_unique_ptr_Symbol,
            __to_address_unique_ptr_Symbol(*__first),
            __to_address_unique_ptr_Symbol(last),
            __to_address_unique_ptr_Symbol(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_cafb {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut unique_ptr_Type,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut unique_ptr_Type = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut unique_ptr_Type = (*__first).add(*__n);
        __uninitialized_allocator_relocate_fc5c(
            this as *mut allocator_unique_ptr_Type,
            __to_address_unique_ptr_Type(*__first),
            __to_address_unique_ptr_Type(last),
            __to_address_unique_ptr_Type(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b95a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut vector_string,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut vector_string = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut vector_string = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9eab(
            this as *mut allocator_vector_string,
            __to_address_vector_string(*__first),
            __to_address_vector_string(last),
            __to_address_vector_string(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_93f9 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut vector_Declaration_ptr,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut vector_Declaration_ptr = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut vector_Declaration_ptr = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0a2d(
            this as *mut allocator_vector_Declaration_ptr,
            __to_address_vector_Declaration_ptr(*__first),
            __to_address_vector_Declaration_ptr(last),
            __to_address_vector_Declaration_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9e88 {
    #[inline]
    pub unsafe fn __Cr___relocate_usize_ptr_ref_usize_ref_usize_ref_20eec(
        this: *mut Self,
        __first: *mut *mut usize,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut usize = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut usize = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_usize_usize_ptr(
            this as *mut allocator_usize,
            __to_address_usize(*__first),
            __to_address_usize(last),
            __to_address_usize(new_begin),
        );
        Self::__Cr___set_valid_range_usize_ptr_usize_ptr_2f1db(this, new_begin, Self::__Cr_end_cda6b(this));
        *__n = 0;
        Self::__Cr___swap_layouts_usize_ptr_ref_usize_ref_usize_ref_1aa26(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3f83 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Annotation, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Annotation = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Annotation = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ce07(
            this as *mut allocator_Annotation,
            __to_address_Annotation(*__first),
            __to_address_Annotation(last),
            __to_address_Annotation(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_eb8b {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Binding_LocalLabel,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Binding_LocalLabel = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Binding_LocalLabel = (*__first).add(*__n);
        __uninitialized_allocator_relocate_dc0a(
            this as *mut allocator_Binding_LocalLabel_ptr,
            __to_address_Binding_LocalLabel_ptr(*__first),
            __to_address_Binding_LocalLabel_ptr(last),
            __to_address_Binding_LocalLabel_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_97b6 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut BitField, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut BitField = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BitField = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_BitField_BitField_ptr(
            this as *mut allocator_BitField,
            __to_address_BitField(*__first),
            __to_address_BitField(last),
            __to_address_BitField(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_de63 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut BitFieldDeclaration,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut BitFieldDeclaration = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut BitFieldDeclaration = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5c8f(
            this as *mut allocator_BitFieldDeclaration,
            __to_address_BitFieldDeclaration(*__first),
            __to_address_BitFieldDeclaration(last),
            __to_address_BitFieldDeclaration(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6196 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *mut Block, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *mut Block = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Block = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f3fb(
            this as *mut allocator_Block_ptr,
            __to_address_Block_ptr(*__first),
            __to_address_Block_ptr(last),
            __to_address_Block_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3a46 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Builtin,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Builtin = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Builtin = (*__first).add(*__n);
        __uninitialized_allocator_relocate_628a(
            this as *mut allocator_Builtin_ptr,
            __to_address_Builtin_ptr(*__first),
            __to_address_Builtin_ptr(last),
            __to_address_Builtin_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1150 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut ClassFieldExpression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut ClassFieldExpression = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ClassFieldExpression = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5caa(
            this as *mut allocator_ClassFieldExpression,
            __to_address_ClassFieldExpression(*__first),
            __to_address_ClassFieldExpression(last),
            __to_address_ClassFieldExpression(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5929 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut ConditionalAnnotation,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut ConditionalAnnotation = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ConditionalAnnotation = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4571(
            this as *mut allocator_ConditionalAnnotation,
            __to_address_ConditionalAnnotation(*__first),
            __to_address_ConditionalAnnotation(last),
            __to_address_ConditionalAnnotation(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_39ae {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Declarable,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Declarable = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Declarable = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0618(
            this as *mut allocator_Declarable_ptr,
            __to_address_Declarable_ptr(*__first),
            __to_address_Declarable_ptr(last),
            __to_address_Declarable_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Declaration,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Declaration = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Declaration = (*__first).add(*__n);
        __uninitialized_allocator_relocate_d587(
            this as *mut allocator_Declaration_ptr,
            __to_address_Declaration_ptr(*__first),
            __to_address_Declaration_ptr(last),
            __to_address_Declaration_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_1092 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut DefinitionLocation,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut DefinitionLocation = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut DefinitionLocation = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ba9b(
            this as *mut allocator_DefinitionLocation,
            __to_address_DefinitionLocation(*__first),
            __to_address_DefinitionLocation(last),
            __to_address_DefinitionLocation(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_05c1 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut EnumDescription,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut EnumDescription = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut EnumDescription = (*__first).add(*__n);
        __uninitialized_allocator_relocate_2335(
            this as *mut allocator_EnumDescription,
            __to_address_EnumDescription(*__first),
            __to_address_EnumDescription(last),
            __to_address_EnumDescription(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_662f {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut EnumDescription_Entry,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut EnumDescription_Entry = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut EnumDescription_Entry = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
            this as *mut allocator_Entry,
            __to_address_Entry(*__first),
            __to_address_Entry(last),
            __to_address_Entry(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_56bd {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut EnumEntry, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut EnumEntry = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut EnumEntry = (*__first).add(*__n);
        __uninitialized_allocator_relocate_81f1(
            this as *mut allocator_EnumEntry,
            __to_address_EnumEntry(*__first),
            __to_address_EnumEntry(last),
            __to_address_EnumEntry(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f717 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Expression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Expression = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Expression = (*__first).add(*__n);
        __uninitialized_allocator_relocate_620c(
            this as *mut allocator_Expression_ptr,
            __to_address_Expression_ptr(*__first),
            __to_address_Expression_ptr(last),
            __to_address_Expression_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Field, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Field = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Field = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Field_Field_ptr(
            this as *mut allocator_Field,
            __to_address_Field(*__first),
            __to_address_Field(last),
            __to_address_Field(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5860 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut GenericCallable,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut GenericCallable = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut GenericCallable = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1325(
            this as *mut allocator_GenericCallable_ptr,
            __to_address_GenericCallable_ptr(*__first),
            __to_address_GenericCallable_ptr(last),
            __to_address_GenericCallable_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_726a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut GenericParameter,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut GenericParameter = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut GenericParameter = (*__first).add(*__n);
        __uninitialized_allocator_relocate_4ead(
            this as *mut allocator_GenericParameter,
            __to_address_GenericParameter(*__first),
            __to_address_GenericParameter(last),
            __to_address_GenericParameter(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0eff {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut GenericType,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut GenericType = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut GenericType = (*__first).add(*__n);
        __uninitialized_allocator_relocate_474f(
            this as *mut allocator_GenericType_ptr,
            __to_address_GenericType_ptr(*__first),
            __to_address_GenericType_ptr(last),
            __to_address_GenericType_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_0254 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut GlobalContext_KytheInlineMetadata,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut GlobalContext_KytheInlineMetadata = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut GlobalContext_KytheInlineMetadata = (*__first).add(*__n);
        __uninitialized_allocator_relocate_48f1(
            this as *mut allocator_KytheInlineMetadata,
            __to_address_KytheInlineMetadata(*__first),
            __to_address_KytheInlineMetadata(last),
            __to_address_KytheInlineMetadata(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Identifier,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Identifier = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Identifier = (*__first).add(*__n);
        __uninitialized_allocator_relocate_7101(
            this as *mut allocator_Identifier_ptr,
            __to_address_Identifier_ptr(*__first),
            __to_address_Identifier_ptr(last),
            __to_address_Identifier_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Instruction, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Instruction = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Instruction = (*__first).add(*__n);
        __uninitialized_allocator_relocate_832b(
            this as *mut allocator_Instruction,
            __to_address_Instruction(*__first),
            __to_address_Instruction(last),
            __to_address_Instruction(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_76cd {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Item, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Item = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Item = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_Item_Item_ptr(
            this as *mut allocator_Item,
            __to_address_Item(*__first),
            __to_address_Item(last),
            __to_address_Item(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7aaa {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut LabelAndTypes,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut LabelAndTypes = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut LabelAndTypes = (*__first).add(*__n);
        __uninitialized_allocator_relocate_cc8f(
            this as *mut allocator_LabelAndTypes,
            __to_address_LabelAndTypes(*__first),
            __to_address_LabelAndTypes(last),
            __to_address_LabelAndTypes(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_2ffe {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut LabelDeclaration,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut LabelDeclaration = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut LabelDeclaration = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3d7d(
            this as *mut allocator_LabelDeclaration,
            __to_address_LabelDeclaration(*__first),
            __to_address_LabelDeclaration(last),
            __to_address_LabelDeclaration(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_39a3 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *mut Macro, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *mut Macro = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Macro = (*__first).add(*__n);
        __uninitialized_allocator_relocate_3cce(
            this as *mut allocator_Macro_ptr,
            __to_address_Macro_ptr(*__first),
            __to_address_Macro_ptr(last),
            __to_address_Macro_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_794c {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut MatchedInput,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut MatchedInput = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut MatchedInput = (*__first).add(*__n);
        __uninitialized_allocator_relocate_940a(
            this as *mut allocator_MatchedInput,
            __to_address_MatchedInput(*__first),
            __to_address_MatchedInput(last),
            __to_address_MatchedInput(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c292 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *mut Method, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *mut Method = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Method = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a777(
            this as *mut allocator_Method_ptr,
            __to_address_Method_ptr(*__first),
            __to_address_Method_ptr(last),
            __to_address_Method_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_776f {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut NameAndExpression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut NameAndExpression = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut NameAndExpression = (*__first).add(*__n);
        __uninitialized_allocator_relocate_02b4(
            this as *mut allocator_NameAndExpression,
            __to_address_NameAndExpression(*__first),
            __to_address_NameAndExpression(last),
            __to_address_NameAndExpression(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5e94 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut NameAndTypeExpression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut NameAndTypeExpression = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut NameAndTypeExpression = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ff95(
            this as *mut allocator_NameAndTypeExpression,
            __to_address_NameAndTypeExpression(*__first),
            __to_address_NameAndTypeExpression(last),
            __to_address_NameAndTypeExpression(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_8e14 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Namespace,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Namespace = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Namespace = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e7d7(
            this as *mut allocator_Namespace_ptr,
            __to_address_Namespace_ptr(*__first),
            __to_address_Namespace_ptr(last),
            __to_address_Namespace_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_e353 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut ObjectSlotKind,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut ObjectSlotKind = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ObjectSlotKind = (*__first).add(*__n);
        __uninitialized_allocator_relocate_445d(
            this as *mut allocator_ObjectSlotKind,
            __to_address_ObjectSlotKind(*__first),
            __to_address_ObjectSlotKind(last),
            __to_address_ObjectSlotKind(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7fc1 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut ParseResult, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut ParseResult = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut ParseResult = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0b1b(
            this as *mut allocator_ParseResult,
            __to_address_ParseResult(*__first),
            __to_address_ParseResult(last),
            __to_address_ParseResult(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f30a {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut RuntimeFunction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut RuntimeFunction = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut RuntimeFunction = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ff92(
            this as *mut allocator_RuntimeFunction_ptr,
            __to_address_RuntimeFunction_ptr(*__first),
            __to_address_RuntimeFunction_ptr(last),
            __to_address_RuntimeFunction_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_5f2e {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut Signature, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut Signature = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Signature = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e4b7(
            this as *mut allocator_Signature,
            __to_address_Signature(*__first),
            __to_address_Signature(last),
            __to_address_Signature(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b18e {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut SourceId, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut SourceId = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut SourceId = (*__first).add(*__n);
        __uninitialized_allocator_relocate_allocator_SourceId_SourceId_ptr(
            this as *mut allocator_SourceId,
            __to_address_SourceId(*__first),
            __to_address_SourceId(last),
            __to_address_SourceId(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7ae8 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut SourcePosition,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut SourcePosition = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut SourcePosition = (*__first).add(*__n);
        __uninitialized_allocator_relocate_0b52(
            this as *mut allocator_SourcePosition,
            __to_address_SourcePosition(*__first),
            __to_address_SourcePosition(last),
            __to_address_SourcePosition(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6971 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut Statement,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut Statement = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Statement = (*__first).add(*__n);
        __uninitialized_allocator_relocate_ebe4(
            this as *mut allocator_Statement_ptr,
            __to_address_Statement_ptr(*__first),
            __to_address_Statement_ptr(last),
            __to_address_Statement_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ec21 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut StructFieldExpression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut StructFieldExpression = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut StructFieldExpression = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a62a(
            this as *mut allocator_StructFieldExpression,
            __to_address_StructFieldExpression(*__first),
            __to_address_StructFieldExpression(last),
            __to_address_StructFieldExpression(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b8d1 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *mut Symbol, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *mut Symbol = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Symbol = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5a7e(
            this as *mut allocator_Symbol_ptr,
            __to_address_Symbol_ptr(*__first),
            __to_address_Symbol_ptr(last),
            __to_address_Symbol_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_b980 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut TorqueMessage,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut TorqueMessage = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TorqueMessage = (*__first).add(*__n);
        __uninitialized_allocator_relocate_882c(
            this as *mut allocator_TorqueMessage,
            __to_address_TorqueMessage(*__first),
            __to_address_TorqueMessage(last),
            __to_address_TorqueMessage(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_7b2c {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut TryHandler,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut TryHandler = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut TryHandler = (*__first).add(*__n);
        __uninitialized_allocator_relocate_98b8(
            this as *mut allocator_TryHandler_ptr,
            __to_address_TryHandler_ptr(*__first),
            __to_address_TryHandler_ptr(last),
            __to_address_TryHandler_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9b46 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut TypeAlias,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut TypeAlias = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut TypeAlias = (*__first).add(*__n);
        __uninitialized_allocator_relocate_e889(
            this as *mut allocator_TypeAlias_ptr,
            __to_address_TypeAlias_ptr(*__first),
            __to_address_TypeAlias_ptr(last),
            __to_address_TypeAlias_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut TypeChecker, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut TypeChecker = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TypeChecker = (*__first).add(*__n);
        __uninitialized_allocator_relocate_f76b(
            this as *mut allocator_TypeChecker,
            __to_address_TypeChecker(*__first),
            __to_address_TypeChecker(last),
            __to_address_TypeChecker(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_9fdb {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut TypeConstraint,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut TypeConstraint = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TypeConstraint = (*__first).add(*__n);
        __uninitialized_allocator_relocate_95ee(
            this as *mut allocator_TypeConstraint,
            __to_address_TypeConstraint(*__first),
            __to_address_TypeConstraint(last),
            __to_address_TypeConstraint(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_839c {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut *mut TypeExpression,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut *mut TypeExpression = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut TypeExpression = (*__first).add(*__n);
        __uninitialized_allocator_relocate_1c01(
            this as *mut allocator_TypeExpression_ptr,
            __to_address_TypeExpression_ptr(*__first),
            __to_address_TypeExpression_ptr(last),
            __to_address_TypeExpression_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_3087 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut TypeswitchCase,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut TypeswitchCase = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut TypeswitchCase = (*__first).add(*__n);
        __uninitialized_allocator_relocate_5491(
            this as *mut allocator_TypeswitchCase,
            __to_address_TypeswitchCase(*__first),
            __to_address_TypeswitchCase(last),
            __to_address_TypeswitchCase(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_c901 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut *mut Value, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut *mut Value = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut *mut Value = (*__first).add(*__n);
        __uninitialized_allocator_relocate_9af8(
            this as *mut allocator_Value_ptr,
            __to_address_Value_ptr(*__first),
            __to_address_Value_ptr(last),
            __to_address_Value_ptr(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut VisitResult, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut VisitResult = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut VisitResult = (*__first).add(*__n);
        __uninitialized_allocator_relocate_8053(
            this as *mut allocator_VisitResult,
            __to_address_VisitResult(*__first),
            __to_address_VisitResult(last),
            __to_address_VisitResult(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_ce14 {
    #[inline]
    pub unsafe fn __relocate(
        this: *mut Self,
        __first: *mut *mut Function_Parameter,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin: *mut Function_Parameter = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut Function_Parameter = (*__first).add(*__n);
        __uninitialized_allocator_relocate_35aa(
            this as *mut allocator_Parameter,
            __to_address_Parameter(*__first),
            __to_address_Parameter(last),
            __to_address_Parameter(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_f3d5 {
    #[inline]
    pub unsafe fn __relocate(this: *mut Self, __first: *mut *mut JsonValue, __n: *mut usize, __capacity: *mut usize) {
        let new_begin: *mut JsonValue = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        let last: *mut JsonValue = (*__first).add(*__n);
        __uninitialized_allocator_relocate_a0b9(
            this as *mut allocator_JsonValue,
            __to_address_JsonValue(*__first),
            __to_address_JsonValue(last),
            __to_address_JsonValue(new_begin),
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
    }
}

impl __split_buffer_size_layout_465a {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *const JsonObject,
        __first: *mut *mut *const JsonObject,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *const JsonObject {
        let result = (*this).__begin_;
        let last: *mut *const JsonObject = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_1458(
            this as *mut allocator_const_JsonObject_ptr,
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(__pivot),
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(last),
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *const JsonObject = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_1458(
            this as *mut allocator_const_JsonObject_ptr,
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(*__first),
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(__pivot),
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_1c0f {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *const Type,
        __first: *mut *mut *const Type,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *const Type {
        let result = (*this).__begin_;
        let last: *mut *const Type = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_a5ef(
            this as *mut allocator_const_Type_ptr,
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(__pivot),
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(last),
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *const Type = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_a5ef(
            this as *mut allocator_const_Type_ptr,
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(*__first),
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(__pivot),
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_fe78 {
    #[inline]
    pub unsafe fn __Cr___relocate_with_pivot_string_ptr_string_ptr_ref_usize_ref_usize_ref_e460d(
        this: *mut Self,
        __pivot: *mut string,
        __first: *mut *mut string,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut string {
        let result = (*this).__begin_;
        let last: *mut string = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_string_string_ptr(
            this as *mut allocator_string,
            __to_address_string(__pivot),
            __to_address_string(last),
            __to_address_string(Self::__Cr_end_7bf85(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut string = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_string_string_ptr(
            this as *mut allocator_string,
            __to_address_string(*__first),
            __to_address_string(__pivot),
            __to_address_string(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__Cr___swap_layouts_string_ptr_ref_usize_ref_usize_ref_dec5a(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_caff {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut Declaration,
        __first: *mut *mut *mut Declaration,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut Declaration {
        let result = (*this).__begin_;
        let last: *mut *mut Declaration = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_d587(
            this as *mut allocator_Declaration_ptr,
            __to_address_Declaration_ptr(__pivot),
            __to_address_Declaration_ptr(last),
            __to_address_Declaration_ptr(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut Declaration = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_d587(
            this as *mut allocator_Declaration_ptr,
            __to_address_Declaration_ptr(*__first),
            __to_address_Declaration_ptr(__pivot),
            __to_address_Declaration_ptr(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_d14c {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut Field,
        __first: *mut *mut Field,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Field {
        let result = (*this).__begin_;
        let last: *mut Field = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_Field_Field_ptr(
            this as *mut allocator_Field,
            __to_address_Field(__pivot),
            __to_address_Field(last),
            __to_address_Field(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut Field = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_Field_Field_ptr(
            this as *mut allocator_Field,
            __to_address_Field(*__first),
            __to_address_Field(__pivot),
            __to_address_Field(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_e357 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut *mut Identifier,
        __first: *mut *mut *mut Identifier,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut *mut Identifier {
        let result = (*this).__begin_;
        let last: *mut *mut Identifier = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_7101(
            this as *mut allocator_Identifier_ptr,
            __to_address_Identifier_ptr(__pivot),
            __to_address_Identifier_ptr(last),
            __to_address_Identifier_ptr(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut *mut Identifier = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_7101(
            this as *mut allocator_Identifier_ptr,
            __to_address_Identifier_ptr(*__first),
            __to_address_Identifier_ptr(__pivot),
            __to_address_Identifier_ptr(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_5ad0 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut Instruction,
        __first: *mut *mut Instruction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Instruction {
        let result = (*this).__begin_;
        let last: *mut Instruction = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_832b(
            this as *mut allocator_Instruction,
            __to_address_Instruction(__pivot),
            __to_address_Instruction(last),
            __to_address_Instruction(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut Instruction = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_832b(
            this as *mut allocator_Instruction,
            __to_address_Instruction(*__first),
            __to_address_Instruction(__pivot),
            __to_address_Instruction(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_6238 {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut TypeChecker,
        __first: *mut *mut TypeChecker,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut TypeChecker {
        let result = (*this).__begin_;
        let last: *mut TypeChecker = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_f76b(
            this as *mut allocator_TypeChecker,
            __to_address_TypeChecker(__pivot),
            __to_address_TypeChecker(last),
            __to_address_TypeChecker(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut TypeChecker = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_f76b(
            this as *mut allocator_TypeChecker,
            __to_address_TypeChecker(*__first),
            __to_address_TypeChecker(__pivot),
            __to_address_TypeChecker(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

impl __split_buffer_size_layout_a00d {
    #[inline]
    pub unsafe fn __relocate_with_pivot(
        this: *mut Self,
        __pivot: *mut VisitResult,
        __first: *mut *mut VisitResult,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut VisitResult {
        let result = (*this).__begin_;
        let last: *mut VisitResult = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_8053(
            this as *mut allocator_VisitResult,
            __to_address_VisitResult(__pivot),
            __to_address_VisitResult(last),
            __to_address_VisitResult(Self::end(this)),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size_ = (*this).__size_.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize);
        let new_begin: *mut VisitResult = (*this).__begin_.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_8053(
            this as *mut allocator_VisitResult,
            __to_address_VisitResult(*__first),
            __to_address_VisitResult(__pivot),
            __to_address_VisitResult(new_begin),
        );
        (*this).__begin_ = new_begin;
        (*this).__size_ = (*this).__size_.wrapping_add(*__n);
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap_ = (*this).__begin_;
        result
    }
}

// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
// relocating its contents until it runs out of room. This characteristic sets it apart from
// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
// for implementing both `std::vector` and `std::deque`.
//
// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
// uninitialized memory and `x` denotes a valid object):
//
//     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
//      ^                  ^                                    ^                       ^
//  __front_cap_        __begin_                              __end_               __back_cap_
//
// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
//
// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
// `_Layout` allows the above pointers to be stored as different representations, such as integer
// offsets. A layout class template must provide the following interface:
//
//    template<class _Tp, class _Allocator, class _Layout>
//    class __layout {
//    protected:
//      using value_type                     = _Tp;
//      using allocator_type                 = _Allocator;
//      using __alloc_traits                 = allocator_traits<allocator_type>;
//      using reference                      = value_type&;
//      using const_reference                = const value_type&;
//      using size_type                      = typename __alloc_traits::size_type;
//      using difference_type                = typename __alloc_traits::difference_type;
//      using pointer                        = typename __alloc_traits::pointer;
//      using const_pointer                  = typename __alloc_traits::const_pointer;
//      using iterator                       = pointer;
//      using const_iterator                 = const_pointer;
//      using __sentinel_type                = /* type that represents the layout's sentinel */;
//
//    public:
//      __layout() = default;
//      explicit __layout(const allocator_type&);
//
//      pointer __front_cap();
//      const_pointer __front_cap() const;
//
//      pointer begin();
//      const_pointer begin() const;
//
//      pointer end();
//      pointer end() const;
//
//      size_type size() const;
//      bool empty() const;
//      size_type capacity() const;
//
//      allocator_type& __get_allocator();
//      allocator_type const& __get_allocator() const;
//
//      __sentinel_type __raw_sentinel() const;
//      __sentinel_type __raw_capacity() const;
//
//      void __set_data(pointer);
//      void __set_valid_range(pointer __begin, pointer __end);
//      void __set_valid_range(pointer __begin, size_type __size);
//      void __set_sentinel(pointer __end);
//      void __set_sentinel(size_type __size);
//
//      void __set_capacity(size_type __capacity);
//      void __set_capacity(pointer __capacity);
//
//      size_type __front_spare() const;
//      size_type __back_spare() const;
//
//      reference back();
//      const_reference back() const;
//
//      template<class _OtherLayout>
//      void __swap_without_allocator(_OtherLayout&);
//      void swap(__layout&);
//
//      void __reset();
//      void __copy_without_alloc(__layout const&);
//    };
//
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_d41d {
    pub base: __split_buffer_size_layout_465a,
}

impl rt::Destroy for __split_buffer_d41d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d41d) { __split_buffer_d41d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_27db {
    pub base: __split_buffer_size_layout_3733,
}

impl rt::Destroy for __split_buffer_27db {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_27db) { __split_buffer_27db::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_b98a {
    pub base: __split_buffer_size_layout_81de,
}

impl rt::Destroy for __split_buffer_b98a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b98a) { __split_buffer_b98a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_f366 {
    pub base: __split_buffer_size_layout_78c4,
}

impl rt::Destroy for __split_buffer_f366 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f366) { __split_buffer_f366::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_8d80 {
    pub base: __split_buffer_size_layout_269e,
}

impl rt::Destroy for __split_buffer_8d80 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_8d80) { __split_buffer_8d80::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_const_Item_ptr_caea {
    pub base: __split_buffer_size_layout_84e5,
}

impl rt::Destroy for __split_buffer_const_Item_ptr_caea {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_const_Item_ptr_caea) { __split_buffer_const_Item_ptr_caea::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_const_Type_ptr_ef15 {
    pub base: __split_buffer_size_layout_1c0f,
}

impl rt::Destroy for __split_buffer_const_Type_ptr_ef15 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_const_Type_ptr_ef15) { __split_buffer_const_Type_ptr_ef15::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_6307 {
    pub base: __split_buffer_size_layout_3066,
}

impl rt::Destroy for __split_buffer_6307 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_6307) { __split_buffer_6307::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_c98e {
    pub base: __split_buffer_size_layout_2232,
}

impl rt::Destroy for __split_buffer_c98e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c98e) { __split_buffer_c98e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_50fb {
    pub base: __split_buffer_size_layout_5661,
}

impl rt::Destroy for __split_buffer_50fb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_50fb) { __split_buffer_50fb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_c685 {
    pub base: __split_buffer_size_layout_47fb,
}

impl rt::Destroy for __split_buffer_c685 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c685) { __split_buffer_c685::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_3112 {
    pub base: __split_buffer_size_layout_bb55,
}

impl rt::Destroy for __split_buffer_3112 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3112) { __split_buffer_3112::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_470d {
    pub base: __split_buffer_size_layout_6b53,
}

impl rt::Destroy for __split_buffer_470d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_470d) { __split_buffer_470d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_78ca {
    pub base: __split_buffer_size_layout_84d2,
}

impl rt::Destroy for __split_buffer_78ca {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_78ca) { __split_buffer_78ca::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_8e8b {
    pub base: __split_buffer_size_layout_d7f5,
}

impl rt::Destroy for __split_buffer_8e8b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_8e8b) { __split_buffer_8e8b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_1500 {
    pub base: __split_buffer_size_layout_0fa1,
}

impl rt::Destroy for __split_buffer_1500 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_1500) {
        let _hidden = rt::hide_thrown();
        __split_buffer_1500::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_e553 {
    pub base: __split_buffer_size_layout_e019,
}

impl rt::Destroy for __split_buffer_e553 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_e553) {
        let _hidden = rt::hide_thrown();
        __split_buffer_e553::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_85da {
    pub base: __split_buffer_size_layout_a633,
}

impl rt::Destroy for __split_buffer_85da {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_85da) { __split_buffer_85da::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_d972 {
    pub base: __split_buffer_size_layout_c04d,
}

impl rt::Destroy for __split_buffer_d972 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d972) { __split_buffer_d972::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_7f59 {
    pub base: __split_buffer_size_layout_c008,
}

impl rt::Destroy for __split_buffer_7f59 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7f59) { __split_buffer_7f59::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_unique_ptr_Rule_0b9b {
    pub base: __split_buffer_size_layout_ac24,
}

impl rt::Destroy for __split_buffer_unique_ptr_Rule_0b9b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_unique_ptr_Rule_0b9b) {
        __split_buffer_unique_ptr_Rule_0b9b::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ebfd {
    pub base: __split_buffer_size_layout_0e43,
}

impl rt::Destroy for __split_buffer_ebfd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ebfd) { __split_buffer_ebfd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_unique_ptr_Type_f3a3 {
    pub base: __split_buffer_size_layout_cafb,
}

impl rt::Destroy for __split_buffer_unique_ptr_Type_f3a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_unique_ptr_Type_f3a3) {
        __split_buffer_unique_ptr_Type_f3a3::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_vector_string_4db7 {
    pub base: __split_buffer_size_layout_b95a,
}

impl rt::Destroy for __split_buffer_vector_string_4db7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_vector_string_4db7) { __split_buffer_vector_string_4db7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_fbd9 {
    pub base: __split_buffer_size_layout_93f9,
}

impl rt::Destroy for __split_buffer_fbd9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_fbd9) { __split_buffer_fbd9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Annotation_5436 {
    pub base: __split_buffer_size_layout_3f83,
}

impl rt::Destroy for __split_buffer_Annotation_5436 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Annotation_5436) { __split_buffer_Annotation_5436::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_3559 {
    pub base: __split_buffer_size_layout_eb8b,
}

impl rt::Destroy for __split_buffer_3559 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_3559) { __split_buffer_3559::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_BitField_3401 {
    pub base: __split_buffer_size_layout_97b6,
}

impl rt::Destroy for __split_buffer_BitField_3401 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_BitField_3401) { __split_buffer_BitField_3401::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_f4a4 {
    pub base: __split_buffer_size_layout_de63,
}

impl rt::Destroy for __split_buffer_f4a4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_f4a4) { __split_buffer_f4a4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Block_ptr_ptr_7b24 {
    pub base: __split_buffer_pointer_layout_d925,
}

impl rt::Destroy for __split_buffer_Block_ptr_ptr_7b24 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Block_ptr_ptr_7b24) { __split_buffer_Block_ptr_ptr_7b24::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Block_ptr_8f05 {
    pub base: __split_buffer_size_layout_6196,
}

impl rt::Destroy for __split_buffer_Block_ptr_8f05 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Block_ptr_8f05) { __split_buffer_Block_ptr_8f05::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Builtin_ptr_f921 {
    pub base: __split_buffer_size_layout_3a46,
}

impl rt::Destroy for __split_buffer_Builtin_ptr_f921 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Builtin_ptr_f921) { __split_buffer_Builtin_ptr_f921::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_7504 {
    pub base: __split_buffer_size_layout_1150,
}

impl rt::Destroy for __split_buffer_7504 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_7504) { __split_buffer_7504::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_02ac {
    pub base: __split_buffer_size_layout_5929,
}

impl rt::Destroy for __split_buffer_02ac {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_02ac) { __split_buffer_02ac::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Declarable_ptr_3431 {
    pub base: __split_buffer_size_layout_39ae,
}

impl rt::Destroy for __split_buffer_Declarable_ptr_3431 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Declarable_ptr_3431) { __split_buffer_Declarable_ptr_3431::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Declaration_ptr_b1fd {
    pub base: __split_buffer_size_layout_caff,
}

impl rt::Destroy for __split_buffer_Declaration_ptr_b1fd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Declaration_ptr_b1fd) {
        __split_buffer_Declaration_ptr_b1fd::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_9e25 {
    pub base: __split_buffer_size_layout_1092,
}

impl rt::Destroy for __split_buffer_9e25 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9e25) { __split_buffer_9e25::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_EnumDescription_4f31 {
    pub base: __split_buffer_size_layout_05c1,
}

impl rt::Destroy for __split_buffer_EnumDescription_4f31 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_EnumDescription_4f31) {
        __split_buffer_EnumDescription_4f31::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Entry_fb97 {
    pub base: __split_buffer_size_layout_662f,
}

impl rt::Destroy for __split_buffer_Entry_fb97 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Entry_fb97) { __split_buffer_Entry_fb97::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_EnumEntry_2e1e {
    pub base: __split_buffer_size_layout_56bd,
}

impl rt::Destroy for __split_buffer_EnumEntry_2e1e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_EnumEntry_2e1e) { __split_buffer_EnumEntry_2e1e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Expression_ptr_a4b1 {
    pub base: __split_buffer_size_layout_f717,
}

impl rt::Destroy for __split_buffer_Expression_ptr_a4b1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Expression_ptr_a4b1) { __split_buffer_Expression_ptr_a4b1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Field_3beb {
    pub base: __split_buffer_size_layout_d14c,
}

impl rt::Destroy for __split_buffer_Field_3beb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Field_3beb) { __split_buffer_Field_3beb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_b0dd {
    pub base: __split_buffer_size_layout_5860,
}

impl rt::Destroy for __split_buffer_b0dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_b0dd) { __split_buffer_b0dd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_GenericParameter_8df6 {
    pub base: __split_buffer_size_layout_726a,
}

impl rt::Destroy for __split_buffer_GenericParameter_8df6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_GenericParameter_8df6) {
        __split_buffer_GenericParameter_8df6::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_GenericType_ptr_136b {
    pub base: __split_buffer_size_layout_0eff,
}

impl rt::Destroy for __split_buffer_GenericType_ptr_136b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_GenericType_ptr_136b) {
        __split_buffer_GenericType_ptr_136b::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_cdc8 {
    pub base: __split_buffer_size_layout_0254,
}

impl rt::Destroy for __split_buffer_cdc8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_cdc8) { __split_buffer_cdc8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Identifier_ptr_2308 {
    pub base: __split_buffer_size_layout_e357,
}

impl rt::Destroy for __split_buffer_Identifier_ptr_2308 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Identifier_ptr_2308) { __split_buffer_Identifier_ptr_2308::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Instruction_d9f4 {
    pub base: __split_buffer_size_layout_5ad0,
}

impl rt::Destroy for __split_buffer_Instruction_d9f4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Instruction_d9f4) { __split_buffer_Instruction_d9f4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Item_f332 {
    pub base: __split_buffer_size_layout_76cd,
}

impl rt::Destroy for __split_buffer_Item_f332 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Item_f332) { __split_buffer_Item_f332::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_LabelAndTypes_4671 {
    pub base: __split_buffer_size_layout_7aaa,
}

impl rt::Destroy for __split_buffer_LabelAndTypes_4671 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_LabelAndTypes_4671) { __split_buffer_LabelAndTypes_4671::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_LabelDeclaration_a540 {
    pub base: __split_buffer_size_layout_2ffe,
}

impl rt::Destroy for __split_buffer_LabelDeclaration_a540 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_LabelDeclaration_a540) {
        __split_buffer_LabelDeclaration_a540::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Macro_ptr_5070 {
    pub base: __split_buffer_size_layout_39a3,
}

impl rt::Destroy for __split_buffer_Macro_ptr_5070 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Macro_ptr_5070) { __split_buffer_Macro_ptr_5070::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_MatchedInput_27e1 {
    pub base: __split_buffer_size_layout_794c,
}

impl rt::Destroy for __split_buffer_MatchedInput_27e1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_MatchedInput_27e1) { __split_buffer_MatchedInput_27e1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Method_ptr_7350 {
    pub base: __split_buffer_size_layout_c292,
}

impl rt::Destroy for __split_buffer_Method_ptr_7350 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Method_ptr_7350) { __split_buffer_Method_ptr_7350::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_cc5b {
    pub base: __split_buffer_size_layout_776f,
}

impl rt::Destroy for __split_buffer_cc5b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_cc5b) { __split_buffer_cc5b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_c51d {
    pub base: __split_buffer_size_layout_5e94,
}

impl rt::Destroy for __split_buffer_c51d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_c51d) { __split_buffer_c51d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Namespace_ptr_85ed {
    pub base: __split_buffer_size_layout_8e14,
}

impl rt::Destroy for __split_buffer_Namespace_ptr_85ed {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Namespace_ptr_85ed) { __split_buffer_Namespace_ptr_85ed::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ObjectSlotKind_dde7 {
    pub base: __split_buffer_size_layout_e353,
}

impl rt::Destroy for __split_buffer_ObjectSlotKind_dde7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ObjectSlotKind_dde7) { __split_buffer_ObjectSlotKind_dde7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_ParseResult_637d {
    pub base: __split_buffer_size_layout_7fc1,
}

impl rt::Destroy for __split_buffer_ParseResult_637d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_ParseResult_637d) { __split_buffer_ParseResult_637d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_9f83 {
    pub base: __split_buffer_size_layout_f30a,
}

impl rt::Destroy for __split_buffer_9f83 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9f83) { __split_buffer_9f83::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Signature_f588 {
    pub base: __split_buffer_size_layout_5f2e,
}

impl rt::Destroy for __split_buffer_Signature_f588 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Signature_f588) { __split_buffer_Signature_f588::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_SourceId_3837 {
    pub base: __split_buffer_size_layout_b18e,
}

impl rt::Destroy for __split_buffer_SourceId_3837 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SourceId_3837) { __split_buffer_SourceId_3837::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_SourcePosition_145a {
    pub base: __split_buffer_size_layout_7ae8,
}

impl rt::Destroy for __split_buffer_SourcePosition_145a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SourcePosition_145a) { __split_buffer_SourcePosition_145a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Statement_ptr_c2fa {
    pub base: __split_buffer_size_layout_6971,
}

impl rt::Destroy for __split_buffer_Statement_ptr_c2fa {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Statement_ptr_c2fa) { __split_buffer_Statement_ptr_c2fa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_bcac {
    pub base: __split_buffer_size_layout_ec21,
}

impl rt::Destroy for __split_buffer_bcac {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_bcac) { __split_buffer_bcac::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Symbol_ptr_6ea3 {
    pub base: __split_buffer_size_layout_b8d1,
}

impl rt::Destroy for __split_buffer_Symbol_ptr_6ea3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Symbol_ptr_6ea3) { __split_buffer_Symbol_ptr_6ea3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TorqueMessage_2cca {
    pub base: __split_buffer_size_layout_b980,
}

impl rt::Destroy for __split_buffer_TorqueMessage_2cca {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TorqueMessage_2cca) { __split_buffer_TorqueMessage_2cca::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TryHandler_ptr_aa26 {
    pub base: __split_buffer_size_layout_7b2c,
}

impl rt::Destroy for __split_buffer_TryHandler_ptr_aa26 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TryHandler_ptr_aa26) { __split_buffer_TryHandler_ptr_aa26::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TypeAlias_ptr_2a6e {
    pub base: __split_buffer_size_layout_9b46,
}

impl rt::Destroy for __split_buffer_TypeAlias_ptr_2a6e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TypeAlias_ptr_2a6e) { __split_buffer_TypeAlias_ptr_2a6e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TypeChecker_c211 {
    pub base: __split_buffer_size_layout_6238,
}

impl rt::Destroy for __split_buffer_TypeChecker_c211 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TypeChecker_c211) { __split_buffer_TypeChecker_c211::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TypeConstraint_c88a {
    pub base: __split_buffer_size_layout_9fdb,
}

impl rt::Destroy for __split_buffer_TypeConstraint_c88a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TypeConstraint_c88a) { __split_buffer_TypeConstraint_c88a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_90b6 {
    pub base: __split_buffer_size_layout_839c,
}

impl rt::Destroy for __split_buffer_90b6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_90b6) { __split_buffer_90b6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TypeswitchCase_dc56 {
    pub base: __split_buffer_size_layout_3087,
}

impl rt::Destroy for __split_buffer_TypeswitchCase_dc56 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TypeswitchCase_dc56) { __split_buffer_TypeswitchCase_dc56::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Value_ptr_3d50 {
    pub base: __split_buffer_size_layout_c901,
}

impl rt::Destroy for __split_buffer_Value_ptr_3d50 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Value_ptr_3d50) { __split_buffer_Value_ptr_3d50::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_VisitResult_f7bc {
    pub base: __split_buffer_size_layout_a00d,
}

impl rt::Destroy for __split_buffer_VisitResult_f7bc {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_VisitResult_f7bc) { __split_buffer_VisitResult_f7bc::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Parameter_b8e8 {
    pub base: __split_buffer_size_layout_ce14,
}

impl rt::Destroy for __split_buffer_Parameter_b8e8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Parameter_b8e8) { __split_buffer_Parameter_b8e8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_JsonValue_5bd3 {
    pub base: __split_buffer_size_layout_f3d5,
}

impl rt::Destroy for __split_buffer_JsonValue_5bd3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_JsonValue_5bd3) { __split_buffer_JsonValue_5bd3::dtor(this) }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_new_0b6d6() -> Self { Self { base: __split_buffer_pointer_layout_1e63::__Cr_new_3f20b() } }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: __split_buffer_pointer_layout_d925::new() } }
}

impl __split_buffer_d41d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_465a::begin(this as *mut __split_buffer_size_layout_465a),
        );
    }
}

impl __split_buffer_27db {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_3733::begin(this as *mut __split_buffer_size_layout_3733),
        );
    }
}

impl __split_buffer_b98a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_81de::begin(this as *mut __split_buffer_size_layout_81de),
        );
    }
}

impl __split_buffer_f366 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_78c4::begin(this as *mut __split_buffer_size_layout_78c4),
        );
    }
}

impl __split_buffer_8d80 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_269e::begin(this as *mut __split_buffer_size_layout_269e),
        );
    }
}

impl __split_buffer_const_Item_ptr_caea {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_84e5::begin(this as *mut __split_buffer_size_layout_84e5),
        );
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_1c0f::begin(this as *mut __split_buffer_size_layout_1c0f),
        );
    }
}

impl __split_buffer_6307 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_3066::begin(this as *mut __split_buffer_size_layout_3066),
        );
    }
}

impl __split_buffer_c98e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_2232::begin(this as *mut __split_buffer_size_layout_2232),
        );
    }
}

impl __split_buffer_50fb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5661::begin(this as *mut __split_buffer_size_layout_5661),
        );
    }
}

impl __split_buffer_c685 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_47fb::begin(this as *mut __split_buffer_size_layout_47fb),
        );
    }
}

impl __split_buffer_3112 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_bb55::begin(this as *mut __split_buffer_size_layout_bb55),
        );
    }
}

impl __split_buffer_470d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_6b53::begin(this as *mut __split_buffer_size_layout_6b53),
        );
    }
}

impl __split_buffer_78ca {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_84d2::begin(this as *mut __split_buffer_size_layout_84d2),
        );
    }
}

impl __split_buffer_8e8b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d7f5::begin(this as *mut __split_buffer_size_layout_d7f5),
        );
    }
}

impl __split_buffer_1500 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0fa1::begin(this as *mut __split_buffer_size_layout_0fa1),
        );
    }
}

impl __split_buffer_e553 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_e019::begin(this as *mut __split_buffer_size_layout_e019),
        );
    }
}

impl __split_buffer_85da {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_a633::begin(this as *mut __split_buffer_size_layout_a633),
        );
    }
}

impl __split_buffer_d972 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_c04d::begin(this as *mut __split_buffer_size_layout_c04d),
        );
    }
}

impl __split_buffer_7f59 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_c008::begin(this as *mut __split_buffer_size_layout_c008),
        );
    }
}

impl __split_buffer_unique_ptr_Rule_0b9b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ac24::begin(this as *mut __split_buffer_size_layout_ac24),
        );
    }
}

impl __split_buffer_ebfd {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0e43::begin(this as *mut __split_buffer_size_layout_0e43),
        );
    }
}

impl __split_buffer_unique_ptr_Type_f3a3 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_cafb::begin(this as *mut __split_buffer_size_layout_cafb),
        );
    }
}

impl __split_buffer_vector_string_4db7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_b95a::begin(this as *mut __split_buffer_size_layout_b95a),
        );
    }
}

impl __split_buffer_fbd9 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_93f9::begin(this as *mut __split_buffer_size_layout_93f9),
        );
    }
}

impl __split_buffer_Annotation_5436 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_3f83::begin(this as *mut __split_buffer_size_layout_3f83),
        );
    }
}

impl __split_buffer_3559 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_eb8b::begin(this as *mut __split_buffer_size_layout_eb8b),
        );
    }
}

impl __split_buffer_BitField_3401 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_97b6::begin(this as *mut __split_buffer_size_layout_97b6),
        );
    }
}

impl __split_buffer_f4a4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_de63::begin(this as *mut __split_buffer_size_layout_de63),
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925),
        );
    }
}

impl __split_buffer_Block_ptr_8f05 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_6196::begin(this as *mut __split_buffer_size_layout_6196),
        );
    }
}

impl __split_buffer_Builtin_ptr_f921 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_3a46::begin(this as *mut __split_buffer_size_layout_3a46),
        );
    }
}

impl __split_buffer_7504 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_1150::begin(this as *mut __split_buffer_size_layout_1150),
        );
    }
}

impl __split_buffer_02ac {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5929::begin(this as *mut __split_buffer_size_layout_5929),
        );
    }
}

impl __split_buffer_Declarable_ptr_3431 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_39ae::begin(this as *mut __split_buffer_size_layout_39ae),
        );
    }
}

impl __split_buffer_Declaration_ptr_b1fd {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_caff::begin(this as *mut __split_buffer_size_layout_caff),
        );
    }
}

impl __split_buffer_9e25 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_1092::begin(this as *mut __split_buffer_size_layout_1092),
        );
    }
}

impl __split_buffer_EnumDescription_4f31 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_05c1::begin(this as *mut __split_buffer_size_layout_05c1),
        );
    }
}

impl __split_buffer_Entry_fb97 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_662f::begin(this as *mut __split_buffer_size_layout_662f),
        );
    }
}

impl __split_buffer_EnumEntry_2e1e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_56bd::begin(this as *mut __split_buffer_size_layout_56bd),
        );
    }
}

impl __split_buffer_Expression_ptr_a4b1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_f717::begin(this as *mut __split_buffer_size_layout_f717),
        );
    }
}

impl __split_buffer_Field_3beb {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_d14c::begin(this as *mut __split_buffer_size_layout_d14c),
        );
    }
}

impl __split_buffer_b0dd {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5860::begin(this as *mut __split_buffer_size_layout_5860),
        );
    }
}

impl __split_buffer_GenericParameter_8df6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_726a::begin(this as *mut __split_buffer_size_layout_726a),
        );
    }
}

impl __split_buffer_GenericType_ptr_136b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0eff::begin(this as *mut __split_buffer_size_layout_0eff),
        );
    }
}

impl __split_buffer_cdc8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_0254::begin(this as *mut __split_buffer_size_layout_0254),
        );
    }
}

impl __split_buffer_Identifier_ptr_2308 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_e357::begin(this as *mut __split_buffer_size_layout_e357),
        );
    }
}

impl __split_buffer_Instruction_d9f4 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5ad0::begin(this as *mut __split_buffer_size_layout_5ad0),
        );
    }
}

impl __split_buffer_Item_f332 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_76cd::begin(this as *mut __split_buffer_size_layout_76cd),
        );
    }
}

impl __split_buffer_LabelAndTypes_4671 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7aaa::begin(this as *mut __split_buffer_size_layout_7aaa),
        );
    }
}

impl __split_buffer_LabelDeclaration_a540 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_2ffe::begin(this as *mut __split_buffer_size_layout_2ffe),
        );
    }
}

impl __split_buffer_Macro_ptr_5070 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_39a3::begin(this as *mut __split_buffer_size_layout_39a3),
        );
    }
}

impl __split_buffer_MatchedInput_27e1 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_794c::begin(this as *mut __split_buffer_size_layout_794c),
        );
    }
}

impl __split_buffer_Method_ptr_7350 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_c292::begin(this as *mut __split_buffer_size_layout_c292),
        );
    }
}

impl __split_buffer_cc5b {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_776f::begin(this as *mut __split_buffer_size_layout_776f),
        );
    }
}

impl __split_buffer_c51d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5e94::begin(this as *mut __split_buffer_size_layout_5e94),
        );
    }
}

impl __split_buffer_Namespace_ptr_85ed {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_8e14::begin(this as *mut __split_buffer_size_layout_8e14),
        );
    }
}

impl __split_buffer_ObjectSlotKind_dde7 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_e353::begin(this as *mut __split_buffer_size_layout_e353),
        );
    }
}

impl __split_buffer_ParseResult_637d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7fc1::begin(this as *mut __split_buffer_size_layout_7fc1),
        );
    }
}

impl __split_buffer_9f83 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_f30a::begin(this as *mut __split_buffer_size_layout_f30a),
        );
    }
}

impl __split_buffer_Signature_f588 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_5f2e::begin(this as *mut __split_buffer_size_layout_5f2e),
        );
    }
}

impl __split_buffer_SourceId_3837 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_b18e::begin(this as *mut __split_buffer_size_layout_b18e),
        );
    }
}

impl __split_buffer_SourcePosition_145a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7ae8::begin(this as *mut __split_buffer_size_layout_7ae8),
        );
    }
}

impl __split_buffer_Statement_ptr_c2fa {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_6971::begin(this as *mut __split_buffer_size_layout_6971),
        );
    }
}

impl __split_buffer_bcac {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ec21::begin(this as *mut __split_buffer_size_layout_ec21),
        );
    }
}

impl __split_buffer_Symbol_ptr_6ea3 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_b8d1::begin(this as *mut __split_buffer_size_layout_b8d1),
        );
    }
}

impl __split_buffer_TorqueMessage_2cca {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_b980::begin(this as *mut __split_buffer_size_layout_b980),
        );
    }
}

impl __split_buffer_TryHandler_ptr_aa26 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_7b2c::begin(this as *mut __split_buffer_size_layout_7b2c),
        );
    }
}

impl __split_buffer_TypeAlias_ptr_2a6e {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_9b46::begin(this as *mut __split_buffer_size_layout_9b46),
        );
    }
}

impl __split_buffer_TypeChecker_c211 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_6238::begin(this as *mut __split_buffer_size_layout_6238),
        );
    }
}

impl __split_buffer_TypeConstraint_c88a {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_9fdb::begin(this as *mut __split_buffer_size_layout_9fdb),
        );
    }
}

impl __split_buffer_90b6 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_839c::begin(this as *mut __split_buffer_size_layout_839c),
        );
    }
}

impl __split_buffer_TypeswitchCase_dc56 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_3087::begin(this as *mut __split_buffer_size_layout_3087),
        );
    }
}

impl __split_buffer_Value_ptr_3d50 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_c901::begin(this as *mut __split_buffer_size_layout_c901),
        );
    }
}

impl __split_buffer_VisitResult_f7bc {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_a00d::begin(this as *mut __split_buffer_size_layout_a00d),
        );
    }
}

impl __split_buffer_Parameter_b8e8 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_ce14::begin(this as *mut __split_buffer_size_layout_ce14),
        );
    }
}

impl __split_buffer_JsonValue_5bd3 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__destruct_at_end(
            this,
            __split_buffer_size_layout_f3d5::begin(this as *mut __split_buffer_size_layout_f3d5),
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_front_b605f(this: *mut Self) -> *mut *mut string {
        __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63)
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut *mut *mut Block {
        __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925)
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_pop_front_bbdb7(this: *mut Self) {
        Self::__Cr___destruct_at_begin_string_ptr_ptr_bd718(
            this,
            __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63)
                .add(1),
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn pop_front(this: *mut Self) {
        Self::__destruct_at_begin(
            this,
            __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925).add(1),
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn pop_back(this: *mut Self) {
        Self::__Cr___destruct_at_end_string_ptr_ptr_1006d(
            this,
            __split_buffer_pointer_layout_1e63::__Cr_end_e8361(this as *mut __split_buffer_pointer_layout_1e63).sub(1),
        );
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_begin_string_ptr_ptr_bd718(this: *mut Self, __new_begin: *mut *mut string) {
        Self::__Cr___destruct_at_begin_string_ptr_ptr_true_type_6d933(
            this,
            __new_begin,
            *(&mut rt::zeroed!(is_trivially_destructible_string_ptr) as *mut is_trivially_destructible_string_ptr
                as *mut true_type),
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn __destruct_at_begin(this: *mut Self, __new_begin: *mut *mut *mut Block) {
        Self::__destruct_at_begin_true_type(
            this,
            __new_begin,
            *(&mut rt::zeroed!(is_trivially_destructible_Block_ptr_ptr) as *mut is_trivially_destructible_Block_ptr_ptr
                as *mut true_type),
        );
    }
}

impl __split_buffer_d41d {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const JsonObject) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_27db {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const AggregateType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_b98a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const BuiltinPointerType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_f366 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const ClassType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_8d80 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const ExternMacro) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_const_Item_ptr_caea {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const Item) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *const Type) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_6307 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut optional_const_Type_ptr) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_c98e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_string_JsonValue) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_50fb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_GenericCallable_ptr_string) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_c685 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_SourcePosition_SourcePosition) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_3112 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut pair_TorqueMacro_ptr_SourceId) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_470d {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_InstanceTypeTree) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_78ca {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_AggregateType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_8e8b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_AstNode) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_1500 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Binding_LocalLabel) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_e553 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Binding_LocalValue) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_85da {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_BitFieldStructType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_d972 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Declarable) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_7f59 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Namespace) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_unique_ptr_Rule_0b9b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Rule) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ebfd {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Symbol) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_unique_ptr_Type_f3a3 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Type) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_vector_string_4db7 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut vector_string) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_fbd9 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut vector_Declaration_ptr) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Annotation_5436 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Annotation) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_3559 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Binding_LocalLabel) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_BitField_3401 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BitField) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_f4a4 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut BitFieldDeclaration) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut *mut Block) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Block_ptr_8f05 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Block) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Builtin_ptr_f921 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Builtin) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_7504 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ClassFieldExpression) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_02ac {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ConditionalAnnotation) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Declarable_ptr_3431 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Declarable) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Declaration_ptr_b1fd {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Declaration) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_9e25 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut DefinitionLocation) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_EnumDescription_4f31 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut EnumDescription) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Entry_fb97 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut EnumDescription_Entry) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_EnumEntry_2e1e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut EnumEntry) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Expression_ptr_a4b1 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Expression) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Field_3beb {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Field) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_b0dd {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut GenericCallable) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_GenericParameter_8df6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut GenericParameter) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_GenericType_ptr_136b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut GenericType) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_cdc8 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut GlobalContext_KytheInlineMetadata) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Identifier_ptr_2308 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Identifier) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Instruction_d9f4 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Instruction) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Item_f332 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Item) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_LabelAndTypes_4671 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut LabelAndTypes) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_LabelDeclaration_a540 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut LabelDeclaration) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Macro_ptr_5070 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Macro) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_MatchedInput_27e1 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut MatchedInput) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Method_ptr_7350 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Method) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_cc5b {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut NameAndExpression) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_c51d {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut NameAndTypeExpression) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Namespace_ptr_85ed {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Namespace) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ObjectSlotKind_dde7 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ObjectSlotKind) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_ParseResult_637d {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut ParseResult) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_9f83 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut RuntimeFunction) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Signature_f588 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Signature) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_SourceId_3837 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut SourceId) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_SourcePosition_145a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut SourcePosition) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Statement_ptr_c2fa {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Statement) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_bcac {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut StructFieldExpression) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Symbol_ptr_6ea3 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Symbol) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TorqueMessage_2cca {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TorqueMessage) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TryHandler_ptr_aa26 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut TryHandler) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TypeAlias_ptr_2a6e {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut TypeAlias) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TypeChecker_c211 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TypeChecker) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TypeConstraint_c88a {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TypeConstraint) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_90b6 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut TypeExpression) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_TypeswitchCase_dc56 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut TypeswitchCase) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Value_ptr_3d50 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut *mut Value) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_VisitResult_f7bc {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut VisitResult) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_Parameter_b8e8 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut Function_Parameter) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_JsonValue_5bd3 {
    #[inline]
    pub unsafe fn __destruct_at_end(this: *mut Self, __new_last: *mut JsonValue) {
        Self::__destruct_at_end_false_type(this, __new_last, rt::zeroed!(false_type));
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___swap_without_allocator___split_buffer_string_ptr_3201_ref_182f6(
        this: *mut Self,
        __other: *mut Self,
    ) {
        __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_cea36(
            this as *mut __split_buffer_pointer_layout_1e63,
            &raw mut (*__other).base,
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn __swap_without_allocator(this: *mut Self, __other: *mut Self) {
        __split_buffer_pointer_layout_d925::__swap_without_allocator(
            this as *mut __split_buffer_pointer_layout_d925,
            &raw mut (*__other).base,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_d41d__ConstructTransaction {
    pub __pos_: *mut *const JsonObject,
    pub __end_: *mut *const JsonObject,
    pub __parent_: *mut __split_buffer_d41d,
}

impl rt::Destroy for __split_buffer_d41d__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_d41d__ConstructTransaction) {
        __split_buffer_d41d__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_const_Type_ptr_ef15__ConstructTransaction {
    pub __pos_: *mut *const Type,
    pub __end_: *mut *const Type,
    pub __parent_: *mut __split_buffer_const_Type_ptr_ef15,
}

impl rt::Destroy for __split_buffer_const_Type_ptr_ef15__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_const_Type_ptr_ef15__ConstructTransaction) {
        __split_buffer_const_Type_ptr_ef15__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction {
    pub __pos_: *mut *mut *mut Block,
    pub __end_: *mut *mut *mut Block,
    pub __parent_: *mut __split_buffer_Block_ptr_ptr_7b24,
}

impl rt::Destroy for __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction) {
        __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Declaration_ptr_b1fd__ConstructTransaction {
    pub __pos_: *mut *mut Declaration,
    pub __end_: *mut *mut Declaration,
    pub __parent_: *mut __split_buffer_Declaration_ptr_b1fd,
}

impl rt::Destroy for __split_buffer_Declaration_ptr_b1fd__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Declaration_ptr_b1fd__ConstructTransaction) {
        __split_buffer_Declaration_ptr_b1fd__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_9e25__ConstructTransaction {
    pub __pos_: *mut DefinitionLocation,
    pub __end_: *mut DefinitionLocation,
    pub __parent_: *mut __split_buffer_9e25,
}

impl rt::Destroy for __split_buffer_9e25__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_9e25__ConstructTransaction) {
        __split_buffer_9e25__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Field_3beb__ConstructTransaction {
    pub __pos_: *mut Field,
    pub __end_: *mut Field,
    pub __parent_: *mut __split_buffer_Field_3beb,
}

impl rt::Destroy for __split_buffer_Field_3beb__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Field_3beb__ConstructTransaction) {
        __split_buffer_Field_3beb__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Identifier_ptr_2308__ConstructTransaction {
    pub __pos_: *mut *mut Identifier,
    pub __end_: *mut *mut Identifier,
    pub __parent_: *mut __split_buffer_Identifier_ptr_2308,
}

impl rt::Destroy for __split_buffer_Identifier_ptr_2308__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Identifier_ptr_2308__ConstructTransaction) {
        __split_buffer_Identifier_ptr_2308__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_Instruction_d9f4__ConstructTransaction {
    pub __pos_: *mut Instruction,
    pub __end_: *mut Instruction,
    pub __parent_: *mut __split_buffer_Instruction_d9f4,
}

impl rt::Destroy for __split_buffer_Instruction_d9f4__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_Instruction_d9f4__ConstructTransaction) {
        __split_buffer_Instruction_d9f4__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_SourcePosition_145a__ConstructTransaction {
    pub __pos_: *mut SourcePosition,
    pub __end_: *mut SourcePosition,
    pub __parent_: *mut __split_buffer_SourcePosition_145a,
}

impl rt::Destroy for __split_buffer_SourcePosition_145a__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_SourcePosition_145a__ConstructTransaction) {
        __split_buffer_SourcePosition_145a__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_TypeChecker_c211__ConstructTransaction {
    pub __pos_: *mut TypeChecker,
    pub __end_: *mut TypeChecker,
    pub __parent_: *mut __split_buffer_TypeChecker_c211,
}

impl rt::Destroy for __split_buffer_TypeChecker_c211__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_TypeChecker_c211__ConstructTransaction) {
        __split_buffer_TypeChecker_c211__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __split_buffer_VisitResult_f7bc__ConstructTransaction {
    pub __pos_: *mut VisitResult,
    pub __end_: *mut VisitResult,
    pub __parent_: *mut __split_buffer_VisitResult_f7bc,
}

impl rt::Destroy for __split_buffer_VisitResult_f7bc__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer_VisitResult_f7bc__ConstructTransaction) {
        __split_buffer_VisitResult_f7bc__ConstructTransaction::dtor(this)
    }
}

impl __split_buffer_d41d__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_d41d, __p: *mut *const JsonObject, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_const_Type_ptr_ef15__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_const_Type_ptr_ef15, __p: *mut *const Type, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_string_ptr_3201__ConstructTransaction {
    #[inline]
    pub unsafe fn __Cr_new___split_buffer_string_ptr_3201_ptr_string_ptr_p_c4274(
        __parent: *mut __split_buffer_string_ptr_3201,
        __p: *mut *mut string,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_string_a8b6__ConstructTransaction {
    #[inline]
    pub unsafe fn __Cr_new___split_buffer_string_a8b6_ptr_string_ptr_usize_0debd(
        __parent: *mut __split_buffer_string_a8b6,
        __p: *mut string,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Block_ptr_ptr_7b24, __p: *mut *mut *mut Block, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Declaration_ptr_b1fd__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __parent: *mut __split_buffer_Declaration_ptr_b1fd,
        __p: *mut *mut Declaration,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_9e25__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_9e25, __p: *mut DefinitionLocation, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Field_3beb__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Field_3beb, __p: *mut Field, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Identifier_ptr_2308__ConstructTransaction {
    #[inline]
    pub unsafe fn new(
        __parent: *mut __split_buffer_Identifier_ptr_2308,
        __p: *mut *mut Identifier,
        __n: usize,
    ) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_Instruction_d9f4__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_Instruction_d9f4, __p: *mut Instruction, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_SourcePosition_145a__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_SourcePosition_145a, __p: *mut SourcePosition, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_TypeChecker_c211__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_TypeChecker_c211, __p: *mut TypeChecker, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_VisitResult_f7bc__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__parent: *mut __split_buffer_VisitResult_f7bc, __p: *mut VisitResult, __n: usize) -> Self {
        Self { __pos_: __p, __end_: __p.add(__n), __parent_: __parent }
    }
}

impl __split_buffer_d41d__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_465a::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_465a,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_const_Type_ptr_ef15__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_1c0f::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_1c0f,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_pointer_layout_d925::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_pointer_layout_d925,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Declaration_ptr_b1fd__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_caff::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_caff,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_9e25__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_1092::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_1092,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Field_3beb__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_d14c::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_d14c,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Identifier_ptr_2308__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_e357::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_e357,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_Instruction_d9f4__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_5ad0::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_5ad0,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_SourcePosition_145a__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_7ae8::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_7ae8,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_TypeChecker_c211__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_6238::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_6238,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_VisitResult_f7bc__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __split_buffer_size_layout_a00d::__set_sentinel(
            (*this).__parent_ as *mut __split_buffer_size_layout_a00d,
            (*this).__pos_,
        );
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    //  Default constructs __n objects starting at `end()`
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_const_Type_ptr_ef15__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_1c0f::end(this as *mut __split_buffer_size_layout_1c0f),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_const_Type_ptr::construct_const_Type_ptr_0(
                *__split_buffer_size_layout_1c0f::__get_allocator(this as *mut __split_buffer_size_layout_1c0f),
                __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(tx.__pos_),
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_fe586(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::__Cr_new___split_buffer_string_a8b6_ptr_string_ptr_usize_0debd(this, __split_buffer_size_layout_fe78::__Cr_end_7bf85(this as *mut __split_buffer_size_layout_fe78), __n);
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_6e5af(
                *__split_buffer_size_layout_fe78::__Cr___get_allocator_7a28c(
                    this as *mut __split_buffer_size_layout_fe78,
                ),
                __to_address_string(tx.__pos_),
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_9e25 {
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize) {
        let mut tx = __split_buffer_9e25__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_1092::end(this as *mut __split_buffer_size_layout_1092),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_DefinitionLocation::construct_DefinitionLocation_0(
                *__split_buffer_size_layout_1092::__get_allocator(this as *mut __split_buffer_size_layout_1092),
                __to_address_DefinitionLocation(tx.__pos_),
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_SourcePosition_145a {
    //  Copy constructs __n objects starting at `end()` from __x
    //  throws if construction throws
    //  Precondition:  __n > 0
    //  Precondition:  size() + __n <= capacity()
    //  Postcondition:  size() == old size() + __n
    //  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end(this: *mut Self, __n: usize, __x: *const SourcePosition) {
        let mut tx = __split_buffer_SourcePosition_145a__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_7ae8::end(this as *mut __split_buffer_size_layout_7ae8),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_SourcePosition::construct_SourcePosition_3380(
                *__split_buffer_size_layout_7ae8::__get_allocator(this as *mut __split_buffer_size_layout_7ae8),
                __to_address_SourcePosition(tx.__pos_),
                __x,
            );
            tx.__pos_ = tx.__pos_.add(1);
        }
    }
}

impl __split_buffer_d41d {
    #[inline]
    pub unsafe fn __construct_at_end_333a(
        this: *mut Self,
        __first: move_iterator_JsonObject_ptr_ptr,
        __last: move_iterator_JsonObject_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_JsonObject_ptr_ptr(
            this,
            __first,
            distance_move_iterator_JsonObject_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    #[inline]
    pub unsafe fn __construct_at_end_move_iterator_Type_ptr_ptr_0(
        this: *mut Self,
        __first: move_iterator_Type_ptr_ptr,
        __last: move_iterator_Type_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Type_ptr_ptr(
            this,
            __first,
            distance_move_iterator_Type_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_1432b(
        this: *mut Self,
        __first: move_iterator_string_ptr_ptr,
        __last: move_iterator_string_ptr_ptr,
    ) {
        Self::__Cr___construct_at_end_with_size_move_iterator_string_ptr_ptr_move_iterator_string_ptr_ptr_usize_796_f86b9(this, __first, distance_move_iterator_string_ptr_ptr(__first, __last) as usize);
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_move_iterator_string_ptr_0_move_iterator_string_ptr_move_iterator_string_p_93214(
        this: *mut Self,
        __first: move_iterator_string_ptr,
        __last: move_iterator_string_ptr,
    ) {
        Self::__Cr___construct_at_end_with_size_move_iterator_string_ptr_move_iterator_string_ptr_usize_796_6cc82(
            this,
            __first,
            distance_move_iterator_string_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn __construct_at_end_089c(
        this: *mut Self,
        __first: move_iterator_Block_ptr_ptr_ptr,
        __last: move_iterator_Block_ptr_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Block_ptr_ptr_ptr(
            this,
            __first,
            distance_move_iterator_Block_ptr_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_Identifier_ptr_2308 {
    #[inline]
    pub unsafe fn __construct_at_end_b50d(
        this: *mut Self,
        __first: move_iterator_Identifier_ptr_ptr,
        __last: move_iterator_Identifier_ptr_ptr,
    ) {
        Self::__construct_at_end_with_size_move_iterator_Identifier_ptr_ptr(
            this,
            __first,
            distance_move_iterator_Identifier_ptr_ptr(__first, __last) as usize,
        );
    }
}

impl __split_buffer_d41d {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_JsonObject_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_JsonObject_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_d41d__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_465a::end(this as *mut __split_buffer_size_layout_465a),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_const_JsonObject_ptr::construct_12bb(
                *__split_buffer_size_layout_465a::__get_allocator(this as *mut __split_buffer_size_layout_465a),
                __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(tx.__pos_),
                *move_iterator_JsonObject_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_JsonObject_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Type_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_Type_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_const_Type_ptr_ef15__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_1c0f::end(this as *mut __split_buffer_size_layout_1c0f),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_const_Type_ptr::construct_const_Type_ptr_const_Type_ptr_0(
                *__split_buffer_size_layout_1c0f::__get_allocator(this as *mut __split_buffer_size_layout_1c0f),
                __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(tx.__pos_),
                *move_iterator_Type_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Type_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_move_iterator_string_ptr_ptr_move_iterator_string_ptr_ptr_usize_796_f86b9(
        this: *mut Self,
        mut __first: move_iterator_string_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_ptr_3201__ConstructTransaction::__Cr_new___split_buffer_string_ptr_3201_ptr_string_ptr_p_c4274(this, __split_buffer_pointer_layout_1e63::__Cr_end_e8361(this as *mut __split_buffer_pointer_layout_1e63), __n);
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_0_allocator_string_ptr_ref_string_ptr_ptr_string__422ef(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(tx.__pos_), *move_iterator_string_ptr_ptr::__Cr_op_deref_const_ec6b3(&raw const __first));
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_string_ptr_ptr::__Cr_op_inc_b06c9(&raw mut __first);
        }
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_with_size_move_iterator_string_ptr_move_iterator_string_ptr_usize_796_6cc82(
        this: *mut Self,
        mut __first: move_iterator_string_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::__Cr_new___split_buffer_string_a8b6_ptr_string_ptr_usize_0debd(this, __split_buffer_size_layout_fe78::__Cr_end_7bf85(this as *mut __split_buffer_size_layout_fe78), __n);
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_fa6d3(*__split_buffer_size_layout_fe78::__Cr___get_allocator_7a28c(this as *mut __split_buffer_size_layout_fe78), __to_address_string(tx.__pos_), move_iterator_string_ptr::__Cr_op_deref_const_8297e(&raw const __first));
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_string_ptr::__Cr_op_inc_495b4(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_3341(
        this: *mut Self,
        mut __first: reverse_iterator___wrap_iter_string_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_string_a8b6__ConstructTransaction::__Cr_new___split_buffer_string_a8b6_ptr_string_ptr_usize_0debd(this, __split_buffer_size_layout_fe78::__Cr_end_7bf85(this as *mut __split_buffer_size_layout_fe78), __n);
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_8bd7b(*__split_buffer_size_layout_fe78::__Cr___get_allocator_7a28c(this as *mut __split_buffer_size_layout_fe78), __to_address_string(tx.__pos_), __first.__Cr_op_deref_const_c21f4());
            tx.__pos_ = tx.__pos_.add(1);
            reverse_iterator___wrap_iter_string_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Block_ptr_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_Block_ptr_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Block_ptr_ptr_7b24__ConstructTransaction::new(
            this,
            __split_buffer_pointer_layout_d925::end(this as *mut __split_buffer_pointer_layout_d925),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Block_ptr_ptr::construct_Block_ptr_ptr_Block_ptr_ptr_0(
                *__split_buffer_pointer_layout_d925::__get_allocator(this as *mut __split_buffer_pointer_layout_d925),
                __to_address_Block_ptr_ptr(tx.__pos_),
                *move_iterator_Block_ptr_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Block_ptr_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Declaration_ptr_b1fd {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Declaration_ptr_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_Declaration_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Declaration_ptr_b1fd__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_caff::end(this as *mut __split_buffer_size_layout_caff),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Declaration_ptr::construct_Declaration_ptr_2353(
                *__split_buffer_size_layout_caff::__get_allocator(this as *mut __split_buffer_size_layout_caff),
                __to_address_Declaration_ptr(tx.__pos_),
                *__first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_Declaration_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Field_3beb {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_const_Field_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_const_Field_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Field_3beb__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_d14c::end(this as *mut __split_buffer_size_layout_d14c),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Field::construct_Field_Field_ref_0(
                *__split_buffer_size_layout_d14c::__get_allocator(this as *mut __split_buffer_size_layout_d14c),
                __to_address_Field(tx.__pos_),
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_const_Field_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Identifier_ptr_2308 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_move_iterator_Identifier_ptr_ptr(
        this: *mut Self,
        mut __first: move_iterator_Identifier_ptr_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Identifier_ptr_2308__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_e357::end(this as *mut __split_buffer_size_layout_e357),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Identifier_ptr::construct_Identifier_ptr_Identifier_ptr_0(
                *__split_buffer_size_layout_e357::__get_allocator(this as *mut __split_buffer_size_layout_e357),
                __to_address_Identifier_ptr(tx.__pos_),
                *move_iterator_Identifier_ptr_ptr::op_deref(&raw const __first),
            );
            tx.__pos_ = tx.__pos_.add(1);
            move_iterator_Identifier_ptr_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_Instruction_d9f4 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_Instruction_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_Instruction_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_Instruction_d9f4__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_5ad0::end(this as *mut __split_buffer_size_layout_5ad0),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_Instruction::construct_Instruction_Instruction_ref_0(
                *__split_buffer_size_layout_5ad0::__get_allocator(this as *mut __split_buffer_size_layout_5ad0),
                __to_address_Instruction(tx.__pos_),
                __first.op_deref(),
            );
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_Instruction_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_TypeChecker_c211 {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_TypeChecker_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_TypeChecker_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_TypeChecker_c211__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_6238::end(this as *mut __split_buffer_size_layout_6238),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_TypeChecker::__Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_e0b3b(*__split_buffer_size_layout_6238::__get_allocator(this as *mut __split_buffer_size_layout_6238), __to_address_TypeChecker(tx.__pos_), __first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_TypeChecker_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_VisitResult_f7bc {
    #[inline]
    pub unsafe fn __construct_at_end_with_size___wrap_iter_VisitResult_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_VisitResult_ptr,
        __n: usize,
    ) {
        let mut tx = __split_buffer_VisitResult_f7bc__ConstructTransaction::new(
            this,
            __split_buffer_size_layout_a00d::end(this as *mut __split_buffer_size_layout_a00d),
            __n,
        );
        let ___tx = rt::guard(&raw mut tx);
        while tx.__pos_ != tx.__end_ {
            allocator_traits_allocator_VisitResult::__Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_0fe2a(*__split_buffer_size_layout_a00d::__get_allocator(this as *mut __split_buffer_size_layout_a00d), __to_address_VisitResult(tx.__pos_), __first.op_deref());
            tx.__pos_ = tx.__pos_.add(1);
            __wrap_iter_VisitResult_ptr::op_inc(&raw mut __first);
        }
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr___destruct_at_begin_string_ptr_ptr_true_type_6d933(
        this: *mut Self,
        __new_begin: *mut *mut string,
        p2: true_type,
    ) {
        __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_83188(
            this as *mut __split_buffer_pointer_layout_1e63,
            __new_begin,
            __split_buffer_pointer_layout_1e63::__Cr_end_e8361(this as *mut __split_buffer_pointer_layout_1e63),
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn __destruct_at_begin_true_type(this: *mut Self, __new_begin: *mut *mut *mut Block, p2: true_type) {
        __split_buffer_pointer_layout_d925::__set_valid_range_Block_ptr_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_d925,
            __new_begin,
            __split_buffer_pointer_layout_d925::end(this as *mut __split_buffer_pointer_layout_d925),
        );
    }
}

impl __split_buffer_d41d {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const JsonObject, p2: false_type) {
        let mut end = __split_buffer_size_layout_465a::end(this as *mut __split_buffer_size_layout_465a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_465a::__set_sentinel(this as *mut __split_buffer_size_layout_465a, end);
    }
}

impl __split_buffer_27db {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const AggregateType, p2: false_type) {
        let mut end = __split_buffer_size_layout_3733::end(this as *mut __split_buffer_size_layout_3733);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_3733::__set_sentinel(this as *mut __split_buffer_size_layout_3733, end);
    }
}

impl __split_buffer_b98a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut *const BuiltinPointerType,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_81de::end(this as *mut __split_buffer_size_layout_81de);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_81de::__set_sentinel(this as *mut __split_buffer_size_layout_81de, end);
    }
}

impl __split_buffer_f366 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const ClassType, p2: false_type) {
        let mut end = __split_buffer_size_layout_78c4::end(this as *mut __split_buffer_size_layout_78c4);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_78c4::__set_sentinel(this as *mut __split_buffer_size_layout_78c4, end);
    }
}

impl __split_buffer_8d80 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const ExternMacro, p2: false_type) {
        let mut end = __split_buffer_size_layout_269e::end(this as *mut __split_buffer_size_layout_269e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_269e::__set_sentinel(this as *mut __split_buffer_size_layout_269e, end);
    }
}

impl __split_buffer_const_Item_ptr_caea {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const Item, p2: false_type) {
        let mut end = __split_buffer_size_layout_84e5::end(this as *mut __split_buffer_size_layout_84e5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_84e5::__set_sentinel(this as *mut __split_buffer_size_layout_84e5, end);
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *const Type, p2: false_type) {
        let mut end = __split_buffer_size_layout_1c0f::end(this as *mut __split_buffer_size_layout_1c0f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_1c0f::__set_sentinel(this as *mut __split_buffer_size_layout_1c0f, end);
    }
}

impl __split_buffer_6307 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut optional_const_Type_ptr,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_3066::end(this as *mut __split_buffer_size_layout_3066);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_3066::__set_sentinel(this as *mut __split_buffer_size_layout_3066, end);
    }
}

impl __split_buffer_c98e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_string_JsonValue,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_2232::end(this as *mut __split_buffer_size_layout_2232);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_pair_string_JsonValue::destroy_pair_string_JsonValue_0(
                *__split_buffer_size_layout_2232::__get_allocator(this as *mut __split_buffer_size_layout_2232),
                __to_address_pair_string_JsonValue(end),
            );
        }
        __split_buffer_size_layout_2232::__set_sentinel(this as *mut __split_buffer_size_layout_2232, end);
    }
}

impl __split_buffer_50fb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_GenericCallable_ptr_string,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_5661::end(this as *mut __split_buffer_size_layout_5661);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_182f::destroy_b410(
                *__split_buffer_size_layout_5661::__get_allocator(this as *mut __split_buffer_size_layout_5661),
                __to_address_pair_GenericCallable_ptr_string(end),
            );
        }
        __split_buffer_size_layout_5661::__set_sentinel(this as *mut __split_buffer_size_layout_5661, end);
    }
}

impl __split_buffer_c685 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_SourcePosition_SourcePosition,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_47fb::end(this as *mut __split_buffer_size_layout_47fb);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_47fb::__set_sentinel(this as *mut __split_buffer_size_layout_47fb, end);
    }
}

impl __split_buffer_3112 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut pair_TorqueMacro_ptr_SourceId,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_bb55::end(this as *mut __split_buffer_size_layout_bb55);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_bb55::__set_sentinel(this as *mut __split_buffer_size_layout_bb55, end);
    }
}

impl __split_buffer_470d {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_InstanceTypeTree,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_6b53::end(this as *mut __split_buffer_size_layout_6b53);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_faab::destroy_unique_ptr_InstanceTypeTree_0(
                *__split_buffer_size_layout_6b53::__get_allocator(this as *mut __split_buffer_size_layout_6b53),
                __to_address_unique_ptr_InstanceTypeTree(end),
            );
        }
        __split_buffer_size_layout_6b53::__set_sentinel(this as *mut __split_buffer_size_layout_6b53, end);
    }
}

impl __split_buffer_78ca {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_AggregateType,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_84d2::end(this as *mut __split_buffer_size_layout_84d2);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_1fc9::destroy_unique_ptr_AggregateType_0(
                *__split_buffer_size_layout_84d2::__get_allocator(this as *mut __split_buffer_size_layout_84d2),
                __to_address_unique_ptr_AggregateType(end),
            );
        }
        __split_buffer_size_layout_84d2::__set_sentinel(this as *mut __split_buffer_size_layout_84d2, end);
    }
}

impl __split_buffer_8e8b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_AstNode, p2: false_type) {
        let mut end = __split_buffer_size_layout_d7f5::end(this as *mut __split_buffer_size_layout_d7f5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_AstNode::destroy_unique_ptr_AstNode_0(
                *__split_buffer_size_layout_d7f5::__get_allocator(this as *mut __split_buffer_size_layout_d7f5),
                __to_address_unique_ptr_AstNode(end),
            );
        }
        __split_buffer_size_layout_d7f5::__set_sentinel(this as *mut __split_buffer_size_layout_d7f5, end);
    }
}

impl __split_buffer_1500 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Binding_LocalLabel,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_0fa1::end(this as *mut __split_buffer_size_layout_0fa1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_65ad::destroy_unique_ptr_Binding_LocalLabel_0(
                *__split_buffer_size_layout_0fa1::__get_allocator(this as *mut __split_buffer_size_layout_0fa1),
                __to_address_unique_ptr_Binding_LocalLabel(end),
            );
        }
        __split_buffer_size_layout_0fa1::__set_sentinel(this as *mut __split_buffer_size_layout_0fa1, end);
    }
}

impl __split_buffer_e553 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Binding_LocalValue,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_e019::end(this as *mut __split_buffer_size_layout_e019);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_7751::destroy_unique_ptr_Binding_LocalValue_0(
                *__split_buffer_size_layout_e019::__get_allocator(this as *mut __split_buffer_size_layout_e019),
                __to_address_unique_ptr_Binding_LocalValue(end),
            );
        }
        __split_buffer_size_layout_e019::__set_sentinel(this as *mut __split_buffer_size_layout_e019, end);
    }
}

impl __split_buffer_85da {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_BitFieldStructType,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_a633::end(this as *mut __split_buffer_size_layout_a633);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_3b30::destroy_unique_ptr_BitFieldStructType_0(
                *__split_buffer_size_layout_a633::__get_allocator(this as *mut __split_buffer_size_layout_a633),
                __to_address_unique_ptr_BitFieldStructType(end),
            );
        }
        __split_buffer_size_layout_a633::__set_sentinel(this as *mut __split_buffer_size_layout_a633, end);
    }
}

impl __split_buffer_d972 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut unique_ptr_Declarable,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_c04d::end(this as *mut __split_buffer_size_layout_c04d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Declarable::destroy_unique_ptr_Declarable_0(
                *__split_buffer_size_layout_c04d::__get_allocator(this as *mut __split_buffer_size_layout_c04d),
                __to_address_unique_ptr_Declarable(end),
            );
        }
        __split_buffer_size_layout_c04d::__set_sentinel(this as *mut __split_buffer_size_layout_c04d, end);
    }
}

impl __split_buffer_7f59 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Namespace, p2: false_type) {
        let mut end = __split_buffer_size_layout_c008::end(this as *mut __split_buffer_size_layout_c008);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Namespace::destroy_unique_ptr_Namespace_0(
                *__split_buffer_size_layout_c008::__get_allocator(this as *mut __split_buffer_size_layout_c008),
                __to_address_unique_ptr_Namespace(end),
            );
        }
        __split_buffer_size_layout_c008::__set_sentinel(this as *mut __split_buffer_size_layout_c008, end);
    }
}

impl __split_buffer_unique_ptr_Rule_0b9b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Rule, p2: false_type) {
        let mut end = __split_buffer_size_layout_ac24::end(this as *mut __split_buffer_size_layout_ac24);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Rule::destroy_unique_ptr_Rule_0(
                *__split_buffer_size_layout_ac24::__get_allocator(this as *mut __split_buffer_size_layout_ac24),
                __to_address_unique_ptr_Rule(end),
            );
        }
        __split_buffer_size_layout_ac24::__set_sentinel(this as *mut __split_buffer_size_layout_ac24, end);
    }
}

impl __split_buffer_ebfd {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Symbol, p2: false_type) {
        let mut end = __split_buffer_size_layout_0e43::end(this as *mut __split_buffer_size_layout_0e43);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Symbol::destroy_unique_ptr_Symbol_0(
                *__split_buffer_size_layout_0e43::__get_allocator(this as *mut __split_buffer_size_layout_0e43),
                __to_address_unique_ptr_Symbol(end),
            );
        }
        __split_buffer_size_layout_0e43::__set_sentinel(this as *mut __split_buffer_size_layout_0e43, end);
    }
}

impl __split_buffer_unique_ptr_Type_f3a3 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut unique_ptr_Type, p2: false_type) {
        let mut end = __split_buffer_size_layout_cafb::end(this as *mut __split_buffer_size_layout_cafb);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_unique_ptr_Type::destroy_unique_ptr_Type_0(
                *__split_buffer_size_layout_cafb::__get_allocator(this as *mut __split_buffer_size_layout_cafb),
                __to_address_unique_ptr_Type(end),
            );
        }
        __split_buffer_size_layout_cafb::__set_sentinel(this as *mut __split_buffer_size_layout_cafb, end);
    }
}

impl __split_buffer_vector_string_4db7 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut vector_string, p2: false_type) {
        let mut end = __split_buffer_size_layout_b95a::end(this as *mut __split_buffer_size_layout_b95a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_vector_string::destroy_vector_string_0(
                *__split_buffer_size_layout_b95a::__get_allocator(this as *mut __split_buffer_size_layout_b95a),
                __to_address_vector_string(end),
            );
        }
        __split_buffer_size_layout_b95a::__set_sentinel(this as *mut __split_buffer_size_layout_b95a, end);
    }
}

impl __split_buffer_fbd9 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut vector_Declaration_ptr,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_93f9::end(this as *mut __split_buffer_size_layout_93f9);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_vector_Declaration_ptr::destroy_vector_Declaration_ptr_0(
                *__split_buffer_size_layout_93f9::__get_allocator(this as *mut __split_buffer_size_layout_93f9),
                __to_address_vector_Declaration_ptr(end),
            );
        }
        __split_buffer_size_layout_93f9::__set_sentinel(this as *mut __split_buffer_size_layout_93f9, end);
    }
}

impl __split_buffer_Annotation_5436 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Annotation, p2: false_type) {
        let mut end = __split_buffer_size_layout_3f83::end(this as *mut __split_buffer_size_layout_3f83);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Annotation::destroy_Annotation_0(
                *__split_buffer_size_layout_3f83::__get_allocator(this as *mut __split_buffer_size_layout_3f83),
                __to_address_Annotation(end),
            );
        }
        __split_buffer_size_layout_3f83::__set_sentinel(this as *mut __split_buffer_size_layout_3f83, end);
    }
}

impl __split_buffer_3559 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut *mut Binding_LocalLabel,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_eb8b::end(this as *mut __split_buffer_size_layout_eb8b);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_eb8b::__set_sentinel(this as *mut __split_buffer_size_layout_eb8b, end);
    }
}

impl __split_buffer_BitField_3401 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut BitField, p2: false_type) {
        let mut end = __split_buffer_size_layout_97b6::end(this as *mut __split_buffer_size_layout_97b6);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_BitField::destroy_BitField_0(
                *__split_buffer_size_layout_97b6::__get_allocator(this as *mut __split_buffer_size_layout_97b6),
                __to_address_BitField(end),
            );
        }
        __split_buffer_size_layout_97b6::__set_sentinel(this as *mut __split_buffer_size_layout_97b6, end);
    }
}

impl __split_buffer_f4a4 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut BitFieldDeclaration, p2: false_type) {
        let mut end = __split_buffer_size_layout_de63::end(this as *mut __split_buffer_size_layout_de63);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_de63::__set_sentinel(this as *mut __split_buffer_size_layout_de63, end);
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut *mut Block, p2: false_type) {
        let mut end = __split_buffer_pointer_layout_d925::end(this as *mut __split_buffer_pointer_layout_d925);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_pointer_layout_d925::__set_sentinel(this as *mut __split_buffer_pointer_layout_d925, end);
    }
}

impl __split_buffer_Block_ptr_8f05 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Block, p2: false_type) {
        let mut end = __split_buffer_size_layout_6196::end(this as *mut __split_buffer_size_layout_6196);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_6196::__set_sentinel(this as *mut __split_buffer_size_layout_6196, end);
    }
}

impl __split_buffer_Builtin_ptr_f921 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Builtin, p2: false_type) {
        let mut end = __split_buffer_size_layout_3a46::end(this as *mut __split_buffer_size_layout_3a46);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_3a46::__set_sentinel(this as *mut __split_buffer_size_layout_3a46, end);
    }
}

impl __split_buffer_7504 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut ClassFieldExpression, p2: false_type) {
        let mut end = __split_buffer_size_layout_1150::end(this as *mut __split_buffer_size_layout_1150);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_ClassFieldExpression::destroy_ClassFieldExpression_0(
                *__split_buffer_size_layout_1150::__get_allocator(this as *mut __split_buffer_size_layout_1150),
                __to_address_ClassFieldExpression(end),
            );
        }
        __split_buffer_size_layout_1150::__set_sentinel(this as *mut __split_buffer_size_layout_1150, end);
    }
}

impl __split_buffer_02ac {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut ConditionalAnnotation,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_5929::end(this as *mut __split_buffer_size_layout_5929);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_ConditionalAnnotation::destroy_ConditionalAnnotation_0(
                *__split_buffer_size_layout_5929::__get_allocator(this as *mut __split_buffer_size_layout_5929),
                __to_address_ConditionalAnnotation(end),
            );
        }
        __split_buffer_size_layout_5929::__set_sentinel(this as *mut __split_buffer_size_layout_5929, end);
    }
}

impl __split_buffer_Declarable_ptr_3431 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Declarable, p2: false_type) {
        let mut end = __split_buffer_size_layout_39ae::end(this as *mut __split_buffer_size_layout_39ae);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_39ae::__set_sentinel(this as *mut __split_buffer_size_layout_39ae, end);
    }
}

impl __split_buffer_Declaration_ptr_b1fd {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Declaration, p2: false_type) {
        let mut end = __split_buffer_size_layout_caff::end(this as *mut __split_buffer_size_layout_caff);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_caff::__set_sentinel(this as *mut __split_buffer_size_layout_caff, end);
    }
}

impl __split_buffer_9e25 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut DefinitionLocation, p2: false_type) {
        let mut end = __split_buffer_size_layout_1092::end(this as *mut __split_buffer_size_layout_1092);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_1092::__set_sentinel(this as *mut __split_buffer_size_layout_1092, end);
    }
}

impl __split_buffer_EnumDescription_4f31 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut EnumDescription, p2: false_type) {
        let mut end = __split_buffer_size_layout_05c1::end(this as *mut __split_buffer_size_layout_05c1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_EnumDescription::destroy_EnumDescription_0(
                *__split_buffer_size_layout_05c1::__get_allocator(this as *mut __split_buffer_size_layout_05c1),
                __to_address_EnumDescription(end),
            );
        }
        __split_buffer_size_layout_05c1::__set_sentinel(this as *mut __split_buffer_size_layout_05c1, end);
    }
}

impl __split_buffer_Entry_fb97 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut EnumDescription_Entry,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_662f::end(this as *mut __split_buffer_size_layout_662f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Entry::destroy_Entry_0(
                *__split_buffer_size_layout_662f::__get_allocator(this as *mut __split_buffer_size_layout_662f),
                __to_address_Entry(end),
            );
        }
        __split_buffer_size_layout_662f::__set_sentinel(this as *mut __split_buffer_size_layout_662f, end);
    }
}

impl __split_buffer_EnumEntry_2e1e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut EnumEntry, p2: false_type) {
        let mut end = __split_buffer_size_layout_56bd::end(this as *mut __split_buffer_size_layout_56bd);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_EnumEntry::destroy_EnumEntry_0(
                *__split_buffer_size_layout_56bd::__get_allocator(this as *mut __split_buffer_size_layout_56bd),
                __to_address_EnumEntry(end),
            );
        }
        __split_buffer_size_layout_56bd::__set_sentinel(this as *mut __split_buffer_size_layout_56bd, end);
    }
}

impl __split_buffer_Expression_ptr_a4b1 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Expression, p2: false_type) {
        let mut end = __split_buffer_size_layout_f717::end(this as *mut __split_buffer_size_layout_f717);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_f717::__set_sentinel(this as *mut __split_buffer_size_layout_f717, end);
    }
}

impl __split_buffer_Field_3beb {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Field, p2: false_type) {
        let mut end = __split_buffer_size_layout_d14c::end(this as *mut __split_buffer_size_layout_d14c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Field::destroy_Field_0(
                *__split_buffer_size_layout_d14c::__get_allocator(this as *mut __split_buffer_size_layout_d14c),
                __to_address_Field(end),
            );
        }
        __split_buffer_size_layout_d14c::__set_sentinel(this as *mut __split_buffer_size_layout_d14c, end);
    }
}

impl __split_buffer_b0dd {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut GenericCallable, p2: false_type) {
        let mut end = __split_buffer_size_layout_5860::end(this as *mut __split_buffer_size_layout_5860);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_5860::__set_sentinel(this as *mut __split_buffer_size_layout_5860, end);
    }
}

impl __split_buffer_GenericParameter_8df6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut GenericParameter, p2: false_type) {
        let mut end = __split_buffer_size_layout_726a::end(this as *mut __split_buffer_size_layout_726a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_726a::__set_sentinel(this as *mut __split_buffer_size_layout_726a, end);
    }
}

impl __split_buffer_GenericType_ptr_136b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut GenericType, p2: false_type) {
        let mut end = __split_buffer_size_layout_0eff::end(this as *mut __split_buffer_size_layout_0eff);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_0eff::__set_sentinel(this as *mut __split_buffer_size_layout_0eff, end);
    }
}

impl __split_buffer_cdc8 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut GlobalContext_KytheInlineMetadata,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_0254::end(this as *mut __split_buffer_size_layout_0254);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_KytheInlineMetadata::destroy_KytheInlineMetadata_0(
                *__split_buffer_size_layout_0254::__get_allocator(this as *mut __split_buffer_size_layout_0254),
                __to_address_KytheInlineMetadata(end),
            );
        }
        __split_buffer_size_layout_0254::__set_sentinel(this as *mut __split_buffer_size_layout_0254, end);
    }
}

impl __split_buffer_Identifier_ptr_2308 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Identifier, p2: false_type) {
        let mut end = __split_buffer_size_layout_e357::end(this as *mut __split_buffer_size_layout_e357);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_e357::__set_sentinel(this as *mut __split_buffer_size_layout_e357, end);
    }
}

impl __split_buffer_Instruction_d9f4 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Instruction, p2: false_type) {
        let mut end = __split_buffer_size_layout_5ad0::end(this as *mut __split_buffer_size_layout_5ad0);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Instruction::destroy_Instruction_0(
                *__split_buffer_size_layout_5ad0::__get_allocator(this as *mut __split_buffer_size_layout_5ad0),
                __to_address_Instruction(end),
            );
        }
        __split_buffer_size_layout_5ad0::__set_sentinel(this as *mut __split_buffer_size_layout_5ad0, end);
    }
}

impl __split_buffer_Item_f332 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Item, p2: false_type) {
        let mut end = __split_buffer_size_layout_76cd::end(this as *mut __split_buffer_size_layout_76cd);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_76cd::__set_sentinel(this as *mut __split_buffer_size_layout_76cd, end);
    }
}

impl __split_buffer_LabelAndTypes_4671 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut LabelAndTypes, p2: false_type) {
        let mut end = __split_buffer_size_layout_7aaa::end(this as *mut __split_buffer_size_layout_7aaa);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_LabelAndTypes::destroy_LabelAndTypes_0(
                *__split_buffer_size_layout_7aaa::__get_allocator(this as *mut __split_buffer_size_layout_7aaa),
                __to_address_LabelAndTypes(end),
            );
        }
        __split_buffer_size_layout_7aaa::__set_sentinel(this as *mut __split_buffer_size_layout_7aaa, end);
    }
}

impl __split_buffer_LabelDeclaration_a540 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut LabelDeclaration, p2: false_type) {
        let mut end = __split_buffer_size_layout_2ffe::end(this as *mut __split_buffer_size_layout_2ffe);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_LabelDeclaration::destroy_LabelDeclaration_0(
                *__split_buffer_size_layout_2ffe::__get_allocator(this as *mut __split_buffer_size_layout_2ffe),
                __to_address_LabelDeclaration(end),
            );
        }
        __split_buffer_size_layout_2ffe::__set_sentinel(this as *mut __split_buffer_size_layout_2ffe, end);
    }
}

impl __split_buffer_Macro_ptr_5070 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Macro, p2: false_type) {
        let mut end = __split_buffer_size_layout_39a3::end(this as *mut __split_buffer_size_layout_39a3);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_39a3::__set_sentinel(this as *mut __split_buffer_size_layout_39a3, end);
    }
}

impl __split_buffer_MatchedInput_27e1 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut MatchedInput, p2: false_type) {
        let mut end = __split_buffer_size_layout_794c::end(this as *mut __split_buffer_size_layout_794c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_794c::__set_sentinel(this as *mut __split_buffer_size_layout_794c, end);
    }
}

impl __split_buffer_Method_ptr_7350 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Method, p2: false_type) {
        let mut end = __split_buffer_size_layout_c292::end(this as *mut __split_buffer_size_layout_c292);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_c292::__set_sentinel(this as *mut __split_buffer_size_layout_c292, end);
    }
}

impl __split_buffer_cc5b {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut NameAndExpression, p2: false_type) {
        let mut end = __split_buffer_size_layout_776f::end(this as *mut __split_buffer_size_layout_776f);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_776f::__set_sentinel(this as *mut __split_buffer_size_layout_776f, end);
    }
}

impl __split_buffer_c51d {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut NameAndTypeExpression,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_5e94::end(this as *mut __split_buffer_size_layout_5e94);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_5e94::__set_sentinel(this as *mut __split_buffer_size_layout_5e94, end);
    }
}

impl __split_buffer_Namespace_ptr_85ed {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Namespace, p2: false_type) {
        let mut end = __split_buffer_size_layout_8e14::end(this as *mut __split_buffer_size_layout_8e14);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_8e14::__set_sentinel(this as *mut __split_buffer_size_layout_8e14, end);
    }
}

impl __split_buffer_ObjectSlotKind_dde7 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut ObjectSlotKind, p2: false_type) {
        let mut end = __split_buffer_size_layout_e353::end(this as *mut __split_buffer_size_layout_e353);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_e353::__set_sentinel(this as *mut __split_buffer_size_layout_e353, end);
    }
}

impl __split_buffer_ParseResult_637d {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut ParseResult, p2: false_type) {
        let mut end = __split_buffer_size_layout_7fc1::end(this as *mut __split_buffer_size_layout_7fc1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_ParseResult::destroy_ParseResult_0(
                *__split_buffer_size_layout_7fc1::__get_allocator(this as *mut __split_buffer_size_layout_7fc1),
                __to_address_ParseResult(end),
            );
        }
        __split_buffer_size_layout_7fc1::__set_sentinel(this as *mut __split_buffer_size_layout_7fc1, end);
    }
}

impl __split_buffer_9f83 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut RuntimeFunction, p2: false_type) {
        let mut end = __split_buffer_size_layout_f30a::end(this as *mut __split_buffer_size_layout_f30a);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_f30a::__set_sentinel(this as *mut __split_buffer_size_layout_f30a, end);
    }
}

impl __split_buffer_Signature_f588 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Signature, p2: false_type) {
        let mut end = __split_buffer_size_layout_5f2e::end(this as *mut __split_buffer_size_layout_5f2e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Signature::destroy_Signature_0(
                *__split_buffer_size_layout_5f2e::__get_allocator(this as *mut __split_buffer_size_layout_5f2e),
                __to_address_Signature(end),
            );
        }
        __split_buffer_size_layout_5f2e::__set_sentinel(this as *mut __split_buffer_size_layout_5f2e, end);
    }
}

impl __split_buffer_SourceId_3837 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut SourceId, p2: false_type) {
        let mut end = __split_buffer_size_layout_b18e::end(this as *mut __split_buffer_size_layout_b18e);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_b18e::__set_sentinel(this as *mut __split_buffer_size_layout_b18e, end);
    }
}

impl __split_buffer_SourcePosition_145a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut SourcePosition, p2: false_type) {
        let mut end = __split_buffer_size_layout_7ae8::end(this as *mut __split_buffer_size_layout_7ae8);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_7ae8::__set_sentinel(this as *mut __split_buffer_size_layout_7ae8, end);
    }
}

impl __split_buffer_Statement_ptr_c2fa {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Statement, p2: false_type) {
        let mut end = __split_buffer_size_layout_6971::end(this as *mut __split_buffer_size_layout_6971);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_6971::__set_sentinel(this as *mut __split_buffer_size_layout_6971, end);
    }
}

impl __split_buffer_bcac {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(
        this: *mut Self,
        __new_last: *mut StructFieldExpression,
        p2: false_type,
    ) {
        let mut end = __split_buffer_size_layout_ec21::end(this as *mut __split_buffer_size_layout_ec21);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_ec21::__set_sentinel(this as *mut __split_buffer_size_layout_ec21, end);
    }
}

impl __split_buffer_Symbol_ptr_6ea3 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Symbol, p2: false_type) {
        let mut end = __split_buffer_size_layout_b8d1::end(this as *mut __split_buffer_size_layout_b8d1);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_b8d1::__set_sentinel(this as *mut __split_buffer_size_layout_b8d1, end);
    }
}

impl __split_buffer_TorqueMessage_2cca {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut TorqueMessage, p2: false_type) {
        let mut end = __split_buffer_size_layout_b980::end(this as *mut __split_buffer_size_layout_b980);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_TorqueMessage::__Cr_destroy_TorqueMessage_0_allocator_TorqueMessage_ref_TorqueMessage_ptr_3_a48e4(*__split_buffer_size_layout_b980::__get_allocator(this as *mut __split_buffer_size_layout_b980), __to_address_TorqueMessage(end));
        }
        __split_buffer_size_layout_b980::__set_sentinel(this as *mut __split_buffer_size_layout_b980, end);
    }
}

impl __split_buffer_TryHandler_ptr_aa26 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut TryHandler, p2: false_type) {
        let mut end = __split_buffer_size_layout_7b2c::end(this as *mut __split_buffer_size_layout_7b2c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_7b2c::__set_sentinel(this as *mut __split_buffer_size_layout_7b2c, end);
    }
}

impl __split_buffer_TypeAlias_ptr_2a6e {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut TypeAlias, p2: false_type) {
        let mut end = __split_buffer_size_layout_9b46::end(this as *mut __split_buffer_size_layout_9b46);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_9b46::__set_sentinel(this as *mut __split_buffer_size_layout_9b46, end);
    }
}

impl __split_buffer_TypeChecker_c211 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut TypeChecker, p2: false_type) {
        let mut end = __split_buffer_size_layout_6238::end(this as *mut __split_buffer_size_layout_6238);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_TypeChecker::destroy_TypeChecker_0(
                *__split_buffer_size_layout_6238::__get_allocator(this as *mut __split_buffer_size_layout_6238),
                __to_address_TypeChecker(end),
            );
        }
        __split_buffer_size_layout_6238::__set_sentinel(this as *mut __split_buffer_size_layout_6238, end);
    }
}

impl __split_buffer_TypeConstraint_c88a {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut TypeConstraint, p2: false_type) {
        let mut end = __split_buffer_size_layout_9fdb::end(this as *mut __split_buffer_size_layout_9fdb);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_9fdb::__set_sentinel(this as *mut __split_buffer_size_layout_9fdb, end);
    }
}

impl __split_buffer_90b6 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut TypeExpression, p2: false_type) {
        let mut end = __split_buffer_size_layout_839c::end(this as *mut __split_buffer_size_layout_839c);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_839c::__set_sentinel(this as *mut __split_buffer_size_layout_839c, end);
    }
}

impl __split_buffer_TypeswitchCase_dc56 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut TypeswitchCase, p2: false_type) {
        let mut end = __split_buffer_size_layout_3087::end(this as *mut __split_buffer_size_layout_3087);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_3087::__set_sentinel(this as *mut __split_buffer_size_layout_3087, end);
    }
}

impl __split_buffer_Value_ptr_3d50 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut *mut Value, p2: false_type) {
        let mut end = __split_buffer_size_layout_c901::end(this as *mut __split_buffer_size_layout_c901);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        end = __new_last;
        __split_buffer_size_layout_c901::__set_sentinel(this as *mut __split_buffer_size_layout_c901, end);
    }
}

impl __split_buffer_VisitResult_f7bc {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut VisitResult, p2: false_type) {
        let mut end = __split_buffer_size_layout_a00d::end(this as *mut __split_buffer_size_layout_a00d);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_VisitResult::destroy_VisitResult_0(
                *__split_buffer_size_layout_a00d::__get_allocator(this as *mut __split_buffer_size_layout_a00d),
                __to_address_VisitResult(end),
            );
        }
        __split_buffer_size_layout_a00d::__set_sentinel(this as *mut __split_buffer_size_layout_a00d, end);
    }
}

impl __split_buffer_Parameter_b8e8 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut Function_Parameter, p2: false_type) {
        let mut end = __split_buffer_size_layout_ce14::end(this as *mut __split_buffer_size_layout_ce14);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_Parameter::destroy_Parameter_0(
                *__split_buffer_size_layout_ce14::__get_allocator(this as *mut __split_buffer_size_layout_ce14),
                __to_address_Parameter(end),
            );
        }
        __split_buffer_size_layout_ce14::__set_sentinel(this as *mut __split_buffer_size_layout_ce14, end);
    }
}

impl __split_buffer_JsonValue_5bd3 {
    #[inline]
    pub unsafe fn __destruct_at_end_false_type(this: *mut Self, __new_last: *mut JsonValue, p2: false_type) {
        let mut end = __split_buffer_size_layout_f3d5::end(this as *mut __split_buffer_size_layout_f3d5);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits_allocator_JsonValue::destroy_JsonValue_0(
                *__split_buffer_size_layout_f3d5::__get_allocator(this as *mut __split_buffer_size_layout_f3d5),
                __to_address_JsonValue(end),
            );
        }
        __split_buffer_size_layout_f3d5::__set_sentinel(this as *mut __split_buffer_size_layout_f3d5, end);
    }
}

impl __split_buffer_d41d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_JsonObject_ptr) {
        *(this as *mut __split_buffer_size_layout_465a) = __split_buffer_size_layout_465a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_3dcb(
                __split_buffer_size_layout_465a::__get_allocator(this as *mut __split_buffer_size_layout_465a),
                __cap,
            );
            __split_buffer_size_layout_465a::__set_data(this as *mut __split_buffer_size_layout_465a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const JsonObject =
            __split_buffer_size_layout_465a::__front_cap(this as *mut __split_buffer_size_layout_465a).add(__start);
        __split_buffer_size_layout_465a::__set_valid_range(this as *mut __split_buffer_size_layout_465a, begin, begin);
        __split_buffer_size_layout_465a::__set_capacity(this as *mut __split_buffer_size_layout_465a, __cap);
    }
}

impl __split_buffer_27db {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_AggregateType_ptr) {
        *(this as *mut __split_buffer_size_layout_3733) = __split_buffer_size_layout_3733::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_d2e4(
                __split_buffer_size_layout_3733::__get_allocator(this as *mut __split_buffer_size_layout_3733),
                __cap,
            );
            __split_buffer_size_layout_3733::__set_data(this as *mut __split_buffer_size_layout_3733, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const AggregateType =
            __split_buffer_size_layout_3733::__front_cap(this as *mut __split_buffer_size_layout_3733).add(__start);
        __split_buffer_size_layout_3733::__set_valid_range(this as *mut __split_buffer_size_layout_3733, begin, begin);
        __split_buffer_size_layout_3733::__set_capacity(this as *mut __split_buffer_size_layout_3733, __cap);
    }
}

impl __split_buffer_b98a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_BuiltinPointerType_ptr) {
        *(this as *mut __split_buffer_size_layout_81de) = __split_buffer_size_layout_81de::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c33b(
                __split_buffer_size_layout_81de::__get_allocator(this as *mut __split_buffer_size_layout_81de),
                __cap,
            );
            __split_buffer_size_layout_81de::__set_data(this as *mut __split_buffer_size_layout_81de, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const BuiltinPointerType =
            __split_buffer_size_layout_81de::__front_cap(this as *mut __split_buffer_size_layout_81de).add(__start);
        __split_buffer_size_layout_81de::__set_valid_range(this as *mut __split_buffer_size_layout_81de, begin, begin);
        __split_buffer_size_layout_81de::__set_capacity(this as *mut __split_buffer_size_layout_81de, __cap);
    }
}

impl __split_buffer_f366 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_ClassType_ptr) {
        *(this as *mut __split_buffer_size_layout_78c4) = __split_buffer_size_layout_78c4::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_da13(
                __split_buffer_size_layout_78c4::__get_allocator(this as *mut __split_buffer_size_layout_78c4),
                __cap,
            );
            __split_buffer_size_layout_78c4::__set_data(this as *mut __split_buffer_size_layout_78c4, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const ClassType =
            __split_buffer_size_layout_78c4::__front_cap(this as *mut __split_buffer_size_layout_78c4).add(__start);
        __split_buffer_size_layout_78c4::__set_valid_range(this as *mut __split_buffer_size_layout_78c4, begin, begin);
        __split_buffer_size_layout_78c4::__set_capacity(this as *mut __split_buffer_size_layout_78c4, __cap);
    }
}

impl __split_buffer_8d80 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_ExternMacro_ptr) {
        *(this as *mut __split_buffer_size_layout_269e) = __split_buffer_size_layout_269e::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_a9b0(
                __split_buffer_size_layout_269e::__get_allocator(this as *mut __split_buffer_size_layout_269e),
                __cap,
            );
            __split_buffer_size_layout_269e::__set_data(this as *mut __split_buffer_size_layout_269e, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const ExternMacro =
            __split_buffer_size_layout_269e::__front_cap(this as *mut __split_buffer_size_layout_269e).add(__start);
        __split_buffer_size_layout_269e::__set_valid_range(this as *mut __split_buffer_size_layout_269e, begin, begin);
        __split_buffer_size_layout_269e::__set_capacity(this as *mut __split_buffer_size_layout_269e, __cap);
    }
}

impl __split_buffer_const_Item_ptr_caea {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_Item_ptr) {
        *(this as *mut __split_buffer_size_layout_84e5) = __split_buffer_size_layout_84e5::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7885(
                __split_buffer_size_layout_84e5::__get_allocator(this as *mut __split_buffer_size_layout_84e5),
                __cap,
            );
            __split_buffer_size_layout_84e5::__set_data(this as *mut __split_buffer_size_layout_84e5, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const Item =
            __split_buffer_size_layout_84e5::__front_cap(this as *mut __split_buffer_size_layout_84e5).add(__start);
        __split_buffer_size_layout_84e5::__set_valid_range(this as *mut __split_buffer_size_layout_84e5, begin, begin);
        __split_buffer_size_layout_84e5::__set_capacity(this as *mut __split_buffer_size_layout_84e5, __cap);
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_const_Type_ptr) {
        *(this as *mut __split_buffer_size_layout_1c0f) = __split_buffer_size_layout_1c0f::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_db4b(
                __split_buffer_size_layout_1c0f::__get_allocator(this as *mut __split_buffer_size_layout_1c0f),
                __cap,
            );
            __split_buffer_size_layout_1c0f::__set_data(this as *mut __split_buffer_size_layout_1c0f, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *const Type =
            __split_buffer_size_layout_1c0f::__front_cap(this as *mut __split_buffer_size_layout_1c0f).add(__start);
        __split_buffer_size_layout_1c0f::__set_valid_range(this as *mut __split_buffer_size_layout_1c0f, begin, begin);
        __split_buffer_size_layout_1c0f::__set_capacity(this as *mut __split_buffer_size_layout_1c0f, __cap);
    }
}

impl __split_buffer_6307 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_optional_const_Type_ptr) {
        *(this as *mut __split_buffer_size_layout_3066) = __split_buffer_size_layout_3066::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_13f7(
                __split_buffer_size_layout_3066::__get_allocator(this as *mut __split_buffer_size_layout_3066),
                __cap,
            );
            __split_buffer_size_layout_3066::__set_data(this as *mut __split_buffer_size_layout_3066, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut optional_const_Type_ptr =
            __split_buffer_size_layout_3066::__front_cap(this as *mut __split_buffer_size_layout_3066).add(__start);
        __split_buffer_size_layout_3066::__set_valid_range(this as *mut __split_buffer_size_layout_3066, begin, begin);
        __split_buffer_size_layout_3066::__set_capacity(this as *mut __split_buffer_size_layout_3066, __cap);
    }
}

impl __split_buffer_511f {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_allocator_pair_string_string_ref_5842d(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_pair_string_string,
    ) {
        *(this as *mut __split_buffer_size_layout_a64d) =
            __split_buffer_size_layout_a64d::__Cr_new_allocator_pair_string_string_ref_85ae6(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_427f(
                __split_buffer_size_layout_a64d::__Cr___get_allocator_e1a21(
                    this as *mut __split_buffer_size_layout_a64d,
                ),
                __cap,
            );
            __split_buffer_size_layout_a64d::__Cr___set_data_pair_string_string_ptr_89e5a(
                this as *mut __split_buffer_size_layout_a64d,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut pair_string_string =
            __split_buffer_size_layout_a64d::__Cr___front_cap_0a6c2(this as *mut __split_buffer_size_layout_a64d)
                .add(__start);
        __split_buffer_size_layout_a64d::__Cr___set_valid_range_pair_string_string_ptr_pair_string_string_ptr_52437(
            this as *mut __split_buffer_size_layout_a64d,
            begin,
            begin,
        );
        __split_buffer_size_layout_a64d::__Cr___set_capacity_usize_1bf33(
            this as *mut __split_buffer_size_layout_a64d,
            __cap,
        );
    }
}

impl __split_buffer_c98e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_pair_string_JsonValue) {
        *(this as *mut __split_buffer_size_layout_2232) = __split_buffer_size_layout_2232::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e7c6(
                __split_buffer_size_layout_2232::__get_allocator(this as *mut __split_buffer_size_layout_2232),
                __cap,
            );
            __split_buffer_size_layout_2232::__set_data(this as *mut __split_buffer_size_layout_2232, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_string_JsonValue =
            __split_buffer_size_layout_2232::__front_cap(this as *mut __split_buffer_size_layout_2232).add(__start);
        __split_buffer_size_layout_2232::__set_valid_range(this as *mut __split_buffer_size_layout_2232, begin, begin);
        __split_buffer_size_layout_2232::__set_capacity(this as *mut __split_buffer_size_layout_2232, __cap);
    }
}

impl __split_buffer_50fb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_pair_GenericCallable_ptr_string,
    ) {
        *(this as *mut __split_buffer_size_layout_5661) = __split_buffer_size_layout_5661::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_58e2(
                __split_buffer_size_layout_5661::__get_allocator(this as *mut __split_buffer_size_layout_5661),
                __cap,
            );
            __split_buffer_size_layout_5661::__set_data(this as *mut __split_buffer_size_layout_5661, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_GenericCallable_ptr_string =
            __split_buffer_size_layout_5661::__front_cap(this as *mut __split_buffer_size_layout_5661).add(__start);
        __split_buffer_size_layout_5661::__set_valid_range(this as *mut __split_buffer_size_layout_5661, begin, begin);
        __split_buffer_size_layout_5661::__set_capacity(this as *mut __split_buffer_size_layout_5661, __cap);
    }
}

impl __split_buffer_c685 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_6962) {
        *(this as *mut __split_buffer_size_layout_47fb) = __split_buffer_size_layout_47fb::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1ab9(
                __split_buffer_size_layout_47fb::__get_allocator(this as *mut __split_buffer_size_layout_47fb),
                __cap,
            );
            __split_buffer_size_layout_47fb::__set_data(this as *mut __split_buffer_size_layout_47fb, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_SourcePosition_SourcePosition =
            __split_buffer_size_layout_47fb::__front_cap(this as *mut __split_buffer_size_layout_47fb).add(__start);
        __split_buffer_size_layout_47fb::__set_valid_range(this as *mut __split_buffer_size_layout_47fb, begin, begin);
        __split_buffer_size_layout_47fb::__set_capacity(this as *mut __split_buffer_size_layout_47fb, __cap);
    }
}

impl __split_buffer_3112 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_pair_TorqueMacro_ptr_SourceId,
    ) {
        *(this as *mut __split_buffer_size_layout_bb55) = __split_buffer_size_layout_bb55::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b9df(
                __split_buffer_size_layout_bb55::__get_allocator(this as *mut __split_buffer_size_layout_bb55),
                __cap,
            );
            __split_buffer_size_layout_bb55::__set_data(this as *mut __split_buffer_size_layout_bb55, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut pair_TorqueMacro_ptr_SourceId =
            __split_buffer_size_layout_bb55::__front_cap(this as *mut __split_buffer_size_layout_bb55).add(__start);
        __split_buffer_size_layout_bb55::__set_valid_range(this as *mut __split_buffer_size_layout_bb55, begin, begin);
        __split_buffer_size_layout_bb55::__set_capacity(this as *mut __split_buffer_size_layout_bb55, __cap);
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_allocator_string_ptr_ref_7db5b(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_string_ptr,
    ) {
        *(this as *mut __split_buffer_pointer_layout_1e63) =
            __split_buffer_pointer_layout_1e63::__Cr_new_allocator_string_ptr_ref_51928(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e182(
                __split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(
                    this as *mut __split_buffer_pointer_layout_1e63,
                ),
                __cap,
            );
            __split_buffer_pointer_layout_1e63::__Cr___set_data_string_ptr_ptr_16129(
                this as *mut __split_buffer_pointer_layout_1e63,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut string =
            __split_buffer_pointer_layout_1e63::__Cr___front_cap_9cbf0(this as *mut __split_buffer_pointer_layout_1e63)
                .add(__start);
        __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_83188(
            this as *mut __split_buffer_pointer_layout_1e63,
            begin,
            begin,
        );
        __split_buffer_pointer_layout_1e63::__Cr___set_capacity_usize_f52f7(
            this as *mut __split_buffer_pointer_layout_1e63,
            __cap,
        );
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_allocator_string_ref_4f531(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_string,
    ) {
        *(this as *mut __split_buffer_size_layout_fe78) =
            __split_buffer_size_layout_fe78::__Cr_new_allocator_string_ref_f9055(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_string_bb20(
                __split_buffer_size_layout_fe78::__Cr___get_allocator_7a28c(
                    this as *mut __split_buffer_size_layout_fe78,
                ),
                __cap,
            );
            __split_buffer_size_layout_fe78::__Cr___set_data_string_ptr_2dc96(
                this as *mut __split_buffer_size_layout_fe78,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut string =
            __split_buffer_size_layout_fe78::__Cr___front_cap_b38a6(this as *mut __split_buffer_size_layout_fe78)
                .add(__start);
        __split_buffer_size_layout_fe78::__Cr___set_valid_range_string_ptr_string_ptr_8c5b7(
            this as *mut __split_buffer_size_layout_fe78,
            begin,
            begin,
        );
        __split_buffer_size_layout_fe78::__Cr___set_capacity_usize_becba(
            this as *mut __split_buffer_size_layout_fe78,
            __cap,
        );
    }
}

impl __split_buffer_470d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_InstanceTypeTree) {
        *(this as *mut __split_buffer_size_layout_6b53) = __split_buffer_size_layout_6b53::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e70f(
                __split_buffer_size_layout_6b53::__get_allocator(this as *mut __split_buffer_size_layout_6b53),
                __cap,
            );
            __split_buffer_size_layout_6b53::__set_data(this as *mut __split_buffer_size_layout_6b53, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_InstanceTypeTree =
            __split_buffer_size_layout_6b53::__front_cap(this as *mut __split_buffer_size_layout_6b53).add(__start);
        __split_buffer_size_layout_6b53::__set_valid_range(this as *mut __split_buffer_size_layout_6b53, begin, begin);
        __split_buffer_size_layout_6b53::__set_capacity(this as *mut __split_buffer_size_layout_6b53, __cap);
    }
}

impl __split_buffer_78ca {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_AggregateType) {
        *(this as *mut __split_buffer_size_layout_84d2) = __split_buffer_size_layout_84d2::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_6440(
                __split_buffer_size_layout_84d2::__get_allocator(this as *mut __split_buffer_size_layout_84d2),
                __cap,
            );
            __split_buffer_size_layout_84d2::__set_data(this as *mut __split_buffer_size_layout_84d2, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_AggregateType =
            __split_buffer_size_layout_84d2::__front_cap(this as *mut __split_buffer_size_layout_84d2).add(__start);
        __split_buffer_size_layout_84d2::__set_valid_range(this as *mut __split_buffer_size_layout_84d2, begin, begin);
        __split_buffer_size_layout_84d2::__set_capacity(this as *mut __split_buffer_size_layout_84d2, __cap);
    }
}

impl __split_buffer_8e8b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_AstNode) {
        *(this as *mut __split_buffer_size_layout_d7f5) = __split_buffer_size_layout_d7f5::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_8561(
                __split_buffer_size_layout_d7f5::__get_allocator(this as *mut __split_buffer_size_layout_d7f5),
                __cap,
            );
            __split_buffer_size_layout_d7f5::__set_data(this as *mut __split_buffer_size_layout_d7f5, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_AstNode =
            __split_buffer_size_layout_d7f5::__front_cap(this as *mut __split_buffer_size_layout_d7f5).add(__start);
        __split_buffer_size_layout_d7f5::__set_valid_range(this as *mut __split_buffer_size_layout_d7f5, begin, begin);
        __split_buffer_size_layout_d7f5::__set_capacity(this as *mut __split_buffer_size_layout_d7f5, __cap);
    }
}

impl __split_buffer_1500 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_unique_ptr_Binding_LocalLabel,
    ) {
        *(this as *mut __split_buffer_size_layout_0fa1) = __split_buffer_size_layout_0fa1::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_079f(
                __split_buffer_size_layout_0fa1::__get_allocator(this as *mut __split_buffer_size_layout_0fa1),
                __cap,
            );
            __split_buffer_size_layout_0fa1::__set_data(this as *mut __split_buffer_size_layout_0fa1, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Binding_LocalLabel =
            __split_buffer_size_layout_0fa1::__front_cap(this as *mut __split_buffer_size_layout_0fa1).add(__start);
        __split_buffer_size_layout_0fa1::__set_valid_range(this as *mut __split_buffer_size_layout_0fa1, begin, begin);
        __split_buffer_size_layout_0fa1::__set_capacity(this as *mut __split_buffer_size_layout_0fa1, __cap);
    }
}

impl __split_buffer_e553 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_unique_ptr_Binding_LocalValue,
    ) {
        *(this as *mut __split_buffer_size_layout_e019) = __split_buffer_size_layout_e019::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_5650(
                __split_buffer_size_layout_e019::__get_allocator(this as *mut __split_buffer_size_layout_e019),
                __cap,
            );
            __split_buffer_size_layout_e019::__set_data(this as *mut __split_buffer_size_layout_e019, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Binding_LocalValue =
            __split_buffer_size_layout_e019::__front_cap(this as *mut __split_buffer_size_layout_e019).add(__start);
        __split_buffer_size_layout_e019::__set_valid_range(this as *mut __split_buffer_size_layout_e019, begin, begin);
        __split_buffer_size_layout_e019::__set_capacity(this as *mut __split_buffer_size_layout_e019, __cap);
    }
}

impl __split_buffer_85da {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_unique_ptr_BitFieldStructType,
    ) {
        *(this as *mut __split_buffer_size_layout_a633) = __split_buffer_size_layout_a633::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_86ee(
                __split_buffer_size_layout_a633::__get_allocator(this as *mut __split_buffer_size_layout_a633),
                __cap,
            );
            __split_buffer_size_layout_a633::__set_data(this as *mut __split_buffer_size_layout_a633, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_BitFieldStructType =
            __split_buffer_size_layout_a633::__front_cap(this as *mut __split_buffer_size_layout_a633).add(__start);
        __split_buffer_size_layout_a633::__set_valid_range(this as *mut __split_buffer_size_layout_a633, begin, begin);
        __split_buffer_size_layout_a633::__set_capacity(this as *mut __split_buffer_size_layout_a633, __cap);
    }
}

impl __split_buffer_d972 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Declarable) {
        *(this as *mut __split_buffer_size_layout_c04d) = __split_buffer_size_layout_c04d::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_4117(
                __split_buffer_size_layout_c04d::__get_allocator(this as *mut __split_buffer_size_layout_c04d),
                __cap,
            );
            __split_buffer_size_layout_c04d::__set_data(this as *mut __split_buffer_size_layout_c04d, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Declarable =
            __split_buffer_size_layout_c04d::__front_cap(this as *mut __split_buffer_size_layout_c04d).add(__start);
        __split_buffer_size_layout_c04d::__set_valid_range(this as *mut __split_buffer_size_layout_c04d, begin, begin);
        __split_buffer_size_layout_c04d::__set_capacity(this as *mut __split_buffer_size_layout_c04d, __cap);
    }
}

impl __split_buffer_7f59 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Namespace) {
        *(this as *mut __split_buffer_size_layout_c008) = __split_buffer_size_layout_c008::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ffd0(
                __split_buffer_size_layout_c008::__get_allocator(this as *mut __split_buffer_size_layout_c008),
                __cap,
            );
            __split_buffer_size_layout_c008::__set_data(this as *mut __split_buffer_size_layout_c008, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Namespace =
            __split_buffer_size_layout_c008::__front_cap(this as *mut __split_buffer_size_layout_c008).add(__start);
        __split_buffer_size_layout_c008::__set_valid_range(this as *mut __split_buffer_size_layout_c008, begin, begin);
        __split_buffer_size_layout_c008::__set_capacity(this as *mut __split_buffer_size_layout_c008, __cap);
    }
}

impl __split_buffer_unique_ptr_Rule_0b9b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Rule) {
        *(this as *mut __split_buffer_size_layout_ac24) = __split_buffer_size_layout_ac24::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_d478(
                __split_buffer_size_layout_ac24::__get_allocator(this as *mut __split_buffer_size_layout_ac24),
                __cap,
            );
            __split_buffer_size_layout_ac24::__set_data(this as *mut __split_buffer_size_layout_ac24, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Rule =
            __split_buffer_size_layout_ac24::__front_cap(this as *mut __split_buffer_size_layout_ac24).add(__start);
        __split_buffer_size_layout_ac24::__set_valid_range(this as *mut __split_buffer_size_layout_ac24, begin, begin);
        __split_buffer_size_layout_ac24::__set_capacity(this as *mut __split_buffer_size_layout_ac24, __cap);
    }
}

impl __split_buffer_ebfd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Symbol) {
        *(this as *mut __split_buffer_size_layout_0e43) = __split_buffer_size_layout_0e43::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c560(
                __split_buffer_size_layout_0e43::__get_allocator(this as *mut __split_buffer_size_layout_0e43),
                __cap,
            );
            __split_buffer_size_layout_0e43::__set_data(this as *mut __split_buffer_size_layout_0e43, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Symbol =
            __split_buffer_size_layout_0e43::__front_cap(this as *mut __split_buffer_size_layout_0e43).add(__start);
        __split_buffer_size_layout_0e43::__set_valid_range(this as *mut __split_buffer_size_layout_0e43, begin, begin);
        __split_buffer_size_layout_0e43::__set_capacity(this as *mut __split_buffer_size_layout_0e43, __cap);
    }
}

impl __split_buffer_unique_ptr_Type_f3a3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_unique_ptr_Type) {
        *(this as *mut __split_buffer_size_layout_cafb) = __split_buffer_size_layout_cafb::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ccb9(
                __split_buffer_size_layout_cafb::__get_allocator(this as *mut __split_buffer_size_layout_cafb),
                __cap,
            );
            __split_buffer_size_layout_cafb::__set_data(this as *mut __split_buffer_size_layout_cafb, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut unique_ptr_Type =
            __split_buffer_size_layout_cafb::__front_cap(this as *mut __split_buffer_size_layout_cafb).add(__start);
        __split_buffer_size_layout_cafb::__set_valid_range(this as *mut __split_buffer_size_layout_cafb, begin, begin);
        __split_buffer_size_layout_cafb::__set_capacity(this as *mut __split_buffer_size_layout_cafb, __cap);
    }
}

impl __split_buffer_vector_string_4db7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_string) {
        *(this as *mut __split_buffer_size_layout_b95a) = __split_buffer_size_layout_b95a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_3060(
                __split_buffer_size_layout_b95a::__get_allocator(this as *mut __split_buffer_size_layout_b95a),
                __cap,
            );
            __split_buffer_size_layout_b95a::__set_data(this as *mut __split_buffer_size_layout_b95a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut vector_string =
            __split_buffer_size_layout_b95a::__front_cap(this as *mut __split_buffer_size_layout_b95a).add(__start);
        __split_buffer_size_layout_b95a::__set_valid_range(this as *mut __split_buffer_size_layout_b95a, begin, begin);
        __split_buffer_size_layout_b95a::__set_capacity(this as *mut __split_buffer_size_layout_b95a, __cap);
    }
}

impl __split_buffer_fbd9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_vector_Declaration_ptr) {
        *(this as *mut __split_buffer_size_layout_93f9) = __split_buffer_size_layout_93f9::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_8104(
                __split_buffer_size_layout_93f9::__get_allocator(this as *mut __split_buffer_size_layout_93f9),
                __cap,
            );
            __split_buffer_size_layout_93f9::__set_data(this as *mut __split_buffer_size_layout_93f9, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut vector_Declaration_ptr =
            __split_buffer_size_layout_93f9::__front_cap(this as *mut __split_buffer_size_layout_93f9).add(__start);
        __split_buffer_size_layout_93f9::__set_valid_range(this as *mut __split_buffer_size_layout_93f9, begin, begin);
        __split_buffer_size_layout_93f9::__set_capacity(this as *mut __split_buffer_size_layout_93f9, __cap);
    }
}

impl __split_buffer_usize_3b9e {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_usize_allocator_usize_ref_bbd46(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator_usize,
    ) {
        *(this as *mut __split_buffer_size_layout_9e88) =
            __split_buffer_size_layout_9e88::__Cr_new_allocator_usize_ref_47201(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_usize_ac25(
                __split_buffer_size_layout_9e88::__Cr___get_allocator_399b7(
                    this as *mut __split_buffer_size_layout_9e88,
                ),
                __cap,
            );
            __split_buffer_size_layout_9e88::__Cr___set_data_usize_ptr_3671d(
                this as *mut __split_buffer_size_layout_9e88,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut usize =
            __split_buffer_size_layout_9e88::__Cr___front_cap_916f2(this as *mut __split_buffer_size_layout_9e88)
                .add(__start);
        __split_buffer_size_layout_9e88::__Cr___set_valid_range_usize_ptr_usize_ptr_2f1db(
            this as *mut __split_buffer_size_layout_9e88,
            begin,
            begin,
        );
        __split_buffer_size_layout_9e88::__Cr___set_capacity_usize_8aa57(
            this as *mut __split_buffer_size_layout_9e88,
            __cap,
        );
    }
}

impl __split_buffer_Annotation_5436 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Annotation) {
        *(this as *mut __split_buffer_size_layout_3f83) = __split_buffer_size_layout_3f83::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_9bd1(
                __split_buffer_size_layout_3f83::__get_allocator(this as *mut __split_buffer_size_layout_3f83),
                __cap,
            );
            __split_buffer_size_layout_3f83::__set_data(this as *mut __split_buffer_size_layout_3f83, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Annotation =
            __split_buffer_size_layout_3f83::__front_cap(this as *mut __split_buffer_size_layout_3f83).add(__start);
        __split_buffer_size_layout_3f83::__set_valid_range(this as *mut __split_buffer_size_layout_3f83, begin, begin);
        __split_buffer_size_layout_3f83::__set_capacity(this as *mut __split_buffer_size_layout_3f83, __cap);
    }
}

impl __split_buffer_3559 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Binding_LocalLabel_ptr) {
        *(this as *mut __split_buffer_size_layout_eb8b) = __split_buffer_size_layout_eb8b::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ae27(
                __split_buffer_size_layout_eb8b::__get_allocator(this as *mut __split_buffer_size_layout_eb8b),
                __cap,
            );
            __split_buffer_size_layout_eb8b::__set_data(this as *mut __split_buffer_size_layout_eb8b, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Binding_LocalLabel =
            __split_buffer_size_layout_eb8b::__front_cap(this as *mut __split_buffer_size_layout_eb8b).add(__start);
        __split_buffer_size_layout_eb8b::__set_valid_range(this as *mut __split_buffer_size_layout_eb8b, begin, begin);
        __split_buffer_size_layout_eb8b::__set_capacity(this as *mut __split_buffer_size_layout_eb8b, __cap);
    }
}

impl __split_buffer_BitField_3401 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_BitField) {
        *(this as *mut __split_buffer_size_layout_97b6) = __split_buffer_size_layout_97b6::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_2fb9(
                __split_buffer_size_layout_97b6::__get_allocator(this as *mut __split_buffer_size_layout_97b6),
                __cap,
            );
            __split_buffer_size_layout_97b6::__set_data(this as *mut __split_buffer_size_layout_97b6, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BitField =
            __split_buffer_size_layout_97b6::__front_cap(this as *mut __split_buffer_size_layout_97b6).add(__start);
        __split_buffer_size_layout_97b6::__set_valid_range(this as *mut __split_buffer_size_layout_97b6, begin, begin);
        __split_buffer_size_layout_97b6::__set_capacity(this as *mut __split_buffer_size_layout_97b6, __cap);
    }
}

impl __split_buffer_f4a4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_BitFieldDeclaration) {
        *(this as *mut __split_buffer_size_layout_de63) = __split_buffer_size_layout_de63::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_7b8d(
                __split_buffer_size_layout_de63::__get_allocator(this as *mut __split_buffer_size_layout_de63),
                __cap,
            );
            __split_buffer_size_layout_de63::__set_data(this as *mut __split_buffer_size_layout_de63, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut BitFieldDeclaration =
            __split_buffer_size_layout_de63::__front_cap(this as *mut __split_buffer_size_layout_de63).add(__start);
        __split_buffer_size_layout_de63::__set_valid_range(this as *mut __split_buffer_size_layout_de63, begin, begin);
        __split_buffer_size_layout_de63::__set_capacity(this as *mut __split_buffer_size_layout_de63, __cap);
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Block_ptr_ptr) {
        *(this as *mut __split_buffer_pointer_layout_d925) =
            __split_buffer_pointer_layout_d925::new_allocator_Block_ptr_ptr_ref(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_2d70(
                __split_buffer_pointer_layout_d925::__get_allocator(this as *mut __split_buffer_pointer_layout_d925),
                __cap,
            );
            __split_buffer_pointer_layout_d925::__set_data(
                this as *mut __split_buffer_pointer_layout_d925,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut *mut *mut Block =
            __split_buffer_pointer_layout_d925::__front_cap(this as *mut __split_buffer_pointer_layout_d925)
                .add(__start);
        __split_buffer_pointer_layout_d925::__set_valid_range_Block_ptr_ptr_ptr(
            this as *mut __split_buffer_pointer_layout_d925,
            begin,
            begin,
        );
        __split_buffer_pointer_layout_d925::__set_capacity(this as *mut __split_buffer_pointer_layout_d925, __cap);
    }
}

impl __split_buffer_Block_ptr_8f05 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Block_ptr) {
        *(this as *mut __split_buffer_size_layout_6196) = __split_buffer_size_layout_6196::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c973(
                __split_buffer_size_layout_6196::__get_allocator(this as *mut __split_buffer_size_layout_6196),
                __cap,
            );
            __split_buffer_size_layout_6196::__set_data(this as *mut __split_buffer_size_layout_6196, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Block =
            __split_buffer_size_layout_6196::__front_cap(this as *mut __split_buffer_size_layout_6196).add(__start);
        __split_buffer_size_layout_6196::__set_valid_range(this as *mut __split_buffer_size_layout_6196, begin, begin);
        __split_buffer_size_layout_6196::__set_capacity(this as *mut __split_buffer_size_layout_6196, __cap);
    }
}

impl __split_buffer_Builtin_ptr_f921 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Builtin_ptr) {
        *(this as *mut __split_buffer_size_layout_3a46) = __split_buffer_size_layout_3a46::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c733(
                __split_buffer_size_layout_3a46::__get_allocator(this as *mut __split_buffer_size_layout_3a46),
                __cap,
            );
            __split_buffer_size_layout_3a46::__set_data(this as *mut __split_buffer_size_layout_3a46, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Builtin =
            __split_buffer_size_layout_3a46::__front_cap(this as *mut __split_buffer_size_layout_3a46).add(__start);
        __split_buffer_size_layout_3a46::__set_valid_range(this as *mut __split_buffer_size_layout_3a46, begin, begin);
        __split_buffer_size_layout_3a46::__set_capacity(this as *mut __split_buffer_size_layout_3a46, __cap);
    }
}

impl __split_buffer_7504 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ClassFieldExpression) {
        *(this as *mut __split_buffer_size_layout_1150) = __split_buffer_size_layout_1150::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_24ba(
                __split_buffer_size_layout_1150::__get_allocator(this as *mut __split_buffer_size_layout_1150),
                __cap,
            );
            __split_buffer_size_layout_1150::__set_data(this as *mut __split_buffer_size_layout_1150, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ClassFieldExpression =
            __split_buffer_size_layout_1150::__front_cap(this as *mut __split_buffer_size_layout_1150).add(__start);
        __split_buffer_size_layout_1150::__set_valid_range(this as *mut __split_buffer_size_layout_1150, begin, begin);
        __split_buffer_size_layout_1150::__set_capacity(this as *mut __split_buffer_size_layout_1150, __cap);
    }
}

impl __split_buffer_02ac {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ConditionalAnnotation) {
        *(this as *mut __split_buffer_size_layout_5929) = __split_buffer_size_layout_5929::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_cc60(
                __split_buffer_size_layout_5929::__get_allocator(this as *mut __split_buffer_size_layout_5929),
                __cap,
            );
            __split_buffer_size_layout_5929::__set_data(this as *mut __split_buffer_size_layout_5929, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ConditionalAnnotation =
            __split_buffer_size_layout_5929::__front_cap(this as *mut __split_buffer_size_layout_5929).add(__start);
        __split_buffer_size_layout_5929::__set_valid_range(this as *mut __split_buffer_size_layout_5929, begin, begin);
        __split_buffer_size_layout_5929::__set_capacity(this as *mut __split_buffer_size_layout_5929, __cap);
    }
}

impl __split_buffer_Declarable_ptr_3431 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Declarable_ptr) {
        *(this as *mut __split_buffer_size_layout_39ae) = __split_buffer_size_layout_39ae::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_e627(
                __split_buffer_size_layout_39ae::__get_allocator(this as *mut __split_buffer_size_layout_39ae),
                __cap,
            );
            __split_buffer_size_layout_39ae::__set_data(this as *mut __split_buffer_size_layout_39ae, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Declarable =
            __split_buffer_size_layout_39ae::__front_cap(this as *mut __split_buffer_size_layout_39ae).add(__start);
        __split_buffer_size_layout_39ae::__set_valid_range(this as *mut __split_buffer_size_layout_39ae, begin, begin);
        __split_buffer_size_layout_39ae::__set_capacity(this as *mut __split_buffer_size_layout_39ae, __cap);
    }
}

impl __split_buffer_Declaration_ptr_b1fd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Declaration_ptr) {
        *(this as *mut __split_buffer_size_layout_caff) = __split_buffer_size_layout_caff::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_8dc6(
                __split_buffer_size_layout_caff::__get_allocator(this as *mut __split_buffer_size_layout_caff),
                __cap,
            );
            __split_buffer_size_layout_caff::__set_data(this as *mut __split_buffer_size_layout_caff, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Declaration =
            __split_buffer_size_layout_caff::__front_cap(this as *mut __split_buffer_size_layout_caff).add(__start);
        __split_buffer_size_layout_caff::__set_valid_range(this as *mut __split_buffer_size_layout_caff, begin, begin);
        __split_buffer_size_layout_caff::__set_capacity(this as *mut __split_buffer_size_layout_caff, __cap);
    }
}

impl __split_buffer_9e25 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_DefinitionLocation) {
        *(this as *mut __split_buffer_size_layout_1092) = __split_buffer_size_layout_1092::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_81c3(
                __split_buffer_size_layout_1092::__get_allocator(this as *mut __split_buffer_size_layout_1092),
                __cap,
            );
            __split_buffer_size_layout_1092::__set_data(this as *mut __split_buffer_size_layout_1092, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut DefinitionLocation =
            __split_buffer_size_layout_1092::__front_cap(this as *mut __split_buffer_size_layout_1092).add(__start);
        __split_buffer_size_layout_1092::__set_valid_range(this as *mut __split_buffer_size_layout_1092, begin, begin);
        __split_buffer_size_layout_1092::__set_capacity(this as *mut __split_buffer_size_layout_1092, __cap);
    }
}

impl __split_buffer_EnumDescription_4f31 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_EnumDescription) {
        *(this as *mut __split_buffer_size_layout_05c1) = __split_buffer_size_layout_05c1::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_5ff9(
                __split_buffer_size_layout_05c1::__get_allocator(this as *mut __split_buffer_size_layout_05c1),
                __cap,
            );
            __split_buffer_size_layout_05c1::__set_data(this as *mut __split_buffer_size_layout_05c1, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut EnumDescription =
            __split_buffer_size_layout_05c1::__front_cap(this as *mut __split_buffer_size_layout_05c1).add(__start);
        __split_buffer_size_layout_05c1::__set_valid_range(this as *mut __split_buffer_size_layout_05c1, begin, begin);
        __split_buffer_size_layout_05c1::__set_capacity(this as *mut __split_buffer_size_layout_05c1, __cap);
    }
}

impl __split_buffer_Entry_fb97 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Entry) {
        *(this as *mut __split_buffer_size_layout_662f) = __split_buffer_size_layout_662f::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Entry_de42(
                __split_buffer_size_layout_662f::__get_allocator(this as *mut __split_buffer_size_layout_662f),
                __cap,
            );
            __split_buffer_size_layout_662f::__set_data(this as *mut __split_buffer_size_layout_662f, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut EnumDescription_Entry =
            __split_buffer_size_layout_662f::__front_cap(this as *mut __split_buffer_size_layout_662f).add(__start);
        __split_buffer_size_layout_662f::__set_valid_range(this as *mut __split_buffer_size_layout_662f, begin, begin);
        __split_buffer_size_layout_662f::__set_capacity(this as *mut __split_buffer_size_layout_662f, __cap);
    }
}

impl __split_buffer_EnumEntry_2e1e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_EnumEntry) {
        *(this as *mut __split_buffer_size_layout_56bd) = __split_buffer_size_layout_56bd::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_ca7c(
                __split_buffer_size_layout_56bd::__get_allocator(this as *mut __split_buffer_size_layout_56bd),
                __cap,
            );
            __split_buffer_size_layout_56bd::__set_data(this as *mut __split_buffer_size_layout_56bd, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut EnumEntry =
            __split_buffer_size_layout_56bd::__front_cap(this as *mut __split_buffer_size_layout_56bd).add(__start);
        __split_buffer_size_layout_56bd::__set_valid_range(this as *mut __split_buffer_size_layout_56bd, begin, begin);
        __split_buffer_size_layout_56bd::__set_capacity(this as *mut __split_buffer_size_layout_56bd, __cap);
    }
}

impl __split_buffer_Expression_ptr_a4b1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Expression_ptr) {
        *(this as *mut __split_buffer_size_layout_f717) = __split_buffer_size_layout_f717::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_5454(
                __split_buffer_size_layout_f717::__get_allocator(this as *mut __split_buffer_size_layout_f717),
                __cap,
            );
            __split_buffer_size_layout_f717::__set_data(this as *mut __split_buffer_size_layout_f717, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Expression =
            __split_buffer_size_layout_f717::__front_cap(this as *mut __split_buffer_size_layout_f717).add(__start);
        __split_buffer_size_layout_f717::__set_valid_range(this as *mut __split_buffer_size_layout_f717, begin, begin);
        __split_buffer_size_layout_f717::__set_capacity(this as *mut __split_buffer_size_layout_f717, __cap);
    }
}

impl __split_buffer_Field_3beb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Field) {
        *(this as *mut __split_buffer_size_layout_d14c) = __split_buffer_size_layout_d14c::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Field_4c7d(
                __split_buffer_size_layout_d14c::__get_allocator(this as *mut __split_buffer_size_layout_d14c),
                __cap,
            );
            __split_buffer_size_layout_d14c::__set_data(this as *mut __split_buffer_size_layout_d14c, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Field =
            __split_buffer_size_layout_d14c::__front_cap(this as *mut __split_buffer_size_layout_d14c).add(__start);
        __split_buffer_size_layout_d14c::__set_valid_range(this as *mut __split_buffer_size_layout_d14c, begin, begin);
        __split_buffer_size_layout_d14c::__set_capacity(this as *mut __split_buffer_size_layout_d14c, __cap);
    }
}

impl __split_buffer_b0dd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_GenericCallable_ptr) {
        *(this as *mut __split_buffer_size_layout_5860) = __split_buffer_size_layout_5860::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b186(
                __split_buffer_size_layout_5860::__get_allocator(this as *mut __split_buffer_size_layout_5860),
                __cap,
            );
            __split_buffer_size_layout_5860::__set_data(this as *mut __split_buffer_size_layout_5860, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut GenericCallable =
            __split_buffer_size_layout_5860::__front_cap(this as *mut __split_buffer_size_layout_5860).add(__start);
        __split_buffer_size_layout_5860::__set_valid_range(this as *mut __split_buffer_size_layout_5860, begin, begin);
        __split_buffer_size_layout_5860::__set_capacity(this as *mut __split_buffer_size_layout_5860, __cap);
    }
}

impl __split_buffer_GenericParameter_8df6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_GenericParameter) {
        *(this as *mut __split_buffer_size_layout_726a) = __split_buffer_size_layout_726a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_702a(
                __split_buffer_size_layout_726a::__get_allocator(this as *mut __split_buffer_size_layout_726a),
                __cap,
            );
            __split_buffer_size_layout_726a::__set_data(this as *mut __split_buffer_size_layout_726a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut GenericParameter =
            __split_buffer_size_layout_726a::__front_cap(this as *mut __split_buffer_size_layout_726a).add(__start);
        __split_buffer_size_layout_726a::__set_valid_range(this as *mut __split_buffer_size_layout_726a, begin, begin);
        __split_buffer_size_layout_726a::__set_capacity(this as *mut __split_buffer_size_layout_726a, __cap);
    }
}

impl __split_buffer_GenericType_ptr_136b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_GenericType_ptr) {
        *(this as *mut __split_buffer_size_layout_0eff) = __split_buffer_size_layout_0eff::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_fe93(
                __split_buffer_size_layout_0eff::__get_allocator(this as *mut __split_buffer_size_layout_0eff),
                __cap,
            );
            __split_buffer_size_layout_0eff::__set_data(this as *mut __split_buffer_size_layout_0eff, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut GenericType =
            __split_buffer_size_layout_0eff::__front_cap(this as *mut __split_buffer_size_layout_0eff).add(__start);
        __split_buffer_size_layout_0eff::__set_valid_range(this as *mut __split_buffer_size_layout_0eff, begin, begin);
        __split_buffer_size_layout_0eff::__set_capacity(this as *mut __split_buffer_size_layout_0eff, __cap);
    }
}

impl __split_buffer_cdc8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_KytheInlineMetadata) {
        *(this as *mut __split_buffer_size_layout_0254) = __split_buffer_size_layout_0254::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_b100(
                __split_buffer_size_layout_0254::__get_allocator(this as *mut __split_buffer_size_layout_0254),
                __cap,
            );
            __split_buffer_size_layout_0254::__set_data(this as *mut __split_buffer_size_layout_0254, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut GlobalContext_KytheInlineMetadata =
            __split_buffer_size_layout_0254::__front_cap(this as *mut __split_buffer_size_layout_0254).add(__start);
        __split_buffer_size_layout_0254::__set_valid_range(this as *mut __split_buffer_size_layout_0254, begin, begin);
        __split_buffer_size_layout_0254::__set_capacity(this as *mut __split_buffer_size_layout_0254, __cap);
    }
}

impl __split_buffer_Identifier_ptr_2308 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Identifier_ptr) {
        *(this as *mut __split_buffer_size_layout_e357) = __split_buffer_size_layout_e357::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_8fac(
                __split_buffer_size_layout_e357::__get_allocator(this as *mut __split_buffer_size_layout_e357),
                __cap,
            );
            __split_buffer_size_layout_e357::__set_data(this as *mut __split_buffer_size_layout_e357, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Identifier =
            __split_buffer_size_layout_e357::__front_cap(this as *mut __split_buffer_size_layout_e357).add(__start);
        __split_buffer_size_layout_e357::__set_valid_range(this as *mut __split_buffer_size_layout_e357, begin, begin);
        __split_buffer_size_layout_e357::__set_capacity(this as *mut __split_buffer_size_layout_e357, __cap);
    }
}

impl __split_buffer_Instruction_d9f4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Instruction) {
        *(this as *mut __split_buffer_size_layout_5ad0) = __split_buffer_size_layout_5ad0::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_67d5(
                __split_buffer_size_layout_5ad0::__get_allocator(this as *mut __split_buffer_size_layout_5ad0),
                __cap,
            );
            __split_buffer_size_layout_5ad0::__set_data(this as *mut __split_buffer_size_layout_5ad0, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Instruction =
            __split_buffer_size_layout_5ad0::__front_cap(this as *mut __split_buffer_size_layout_5ad0).add(__start);
        __split_buffer_size_layout_5ad0::__set_valid_range(this as *mut __split_buffer_size_layout_5ad0, begin, begin);
        __split_buffer_size_layout_5ad0::__set_capacity(this as *mut __split_buffer_size_layout_5ad0, __cap);
    }
}

impl __split_buffer_Item_f332 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Item) {
        *(this as *mut __split_buffer_size_layout_76cd) = __split_buffer_size_layout_76cd::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_allocator_Item_2d3c(
                __split_buffer_size_layout_76cd::__get_allocator(this as *mut __split_buffer_size_layout_76cd),
                __cap,
            );
            __split_buffer_size_layout_76cd::__set_data(this as *mut __split_buffer_size_layout_76cd, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Item =
            __split_buffer_size_layout_76cd::__front_cap(this as *mut __split_buffer_size_layout_76cd).add(__start);
        __split_buffer_size_layout_76cd::__set_valid_range(this as *mut __split_buffer_size_layout_76cd, begin, begin);
        __split_buffer_size_layout_76cd::__set_capacity(this as *mut __split_buffer_size_layout_76cd, __cap);
    }
}

impl __split_buffer_LabelAndTypes_4671 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_LabelAndTypes) {
        *(this as *mut __split_buffer_size_layout_7aaa) = __split_buffer_size_layout_7aaa::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_bca9(
                __split_buffer_size_layout_7aaa::__get_allocator(this as *mut __split_buffer_size_layout_7aaa),
                __cap,
            );
            __split_buffer_size_layout_7aaa::__set_data(this as *mut __split_buffer_size_layout_7aaa, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut LabelAndTypes =
            __split_buffer_size_layout_7aaa::__front_cap(this as *mut __split_buffer_size_layout_7aaa).add(__start);
        __split_buffer_size_layout_7aaa::__set_valid_range(this as *mut __split_buffer_size_layout_7aaa, begin, begin);
        __split_buffer_size_layout_7aaa::__set_capacity(this as *mut __split_buffer_size_layout_7aaa, __cap);
    }
}

impl __split_buffer_LabelDeclaration_a540 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_LabelDeclaration) {
        *(this as *mut __split_buffer_size_layout_2ffe) = __split_buffer_size_layout_2ffe::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_714e(
                __split_buffer_size_layout_2ffe::__get_allocator(this as *mut __split_buffer_size_layout_2ffe),
                __cap,
            );
            __split_buffer_size_layout_2ffe::__set_data(this as *mut __split_buffer_size_layout_2ffe, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut LabelDeclaration =
            __split_buffer_size_layout_2ffe::__front_cap(this as *mut __split_buffer_size_layout_2ffe).add(__start);
        __split_buffer_size_layout_2ffe::__set_valid_range(this as *mut __split_buffer_size_layout_2ffe, begin, begin);
        __split_buffer_size_layout_2ffe::__set_capacity(this as *mut __split_buffer_size_layout_2ffe, __cap);
    }
}

impl __split_buffer_Macro_ptr_5070 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Macro_ptr) {
        *(this as *mut __split_buffer_size_layout_39a3) = __split_buffer_size_layout_39a3::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c990(
                __split_buffer_size_layout_39a3::__get_allocator(this as *mut __split_buffer_size_layout_39a3),
                __cap,
            );
            __split_buffer_size_layout_39a3::__set_data(this as *mut __split_buffer_size_layout_39a3, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Macro =
            __split_buffer_size_layout_39a3::__front_cap(this as *mut __split_buffer_size_layout_39a3).add(__start);
        __split_buffer_size_layout_39a3::__set_valid_range(this as *mut __split_buffer_size_layout_39a3, begin, begin);
        __split_buffer_size_layout_39a3::__set_capacity(this as *mut __split_buffer_size_layout_39a3, __cap);
    }
}

impl __split_buffer_MatchedInput_27e1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_MatchedInput) {
        *(this as *mut __split_buffer_size_layout_794c) = __split_buffer_size_layout_794c::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_c004(
                __split_buffer_size_layout_794c::__get_allocator(this as *mut __split_buffer_size_layout_794c),
                __cap,
            );
            __split_buffer_size_layout_794c::__set_data(this as *mut __split_buffer_size_layout_794c, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut MatchedInput =
            __split_buffer_size_layout_794c::__front_cap(this as *mut __split_buffer_size_layout_794c).add(__start);
        __split_buffer_size_layout_794c::__set_valid_range(this as *mut __split_buffer_size_layout_794c, begin, begin);
        __split_buffer_size_layout_794c::__set_capacity(this as *mut __split_buffer_size_layout_794c, __cap);
    }
}

impl __split_buffer_Method_ptr_7350 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Method_ptr) {
        *(this as *mut __split_buffer_size_layout_c292) = __split_buffer_size_layout_c292::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_790e(
                __split_buffer_size_layout_c292::__get_allocator(this as *mut __split_buffer_size_layout_c292),
                __cap,
            );
            __split_buffer_size_layout_c292::__set_data(this as *mut __split_buffer_size_layout_c292, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Method =
            __split_buffer_size_layout_c292::__front_cap(this as *mut __split_buffer_size_layout_c292).add(__start);
        __split_buffer_size_layout_c292::__set_valid_range(this as *mut __split_buffer_size_layout_c292, begin, begin);
        __split_buffer_size_layout_c292::__set_capacity(this as *mut __split_buffer_size_layout_c292, __cap);
    }
}

impl __split_buffer_cc5b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_NameAndExpression) {
        *(this as *mut __split_buffer_size_layout_776f) = __split_buffer_size_layout_776f::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_d2a9(
                __split_buffer_size_layout_776f::__get_allocator(this as *mut __split_buffer_size_layout_776f),
                __cap,
            );
            __split_buffer_size_layout_776f::__set_data(this as *mut __split_buffer_size_layout_776f, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut NameAndExpression =
            __split_buffer_size_layout_776f::__front_cap(this as *mut __split_buffer_size_layout_776f).add(__start);
        __split_buffer_size_layout_776f::__set_valid_range(this as *mut __split_buffer_size_layout_776f, begin, begin);
        __split_buffer_size_layout_776f::__set_capacity(this as *mut __split_buffer_size_layout_776f, __cap);
    }
}

impl __split_buffer_c51d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_NameAndTypeExpression) {
        *(this as *mut __split_buffer_size_layout_5e94) = __split_buffer_size_layout_5e94::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0768(
                __split_buffer_size_layout_5e94::__get_allocator(this as *mut __split_buffer_size_layout_5e94),
                __cap,
            );
            __split_buffer_size_layout_5e94::__set_data(this as *mut __split_buffer_size_layout_5e94, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut NameAndTypeExpression =
            __split_buffer_size_layout_5e94::__front_cap(this as *mut __split_buffer_size_layout_5e94).add(__start);
        __split_buffer_size_layout_5e94::__set_valid_range(this as *mut __split_buffer_size_layout_5e94, begin, begin);
        __split_buffer_size_layout_5e94::__set_capacity(this as *mut __split_buffer_size_layout_5e94, __cap);
    }
}

impl __split_buffer_Namespace_ptr_85ed {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Namespace_ptr) {
        *(this as *mut __split_buffer_size_layout_8e14) = __split_buffer_size_layout_8e14::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_f638(
                __split_buffer_size_layout_8e14::__get_allocator(this as *mut __split_buffer_size_layout_8e14),
                __cap,
            );
            __split_buffer_size_layout_8e14::__set_data(this as *mut __split_buffer_size_layout_8e14, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Namespace =
            __split_buffer_size_layout_8e14::__front_cap(this as *mut __split_buffer_size_layout_8e14).add(__start);
        __split_buffer_size_layout_8e14::__set_valid_range(this as *mut __split_buffer_size_layout_8e14, begin, begin);
        __split_buffer_size_layout_8e14::__set_capacity(this as *mut __split_buffer_size_layout_8e14, __cap);
    }
}

impl __split_buffer_ObjectSlotKind_dde7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ObjectSlotKind) {
        *(this as *mut __split_buffer_size_layout_e353) = __split_buffer_size_layout_e353::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_baa3(
                __split_buffer_size_layout_e353::__get_allocator(this as *mut __split_buffer_size_layout_e353),
                __cap,
            );
            __split_buffer_size_layout_e353::__set_data(this as *mut __split_buffer_size_layout_e353, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ObjectSlotKind =
            __split_buffer_size_layout_e353::__front_cap(this as *mut __split_buffer_size_layout_e353).add(__start);
        __split_buffer_size_layout_e353::__set_valid_range(this as *mut __split_buffer_size_layout_e353, begin, begin);
        __split_buffer_size_layout_e353::__set_capacity(this as *mut __split_buffer_size_layout_e353, __cap);
    }
}

impl __split_buffer_ParseResult_637d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_ParseResult) {
        *(this as *mut __split_buffer_size_layout_7fc1) = __split_buffer_size_layout_7fc1::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_a8bf(
                __split_buffer_size_layout_7fc1::__get_allocator(this as *mut __split_buffer_size_layout_7fc1),
                __cap,
            );
            __split_buffer_size_layout_7fc1::__set_data(this as *mut __split_buffer_size_layout_7fc1, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut ParseResult =
            __split_buffer_size_layout_7fc1::__front_cap(this as *mut __split_buffer_size_layout_7fc1).add(__start);
        __split_buffer_size_layout_7fc1::__set_valid_range(this as *mut __split_buffer_size_layout_7fc1, begin, begin);
        __split_buffer_size_layout_7fc1::__set_capacity(this as *mut __split_buffer_size_layout_7fc1, __cap);
    }
}

impl __split_buffer_9f83 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_RuntimeFunction_ptr) {
        *(this as *mut __split_buffer_size_layout_f30a) = __split_buffer_size_layout_f30a::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_a5a4(
                __split_buffer_size_layout_f30a::__get_allocator(this as *mut __split_buffer_size_layout_f30a),
                __cap,
            );
            __split_buffer_size_layout_f30a::__set_data(this as *mut __split_buffer_size_layout_f30a, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut RuntimeFunction =
            __split_buffer_size_layout_f30a::__front_cap(this as *mut __split_buffer_size_layout_f30a).add(__start);
        __split_buffer_size_layout_f30a::__set_valid_range(this as *mut __split_buffer_size_layout_f30a, begin, begin);
        __split_buffer_size_layout_f30a::__set_capacity(this as *mut __split_buffer_size_layout_f30a, __cap);
    }
}

impl __split_buffer_Signature_f588 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Signature) {
        *(this as *mut __split_buffer_size_layout_5f2e) = __split_buffer_size_layout_5f2e::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0b41(
                __split_buffer_size_layout_5f2e::__get_allocator(this as *mut __split_buffer_size_layout_5f2e),
                __cap,
            );
            __split_buffer_size_layout_5f2e::__set_data(this as *mut __split_buffer_size_layout_5f2e, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Signature =
            __split_buffer_size_layout_5f2e::__front_cap(this as *mut __split_buffer_size_layout_5f2e).add(__start);
        __split_buffer_size_layout_5f2e::__set_valid_range(this as *mut __split_buffer_size_layout_5f2e, begin, begin);
        __split_buffer_size_layout_5f2e::__set_capacity(this as *mut __split_buffer_size_layout_5f2e, __cap);
    }
}

impl __split_buffer_SourceId_3837 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_SourceId) {
        *(this as *mut __split_buffer_size_layout_b18e) = __split_buffer_size_layout_b18e::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_3a45(
                __split_buffer_size_layout_b18e::__get_allocator(this as *mut __split_buffer_size_layout_b18e),
                __cap,
            );
            __split_buffer_size_layout_b18e::__set_data(this as *mut __split_buffer_size_layout_b18e, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut SourceId =
            __split_buffer_size_layout_b18e::__front_cap(this as *mut __split_buffer_size_layout_b18e).add(__start);
        __split_buffer_size_layout_b18e::__set_valid_range(this as *mut __split_buffer_size_layout_b18e, begin, begin);
        __split_buffer_size_layout_b18e::__set_capacity(this as *mut __split_buffer_size_layout_b18e, __cap);
    }
}

impl __split_buffer_SourcePosition_145a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_SourcePosition) {
        *(this as *mut __split_buffer_size_layout_7ae8) = __split_buffer_size_layout_7ae8::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_dd5f(
                __split_buffer_size_layout_7ae8::__get_allocator(this as *mut __split_buffer_size_layout_7ae8),
                __cap,
            );
            __split_buffer_size_layout_7ae8::__set_data(this as *mut __split_buffer_size_layout_7ae8, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut SourcePosition =
            __split_buffer_size_layout_7ae8::__front_cap(this as *mut __split_buffer_size_layout_7ae8).add(__start);
        __split_buffer_size_layout_7ae8::__set_valid_range(this as *mut __split_buffer_size_layout_7ae8, begin, begin);
        __split_buffer_size_layout_7ae8::__set_capacity(this as *mut __split_buffer_size_layout_7ae8, __cap);
    }
}

impl __split_buffer_Statement_ptr_c2fa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Statement_ptr) {
        *(this as *mut __split_buffer_size_layout_6971) = __split_buffer_size_layout_6971::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_9bf3(
                __split_buffer_size_layout_6971::__get_allocator(this as *mut __split_buffer_size_layout_6971),
                __cap,
            );
            __split_buffer_size_layout_6971::__set_data(this as *mut __split_buffer_size_layout_6971, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Statement =
            __split_buffer_size_layout_6971::__front_cap(this as *mut __split_buffer_size_layout_6971).add(__start);
        __split_buffer_size_layout_6971::__set_valid_range(this as *mut __split_buffer_size_layout_6971, begin, begin);
        __split_buffer_size_layout_6971::__set_capacity(this as *mut __split_buffer_size_layout_6971, __cap);
    }
}

impl __split_buffer_bcac {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_StructFieldExpression) {
        *(this as *mut __split_buffer_size_layout_ec21) = __split_buffer_size_layout_ec21::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_075e(
                __split_buffer_size_layout_ec21::__get_allocator(this as *mut __split_buffer_size_layout_ec21),
                __cap,
            );
            __split_buffer_size_layout_ec21::__set_data(this as *mut __split_buffer_size_layout_ec21, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut StructFieldExpression =
            __split_buffer_size_layout_ec21::__front_cap(this as *mut __split_buffer_size_layout_ec21).add(__start);
        __split_buffer_size_layout_ec21::__set_valid_range(this as *mut __split_buffer_size_layout_ec21, begin, begin);
        __split_buffer_size_layout_ec21::__set_capacity(this as *mut __split_buffer_size_layout_ec21, __cap);
    }
}

impl __split_buffer_Symbol_ptr_6ea3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Symbol_ptr) {
        *(this as *mut __split_buffer_size_layout_b8d1) = __split_buffer_size_layout_b8d1::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_0745(
                __split_buffer_size_layout_b8d1::__get_allocator(this as *mut __split_buffer_size_layout_b8d1),
                __cap,
            );
            __split_buffer_size_layout_b8d1::__set_data(this as *mut __split_buffer_size_layout_b8d1, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Symbol =
            __split_buffer_size_layout_b8d1::__front_cap(this as *mut __split_buffer_size_layout_b8d1).add(__start);
        __split_buffer_size_layout_b8d1::__set_valid_range(this as *mut __split_buffer_size_layout_b8d1, begin, begin);
        __split_buffer_size_layout_b8d1::__set_capacity(this as *mut __split_buffer_size_layout_b8d1, __cap);
    }
}

impl __split_buffer_TorqueMessage_2cca {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TorqueMessage) {
        *(this as *mut __split_buffer_size_layout_b980) = __split_buffer_size_layout_b980::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_66b0(
                __split_buffer_size_layout_b980::__get_allocator(this as *mut __split_buffer_size_layout_b980),
                __cap,
            );
            __split_buffer_size_layout_b980::__set_data(this as *mut __split_buffer_size_layout_b980, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TorqueMessage =
            __split_buffer_size_layout_b980::__front_cap(this as *mut __split_buffer_size_layout_b980).add(__start);
        __split_buffer_size_layout_b980::__set_valid_range(this as *mut __split_buffer_size_layout_b980, begin, begin);
        __split_buffer_size_layout_b980::__set_capacity(this as *mut __split_buffer_size_layout_b980, __cap);
    }
}

impl __split_buffer_TryHandler_ptr_aa26 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TryHandler_ptr) {
        *(this as *mut __split_buffer_size_layout_7b2c) = __split_buffer_size_layout_7b2c::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_670c(
                __split_buffer_size_layout_7b2c::__get_allocator(this as *mut __split_buffer_size_layout_7b2c),
                __cap,
            );
            __split_buffer_size_layout_7b2c::__set_data(this as *mut __split_buffer_size_layout_7b2c, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut TryHandler =
            __split_buffer_size_layout_7b2c::__front_cap(this as *mut __split_buffer_size_layout_7b2c).add(__start);
        __split_buffer_size_layout_7b2c::__set_valid_range(this as *mut __split_buffer_size_layout_7b2c, begin, begin);
        __split_buffer_size_layout_7b2c::__set_capacity(this as *mut __split_buffer_size_layout_7b2c, __cap);
    }
}

impl __split_buffer_TypeAlias_ptr_2a6e {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TypeAlias_ptr) {
        *(this as *mut __split_buffer_size_layout_9b46) = __split_buffer_size_layout_9b46::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_88c0(
                __split_buffer_size_layout_9b46::__get_allocator(this as *mut __split_buffer_size_layout_9b46),
                __cap,
            );
            __split_buffer_size_layout_9b46::__set_data(this as *mut __split_buffer_size_layout_9b46, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut TypeAlias =
            __split_buffer_size_layout_9b46::__front_cap(this as *mut __split_buffer_size_layout_9b46).add(__start);
        __split_buffer_size_layout_9b46::__set_valid_range(this as *mut __split_buffer_size_layout_9b46, begin, begin);
        __split_buffer_size_layout_9b46::__set_capacity(this as *mut __split_buffer_size_layout_9b46, __cap);
    }
}

impl __split_buffer_TypeChecker_c211 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TypeChecker) {
        *(this as *mut __split_buffer_size_layout_6238) = __split_buffer_size_layout_6238::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_3aa3(
                __split_buffer_size_layout_6238::__get_allocator(this as *mut __split_buffer_size_layout_6238),
                __cap,
            );
            __split_buffer_size_layout_6238::__set_data(this as *mut __split_buffer_size_layout_6238, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TypeChecker =
            __split_buffer_size_layout_6238::__front_cap(this as *mut __split_buffer_size_layout_6238).add(__start);
        __split_buffer_size_layout_6238::__set_valid_range(this as *mut __split_buffer_size_layout_6238, begin, begin);
        __split_buffer_size_layout_6238::__set_capacity(this as *mut __split_buffer_size_layout_6238, __cap);
    }
}

impl __split_buffer_TypeConstraint_c88a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TypeConstraint) {
        *(this as *mut __split_buffer_size_layout_9fdb) = __split_buffer_size_layout_9fdb::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_63f8(
                __split_buffer_size_layout_9fdb::__get_allocator(this as *mut __split_buffer_size_layout_9fdb),
                __cap,
            );
            __split_buffer_size_layout_9fdb::__set_data(this as *mut __split_buffer_size_layout_9fdb, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TypeConstraint =
            __split_buffer_size_layout_9fdb::__front_cap(this as *mut __split_buffer_size_layout_9fdb).add(__start);
        __split_buffer_size_layout_9fdb::__set_valid_range(this as *mut __split_buffer_size_layout_9fdb, begin, begin);
        __split_buffer_size_layout_9fdb::__set_capacity(this as *mut __split_buffer_size_layout_9fdb, __cap);
    }
}

impl __split_buffer_90b6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TypeExpression_ptr) {
        *(this as *mut __split_buffer_size_layout_839c) = __split_buffer_size_layout_839c::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_def3(
                __split_buffer_size_layout_839c::__get_allocator(this as *mut __split_buffer_size_layout_839c),
                __cap,
            );
            __split_buffer_size_layout_839c::__set_data(this as *mut __split_buffer_size_layout_839c, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut TypeExpression =
            __split_buffer_size_layout_839c::__front_cap(this as *mut __split_buffer_size_layout_839c).add(__start);
        __split_buffer_size_layout_839c::__set_valid_range(this as *mut __split_buffer_size_layout_839c, begin, begin);
        __split_buffer_size_layout_839c::__set_capacity(this as *mut __split_buffer_size_layout_839c, __cap);
    }
}

impl __split_buffer_TypeswitchCase_dc56 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_TypeswitchCase) {
        *(this as *mut __split_buffer_size_layout_3087) = __split_buffer_size_layout_3087::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_69fd(
                __split_buffer_size_layout_3087::__get_allocator(this as *mut __split_buffer_size_layout_3087),
                __cap,
            );
            __split_buffer_size_layout_3087::__set_data(this as *mut __split_buffer_size_layout_3087, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut TypeswitchCase =
            __split_buffer_size_layout_3087::__front_cap(this as *mut __split_buffer_size_layout_3087).add(__start);
        __split_buffer_size_layout_3087::__set_valid_range(this as *mut __split_buffer_size_layout_3087, begin, begin);
        __split_buffer_size_layout_3087::__set_capacity(this as *mut __split_buffer_size_layout_3087, __cap);
    }
}

impl __split_buffer_Value_ptr_3d50 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Value_ptr) {
        *(this as *mut __split_buffer_size_layout_c901) = __split_buffer_size_layout_c901::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_d89e(
                __split_buffer_size_layout_c901::__get_allocator(this as *mut __split_buffer_size_layout_c901),
                __cap,
            );
            __split_buffer_size_layout_c901::__set_data(this as *mut __split_buffer_size_layout_c901, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut *mut Value =
            __split_buffer_size_layout_c901::__front_cap(this as *mut __split_buffer_size_layout_c901).add(__start);
        __split_buffer_size_layout_c901::__set_valid_range(this as *mut __split_buffer_size_layout_c901, begin, begin);
        __split_buffer_size_layout_c901::__set_capacity(this as *mut __split_buffer_size_layout_c901, __cap);
    }
}

impl __split_buffer_VisitResult_f7bc {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_VisitResult) {
        *(this as *mut __split_buffer_size_layout_a00d) = __split_buffer_size_layout_a00d::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_5921(
                __split_buffer_size_layout_a00d::__get_allocator(this as *mut __split_buffer_size_layout_a00d),
                __cap,
            );
            __split_buffer_size_layout_a00d::__set_data(this as *mut __split_buffer_size_layout_a00d, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut VisitResult =
            __split_buffer_size_layout_a00d::__front_cap(this as *mut __split_buffer_size_layout_a00d).add(__start);
        __split_buffer_size_layout_a00d::__set_valid_range(this as *mut __split_buffer_size_layout_a00d, begin, begin);
        __split_buffer_size_layout_a00d::__set_capacity(this as *mut __split_buffer_size_layout_a00d, __cap);
    }
}

impl __split_buffer_Parameter_b8e8 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_Parameter) {
        *(this as *mut __split_buffer_size_layout_ce14) = __split_buffer_size_layout_ce14::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_1079(
                __split_buffer_size_layout_ce14::__get_allocator(this as *mut __split_buffer_size_layout_ce14),
                __cap,
            );
            __split_buffer_size_layout_ce14::__set_data(this as *mut __split_buffer_size_layout_ce14, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut Function_Parameter =
            __split_buffer_size_layout_ce14::__front_cap(this as *mut __split_buffer_size_layout_ce14).add(__start);
        __split_buffer_size_layout_ce14::__set_valid_range(this as *mut __split_buffer_size_layout_ce14, begin, begin);
        __split_buffer_size_layout_ce14::__set_capacity(this as *mut __split_buffer_size_layout_ce14, __cap);
    }
}

impl __split_buffer_JsonValue_5bd3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator_JsonValue) {
        *(this as *mut __split_buffer_size_layout_f3d5) = __split_buffer_size_layout_f3d5::new(__a);
        if __cap > 0 {
            let allocation = __allocate_at_least_6d5b(
                __split_buffer_size_layout_f3d5::__get_allocator(this as *mut __split_buffer_size_layout_f3d5),
                __cap,
            );
            __split_buffer_size_layout_f3d5::__set_data(this as *mut __split_buffer_size_layout_f3d5, allocation.ptr);
            __cap = allocation.count;
        }
        let begin: *mut JsonValue =
            __split_buffer_size_layout_f3d5::__front_cap(this as *mut __split_buffer_size_layout_f3d5).add(__start);
        __split_buffer_size_layout_f3d5::__set_valid_range(this as *mut __split_buffer_size_layout_f3d5, begin, begin);
        __split_buffer_size_layout_f3d5::__set_capacity(this as *mut __split_buffer_size_layout_f3d5, __cap);
    }
}

impl __split_buffer_d41d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_465a::__front_cap(this as *mut __split_buffer_size_layout_465a).is_null() {
            allocator_traits_allocator_const_JsonObject_ptr::deallocate(
                __split_buffer_size_layout_465a::__get_allocator(this as *mut __split_buffer_size_layout_465a),
                __split_buffer_size_layout_465a::__front_cap(this as *mut __split_buffer_size_layout_465a),
                __split_buffer_size_layout_465a::capacity(this as *const __split_buffer_size_layout_465a),
            );
        }
    }
}

impl __split_buffer_27db {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_3733::__front_cap(this as *mut __split_buffer_size_layout_3733).is_null() {
            allocator_traits_3088::deallocate(
                __split_buffer_size_layout_3733::__get_allocator(this as *mut __split_buffer_size_layout_3733),
                __split_buffer_size_layout_3733::__front_cap(this as *mut __split_buffer_size_layout_3733),
                __split_buffer_size_layout_3733::capacity(this as *const __split_buffer_size_layout_3733),
            );
        }
    }
}

impl __split_buffer_b98a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_81de::__front_cap(this as *mut __split_buffer_size_layout_81de).is_null() {
            allocator_traits_d086::deallocate(
                __split_buffer_size_layout_81de::__get_allocator(this as *mut __split_buffer_size_layout_81de),
                __split_buffer_size_layout_81de::__front_cap(this as *mut __split_buffer_size_layout_81de),
                __split_buffer_size_layout_81de::capacity(this as *const __split_buffer_size_layout_81de),
            );
        }
    }
}

impl __split_buffer_f366 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_78c4::__front_cap(this as *mut __split_buffer_size_layout_78c4).is_null() {
            allocator_traits_allocator_const_ClassType_ptr::deallocate(
                __split_buffer_size_layout_78c4::__get_allocator(this as *mut __split_buffer_size_layout_78c4),
                __split_buffer_size_layout_78c4::__front_cap(this as *mut __split_buffer_size_layout_78c4),
                __split_buffer_size_layout_78c4::capacity(this as *const __split_buffer_size_layout_78c4),
            );
        }
    }
}

impl __split_buffer_8d80 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_269e::__front_cap(this as *mut __split_buffer_size_layout_269e).is_null() {
            allocator_traits_allocator_const_ExternMacro_ptr::deallocate(
                __split_buffer_size_layout_269e::__get_allocator(this as *mut __split_buffer_size_layout_269e),
                __split_buffer_size_layout_269e::__front_cap(this as *mut __split_buffer_size_layout_269e),
                __split_buffer_size_layout_269e::capacity(this as *const __split_buffer_size_layout_269e),
            );
        }
    }
}

impl __split_buffer_const_Item_ptr_caea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_84e5::__front_cap(this as *mut __split_buffer_size_layout_84e5).is_null() {
            allocator_traits_allocator_const_Item_ptr::deallocate(
                __split_buffer_size_layout_84e5::__get_allocator(this as *mut __split_buffer_size_layout_84e5),
                __split_buffer_size_layout_84e5::__front_cap(this as *mut __split_buffer_size_layout_84e5),
                __split_buffer_size_layout_84e5::capacity(this as *const __split_buffer_size_layout_84e5),
            );
        }
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_1c0f::__front_cap(this as *mut __split_buffer_size_layout_1c0f).is_null() {
            allocator_traits_allocator_const_Type_ptr::deallocate(
                __split_buffer_size_layout_1c0f::__get_allocator(this as *mut __split_buffer_size_layout_1c0f),
                __split_buffer_size_layout_1c0f::__front_cap(this as *mut __split_buffer_size_layout_1c0f),
                __split_buffer_size_layout_1c0f::capacity(this as *const __split_buffer_size_layout_1c0f),
            );
        }
    }
}

impl __split_buffer_6307 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_3066::__front_cap(this as *mut __split_buffer_size_layout_3066).is_null() {
            allocator_traits_d24b::deallocate(
                __split_buffer_size_layout_3066::__get_allocator(this as *mut __split_buffer_size_layout_3066),
                __split_buffer_size_layout_3066::__front_cap(this as *mut __split_buffer_size_layout_3066),
                __split_buffer_size_layout_3066::capacity(this as *const __split_buffer_size_layout_3066),
            );
        }
    }
}

impl __split_buffer_c98e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_2232::__front_cap(this as *mut __split_buffer_size_layout_2232).is_null() {
            allocator_traits_allocator_pair_string_JsonValue::deallocate(
                __split_buffer_size_layout_2232::__get_allocator(this as *mut __split_buffer_size_layout_2232),
                __split_buffer_size_layout_2232::__front_cap(this as *mut __split_buffer_size_layout_2232),
                __split_buffer_size_layout_2232::capacity(this as *const __split_buffer_size_layout_2232),
            );
        }
    }
}

impl __split_buffer_50fb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5661::__front_cap(this as *mut __split_buffer_size_layout_5661).is_null() {
            allocator_traits_182f::deallocate(
                __split_buffer_size_layout_5661::__get_allocator(this as *mut __split_buffer_size_layout_5661),
                __split_buffer_size_layout_5661::__front_cap(this as *mut __split_buffer_size_layout_5661),
                __split_buffer_size_layout_5661::capacity(this as *const __split_buffer_size_layout_5661),
            );
        }
    }
}

impl __split_buffer_c685 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_47fb::__front_cap(this as *mut __split_buffer_size_layout_47fb).is_null() {
            allocator_traits_2940::deallocate(
                __split_buffer_size_layout_47fb::__get_allocator(this as *mut __split_buffer_size_layout_47fb),
                __split_buffer_size_layout_47fb::__front_cap(this as *mut __split_buffer_size_layout_47fb),
                __split_buffer_size_layout_47fb::capacity(this as *const __split_buffer_size_layout_47fb),
            );
        }
    }
}

impl __split_buffer_3112 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_bb55::__front_cap(this as *mut __split_buffer_size_layout_bb55).is_null() {
            allocator_traits_ac68::deallocate(
                __split_buffer_size_layout_bb55::__get_allocator(this as *mut __split_buffer_size_layout_bb55),
                __split_buffer_size_layout_bb55::__front_cap(this as *mut __split_buffer_size_layout_bb55),
                __split_buffer_size_layout_bb55::capacity(this as *const __split_buffer_size_layout_bb55),
            );
        }
    }
}

impl __split_buffer_470d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_6b53::__front_cap(this as *mut __split_buffer_size_layout_6b53).is_null() {
            allocator_traits_faab::deallocate(
                __split_buffer_size_layout_6b53::__get_allocator(this as *mut __split_buffer_size_layout_6b53),
                __split_buffer_size_layout_6b53::__front_cap(this as *mut __split_buffer_size_layout_6b53),
                __split_buffer_size_layout_6b53::capacity(this as *const __split_buffer_size_layout_6b53),
            );
        }
    }
}

impl __split_buffer_78ca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_84d2::__front_cap(this as *mut __split_buffer_size_layout_84d2).is_null() {
            allocator_traits_1fc9::deallocate(
                __split_buffer_size_layout_84d2::__get_allocator(this as *mut __split_buffer_size_layout_84d2),
                __split_buffer_size_layout_84d2::__front_cap(this as *mut __split_buffer_size_layout_84d2),
                __split_buffer_size_layout_84d2::capacity(this as *const __split_buffer_size_layout_84d2),
            );
        }
    }
}

impl __split_buffer_8e8b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d7f5::__front_cap(this as *mut __split_buffer_size_layout_d7f5).is_null() {
            allocator_traits_allocator_unique_ptr_AstNode::deallocate(
                __split_buffer_size_layout_d7f5::__get_allocator(this as *mut __split_buffer_size_layout_d7f5),
                __split_buffer_size_layout_d7f5::__front_cap(this as *mut __split_buffer_size_layout_d7f5),
                __split_buffer_size_layout_d7f5::capacity(this as *const __split_buffer_size_layout_d7f5),
            );
        }
    }
}

impl __split_buffer_1500 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0fa1::__front_cap(this as *mut __split_buffer_size_layout_0fa1).is_null() {
            allocator_traits_65ad::deallocate(
                __split_buffer_size_layout_0fa1::__get_allocator(this as *mut __split_buffer_size_layout_0fa1),
                __split_buffer_size_layout_0fa1::__front_cap(this as *mut __split_buffer_size_layout_0fa1),
                __split_buffer_size_layout_0fa1::capacity(this as *const __split_buffer_size_layout_0fa1),
            );
        }
    }
}

impl __split_buffer_e553 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_e019::__front_cap(this as *mut __split_buffer_size_layout_e019).is_null() {
            allocator_traits_7751::deallocate(
                __split_buffer_size_layout_e019::__get_allocator(this as *mut __split_buffer_size_layout_e019),
                __split_buffer_size_layout_e019::__front_cap(this as *mut __split_buffer_size_layout_e019),
                __split_buffer_size_layout_e019::capacity(this as *const __split_buffer_size_layout_e019),
            );
        }
    }
}

impl __split_buffer_85da {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a633::__front_cap(this as *mut __split_buffer_size_layout_a633).is_null() {
            allocator_traits_3b30::deallocate(
                __split_buffer_size_layout_a633::__get_allocator(this as *mut __split_buffer_size_layout_a633),
                __split_buffer_size_layout_a633::__front_cap(this as *mut __split_buffer_size_layout_a633),
                __split_buffer_size_layout_a633::capacity(this as *const __split_buffer_size_layout_a633),
            );
        }
    }
}

impl __split_buffer_d972 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_c04d::__front_cap(this as *mut __split_buffer_size_layout_c04d).is_null() {
            allocator_traits_allocator_unique_ptr_Declarable::deallocate(
                __split_buffer_size_layout_c04d::__get_allocator(this as *mut __split_buffer_size_layout_c04d),
                __split_buffer_size_layout_c04d::__front_cap(this as *mut __split_buffer_size_layout_c04d),
                __split_buffer_size_layout_c04d::capacity(this as *const __split_buffer_size_layout_c04d),
            );
        }
    }
}

impl __split_buffer_7f59 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_c008::__front_cap(this as *mut __split_buffer_size_layout_c008).is_null() {
            allocator_traits_allocator_unique_ptr_Namespace::deallocate(
                __split_buffer_size_layout_c008::__get_allocator(this as *mut __split_buffer_size_layout_c008),
                __split_buffer_size_layout_c008::__front_cap(this as *mut __split_buffer_size_layout_c008),
                __split_buffer_size_layout_c008::capacity(this as *const __split_buffer_size_layout_c008),
            );
        }
    }
}

impl __split_buffer_unique_ptr_Rule_0b9b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ac24::__front_cap(this as *mut __split_buffer_size_layout_ac24).is_null() {
            allocator_traits_allocator_unique_ptr_Rule::deallocate(
                __split_buffer_size_layout_ac24::__get_allocator(this as *mut __split_buffer_size_layout_ac24),
                __split_buffer_size_layout_ac24::__front_cap(this as *mut __split_buffer_size_layout_ac24),
                __split_buffer_size_layout_ac24::capacity(this as *const __split_buffer_size_layout_ac24),
            );
        }
    }
}

impl __split_buffer_ebfd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0e43::__front_cap(this as *mut __split_buffer_size_layout_0e43).is_null() {
            allocator_traits_allocator_unique_ptr_Symbol::deallocate(
                __split_buffer_size_layout_0e43::__get_allocator(this as *mut __split_buffer_size_layout_0e43),
                __split_buffer_size_layout_0e43::__front_cap(this as *mut __split_buffer_size_layout_0e43),
                __split_buffer_size_layout_0e43::capacity(this as *const __split_buffer_size_layout_0e43),
            );
        }
    }
}

impl __split_buffer_unique_ptr_Type_f3a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_cafb::__front_cap(this as *mut __split_buffer_size_layout_cafb).is_null() {
            allocator_traits_allocator_unique_ptr_Type::deallocate(
                __split_buffer_size_layout_cafb::__get_allocator(this as *mut __split_buffer_size_layout_cafb),
                __split_buffer_size_layout_cafb::__front_cap(this as *mut __split_buffer_size_layout_cafb),
                __split_buffer_size_layout_cafb::capacity(this as *const __split_buffer_size_layout_cafb),
            );
        }
    }
}

impl __split_buffer_vector_string_4db7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_b95a::__front_cap(this as *mut __split_buffer_size_layout_b95a).is_null() {
            allocator_traits_allocator_vector_string::deallocate(
                __split_buffer_size_layout_b95a::__get_allocator(this as *mut __split_buffer_size_layout_b95a),
                __split_buffer_size_layout_b95a::__front_cap(this as *mut __split_buffer_size_layout_b95a),
                __split_buffer_size_layout_b95a::capacity(this as *const __split_buffer_size_layout_b95a),
            );
        }
    }
}

impl __split_buffer_fbd9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_93f9::__front_cap(this as *mut __split_buffer_size_layout_93f9).is_null() {
            allocator_traits_allocator_vector_Declaration_ptr::deallocate(
                __split_buffer_size_layout_93f9::__get_allocator(this as *mut __split_buffer_size_layout_93f9),
                __split_buffer_size_layout_93f9::__front_cap(this as *mut __split_buffer_size_layout_93f9),
                __split_buffer_size_layout_93f9::capacity(this as *const __split_buffer_size_layout_93f9),
            );
        }
    }
}

impl __split_buffer_Annotation_5436 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_3f83::__front_cap(this as *mut __split_buffer_size_layout_3f83).is_null() {
            allocator_traits_allocator_Annotation::deallocate(
                __split_buffer_size_layout_3f83::__get_allocator(this as *mut __split_buffer_size_layout_3f83),
                __split_buffer_size_layout_3f83::__front_cap(this as *mut __split_buffer_size_layout_3f83),
                __split_buffer_size_layout_3f83::capacity(this as *const __split_buffer_size_layout_3f83),
            );
        }
    }
}

impl __split_buffer_3559 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_eb8b::__front_cap(this as *mut __split_buffer_size_layout_eb8b).is_null() {
            allocator_traits_allocator_Binding_LocalLabel_ptr::deallocate(
                __split_buffer_size_layout_eb8b::__get_allocator(this as *mut __split_buffer_size_layout_eb8b),
                __split_buffer_size_layout_eb8b::__front_cap(this as *mut __split_buffer_size_layout_eb8b),
                __split_buffer_size_layout_eb8b::capacity(this as *const __split_buffer_size_layout_eb8b),
            );
        }
    }
}

impl __split_buffer_BitField_3401 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_97b6::__front_cap(this as *mut __split_buffer_size_layout_97b6).is_null() {
            allocator_traits_allocator_BitField::deallocate(
                __split_buffer_size_layout_97b6::__get_allocator(this as *mut __split_buffer_size_layout_97b6),
                __split_buffer_size_layout_97b6::__front_cap(this as *mut __split_buffer_size_layout_97b6),
                __split_buffer_size_layout_97b6::capacity(this as *const __split_buffer_size_layout_97b6),
            );
        }
    }
}

impl __split_buffer_f4a4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_de63::__front_cap(this as *mut __split_buffer_size_layout_de63).is_null() {
            allocator_traits_allocator_BitFieldDeclaration::deallocate(
                __split_buffer_size_layout_de63::__get_allocator(this as *mut __split_buffer_size_layout_de63),
                __split_buffer_size_layout_de63::__front_cap(this as *mut __split_buffer_size_layout_de63),
                __split_buffer_size_layout_de63::capacity(this as *const __split_buffer_size_layout_de63),
            );
        }
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_pointer_layout_d925::__front_cap(this as *mut __split_buffer_pointer_layout_d925).is_null() {
            allocator_traits_allocator_Block_ptr_ptr::deallocate(
                __split_buffer_pointer_layout_d925::__get_allocator(this as *mut __split_buffer_pointer_layout_d925),
                __split_buffer_pointer_layout_d925::__front_cap(this as *mut __split_buffer_pointer_layout_d925),
                __split_buffer_pointer_layout_d925::capacity(this as *const __split_buffer_pointer_layout_d925),
            );
        }
    }
}

impl __split_buffer_Block_ptr_8f05 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_6196::__front_cap(this as *mut __split_buffer_size_layout_6196).is_null() {
            allocator_traits_allocator_Block_ptr::deallocate(
                __split_buffer_size_layout_6196::__get_allocator(this as *mut __split_buffer_size_layout_6196),
                __split_buffer_size_layout_6196::__front_cap(this as *mut __split_buffer_size_layout_6196),
                __split_buffer_size_layout_6196::capacity(this as *const __split_buffer_size_layout_6196),
            );
        }
    }
}

impl __split_buffer_Builtin_ptr_f921 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_3a46::__front_cap(this as *mut __split_buffer_size_layout_3a46).is_null() {
            allocator_traits_allocator_Builtin_ptr::deallocate(
                __split_buffer_size_layout_3a46::__get_allocator(this as *mut __split_buffer_size_layout_3a46),
                __split_buffer_size_layout_3a46::__front_cap(this as *mut __split_buffer_size_layout_3a46),
                __split_buffer_size_layout_3a46::capacity(this as *const __split_buffer_size_layout_3a46),
            );
        }
    }
}

impl __split_buffer_7504 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_1150::__front_cap(this as *mut __split_buffer_size_layout_1150).is_null() {
            allocator_traits_allocator_ClassFieldExpression::deallocate(
                __split_buffer_size_layout_1150::__get_allocator(this as *mut __split_buffer_size_layout_1150),
                __split_buffer_size_layout_1150::__front_cap(this as *mut __split_buffer_size_layout_1150),
                __split_buffer_size_layout_1150::capacity(this as *const __split_buffer_size_layout_1150),
            );
        }
    }
}

impl __split_buffer_02ac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5929::__front_cap(this as *mut __split_buffer_size_layout_5929).is_null() {
            allocator_traits_allocator_ConditionalAnnotation::deallocate(
                __split_buffer_size_layout_5929::__get_allocator(this as *mut __split_buffer_size_layout_5929),
                __split_buffer_size_layout_5929::__front_cap(this as *mut __split_buffer_size_layout_5929),
                __split_buffer_size_layout_5929::capacity(this as *const __split_buffer_size_layout_5929),
            );
        }
    }
}

impl __split_buffer_Declarable_ptr_3431 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_39ae::__front_cap(this as *mut __split_buffer_size_layout_39ae).is_null() {
            allocator_traits_allocator_Declarable_ptr::deallocate(
                __split_buffer_size_layout_39ae::__get_allocator(this as *mut __split_buffer_size_layout_39ae),
                __split_buffer_size_layout_39ae::__front_cap(this as *mut __split_buffer_size_layout_39ae),
                __split_buffer_size_layout_39ae::capacity(this as *const __split_buffer_size_layout_39ae),
            );
        }
    }
}

impl __split_buffer_Declaration_ptr_b1fd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_caff::__front_cap(this as *mut __split_buffer_size_layout_caff).is_null() {
            allocator_traits_allocator_Declaration_ptr::deallocate(
                __split_buffer_size_layout_caff::__get_allocator(this as *mut __split_buffer_size_layout_caff),
                __split_buffer_size_layout_caff::__front_cap(this as *mut __split_buffer_size_layout_caff),
                __split_buffer_size_layout_caff::capacity(this as *const __split_buffer_size_layout_caff),
            );
        }
    }
}

impl __split_buffer_9e25 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_1092::__front_cap(this as *mut __split_buffer_size_layout_1092).is_null() {
            allocator_traits_allocator_DefinitionLocation::deallocate(
                __split_buffer_size_layout_1092::__get_allocator(this as *mut __split_buffer_size_layout_1092),
                __split_buffer_size_layout_1092::__front_cap(this as *mut __split_buffer_size_layout_1092),
                __split_buffer_size_layout_1092::capacity(this as *const __split_buffer_size_layout_1092),
            );
        }
    }
}

impl __split_buffer_EnumDescription_4f31 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_05c1::__front_cap(this as *mut __split_buffer_size_layout_05c1).is_null() {
            allocator_traits_allocator_EnumDescription::deallocate(
                __split_buffer_size_layout_05c1::__get_allocator(this as *mut __split_buffer_size_layout_05c1),
                __split_buffer_size_layout_05c1::__front_cap(this as *mut __split_buffer_size_layout_05c1),
                __split_buffer_size_layout_05c1::capacity(this as *const __split_buffer_size_layout_05c1),
            );
        }
    }
}

impl __split_buffer_Entry_fb97 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_662f::__front_cap(this as *mut __split_buffer_size_layout_662f).is_null() {
            allocator_traits_allocator_Entry::deallocate(
                __split_buffer_size_layout_662f::__get_allocator(this as *mut __split_buffer_size_layout_662f),
                __split_buffer_size_layout_662f::__front_cap(this as *mut __split_buffer_size_layout_662f),
                __split_buffer_size_layout_662f::capacity(this as *const __split_buffer_size_layout_662f),
            );
        }
    }
}

impl __split_buffer_EnumEntry_2e1e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_56bd::__front_cap(this as *mut __split_buffer_size_layout_56bd).is_null() {
            allocator_traits_allocator_EnumEntry::deallocate(
                __split_buffer_size_layout_56bd::__get_allocator(this as *mut __split_buffer_size_layout_56bd),
                __split_buffer_size_layout_56bd::__front_cap(this as *mut __split_buffer_size_layout_56bd),
                __split_buffer_size_layout_56bd::capacity(this as *const __split_buffer_size_layout_56bd),
            );
        }
    }
}

impl __split_buffer_Expression_ptr_a4b1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_f717::__front_cap(this as *mut __split_buffer_size_layout_f717).is_null() {
            allocator_traits_allocator_Expression_ptr::deallocate(
                __split_buffer_size_layout_f717::__get_allocator(this as *mut __split_buffer_size_layout_f717),
                __split_buffer_size_layout_f717::__front_cap(this as *mut __split_buffer_size_layout_f717),
                __split_buffer_size_layout_f717::capacity(this as *const __split_buffer_size_layout_f717),
            );
        }
    }
}

impl __split_buffer_Field_3beb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_d14c::__front_cap(this as *mut __split_buffer_size_layout_d14c).is_null() {
            allocator_traits_allocator_Field::deallocate(
                __split_buffer_size_layout_d14c::__get_allocator(this as *mut __split_buffer_size_layout_d14c),
                __split_buffer_size_layout_d14c::__front_cap(this as *mut __split_buffer_size_layout_d14c),
                __split_buffer_size_layout_d14c::capacity(this as *const __split_buffer_size_layout_d14c),
            );
        }
    }
}

impl __split_buffer_b0dd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5860::__front_cap(this as *mut __split_buffer_size_layout_5860).is_null() {
            allocator_traits_allocator_GenericCallable_ptr::deallocate(
                __split_buffer_size_layout_5860::__get_allocator(this as *mut __split_buffer_size_layout_5860),
                __split_buffer_size_layout_5860::__front_cap(this as *mut __split_buffer_size_layout_5860),
                __split_buffer_size_layout_5860::capacity(this as *const __split_buffer_size_layout_5860),
            );
        }
    }
}

impl __split_buffer_GenericParameter_8df6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_726a::__front_cap(this as *mut __split_buffer_size_layout_726a).is_null() {
            allocator_traits_allocator_GenericParameter::deallocate(
                __split_buffer_size_layout_726a::__get_allocator(this as *mut __split_buffer_size_layout_726a),
                __split_buffer_size_layout_726a::__front_cap(this as *mut __split_buffer_size_layout_726a),
                __split_buffer_size_layout_726a::capacity(this as *const __split_buffer_size_layout_726a),
            );
        }
    }
}

impl __split_buffer_GenericType_ptr_136b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0eff::__front_cap(this as *mut __split_buffer_size_layout_0eff).is_null() {
            allocator_traits_allocator_GenericType_ptr::deallocate(
                __split_buffer_size_layout_0eff::__get_allocator(this as *mut __split_buffer_size_layout_0eff),
                __split_buffer_size_layout_0eff::__front_cap(this as *mut __split_buffer_size_layout_0eff),
                __split_buffer_size_layout_0eff::capacity(this as *const __split_buffer_size_layout_0eff),
            );
        }
    }
}

impl __split_buffer_cdc8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_0254::__front_cap(this as *mut __split_buffer_size_layout_0254).is_null() {
            allocator_traits_allocator_KytheInlineMetadata::deallocate(
                __split_buffer_size_layout_0254::__get_allocator(this as *mut __split_buffer_size_layout_0254),
                __split_buffer_size_layout_0254::__front_cap(this as *mut __split_buffer_size_layout_0254),
                __split_buffer_size_layout_0254::capacity(this as *const __split_buffer_size_layout_0254),
            );
        }
    }
}

impl __split_buffer_Identifier_ptr_2308 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_e357::__front_cap(this as *mut __split_buffer_size_layout_e357).is_null() {
            allocator_traits_allocator_Identifier_ptr::deallocate(
                __split_buffer_size_layout_e357::__get_allocator(this as *mut __split_buffer_size_layout_e357),
                __split_buffer_size_layout_e357::__front_cap(this as *mut __split_buffer_size_layout_e357),
                __split_buffer_size_layout_e357::capacity(this as *const __split_buffer_size_layout_e357),
            );
        }
    }
}

impl __split_buffer_Instruction_d9f4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5ad0::__front_cap(this as *mut __split_buffer_size_layout_5ad0).is_null() {
            allocator_traits_allocator_Instruction::deallocate(
                __split_buffer_size_layout_5ad0::__get_allocator(this as *mut __split_buffer_size_layout_5ad0),
                __split_buffer_size_layout_5ad0::__front_cap(this as *mut __split_buffer_size_layout_5ad0),
                __split_buffer_size_layout_5ad0::capacity(this as *const __split_buffer_size_layout_5ad0),
            );
        }
    }
}

impl __split_buffer_Item_f332 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_76cd::__front_cap(this as *mut __split_buffer_size_layout_76cd).is_null() {
            allocator_traits_allocator_Item::deallocate(
                __split_buffer_size_layout_76cd::__get_allocator(this as *mut __split_buffer_size_layout_76cd),
                __split_buffer_size_layout_76cd::__front_cap(this as *mut __split_buffer_size_layout_76cd),
                __split_buffer_size_layout_76cd::capacity(this as *const __split_buffer_size_layout_76cd),
            );
        }
    }
}

impl __split_buffer_LabelAndTypes_4671 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7aaa::__front_cap(this as *mut __split_buffer_size_layout_7aaa).is_null() {
            allocator_traits_allocator_LabelAndTypes::deallocate(
                __split_buffer_size_layout_7aaa::__get_allocator(this as *mut __split_buffer_size_layout_7aaa),
                __split_buffer_size_layout_7aaa::__front_cap(this as *mut __split_buffer_size_layout_7aaa),
                __split_buffer_size_layout_7aaa::capacity(this as *const __split_buffer_size_layout_7aaa),
            );
        }
    }
}

impl __split_buffer_LabelDeclaration_a540 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_2ffe::__front_cap(this as *mut __split_buffer_size_layout_2ffe).is_null() {
            allocator_traits_allocator_LabelDeclaration::deallocate(
                __split_buffer_size_layout_2ffe::__get_allocator(this as *mut __split_buffer_size_layout_2ffe),
                __split_buffer_size_layout_2ffe::__front_cap(this as *mut __split_buffer_size_layout_2ffe),
                __split_buffer_size_layout_2ffe::capacity(this as *const __split_buffer_size_layout_2ffe),
            );
        }
    }
}

impl __split_buffer_Macro_ptr_5070 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_39a3::__front_cap(this as *mut __split_buffer_size_layout_39a3).is_null() {
            allocator_traits_allocator_Macro_ptr::deallocate(
                __split_buffer_size_layout_39a3::__get_allocator(this as *mut __split_buffer_size_layout_39a3),
                __split_buffer_size_layout_39a3::__front_cap(this as *mut __split_buffer_size_layout_39a3),
                __split_buffer_size_layout_39a3::capacity(this as *const __split_buffer_size_layout_39a3),
            );
        }
    }
}

impl __split_buffer_MatchedInput_27e1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_794c::__front_cap(this as *mut __split_buffer_size_layout_794c).is_null() {
            allocator_traits_allocator_MatchedInput::deallocate(
                __split_buffer_size_layout_794c::__get_allocator(this as *mut __split_buffer_size_layout_794c),
                __split_buffer_size_layout_794c::__front_cap(this as *mut __split_buffer_size_layout_794c),
                __split_buffer_size_layout_794c::capacity(this as *const __split_buffer_size_layout_794c),
            );
        }
    }
}

impl __split_buffer_Method_ptr_7350 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_c292::__front_cap(this as *mut __split_buffer_size_layout_c292).is_null() {
            allocator_traits_allocator_Method_ptr::deallocate(
                __split_buffer_size_layout_c292::__get_allocator(this as *mut __split_buffer_size_layout_c292),
                __split_buffer_size_layout_c292::__front_cap(this as *mut __split_buffer_size_layout_c292),
                __split_buffer_size_layout_c292::capacity(this as *const __split_buffer_size_layout_c292),
            );
        }
    }
}

impl __split_buffer_cc5b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_776f::__front_cap(this as *mut __split_buffer_size_layout_776f).is_null() {
            allocator_traits_allocator_NameAndExpression::deallocate(
                __split_buffer_size_layout_776f::__get_allocator(this as *mut __split_buffer_size_layout_776f),
                __split_buffer_size_layout_776f::__front_cap(this as *mut __split_buffer_size_layout_776f),
                __split_buffer_size_layout_776f::capacity(this as *const __split_buffer_size_layout_776f),
            );
        }
    }
}

impl __split_buffer_c51d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5e94::__front_cap(this as *mut __split_buffer_size_layout_5e94).is_null() {
            allocator_traits_allocator_NameAndTypeExpression::deallocate(
                __split_buffer_size_layout_5e94::__get_allocator(this as *mut __split_buffer_size_layout_5e94),
                __split_buffer_size_layout_5e94::__front_cap(this as *mut __split_buffer_size_layout_5e94),
                __split_buffer_size_layout_5e94::capacity(this as *const __split_buffer_size_layout_5e94),
            );
        }
    }
}

impl __split_buffer_Namespace_ptr_85ed {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_8e14::__front_cap(this as *mut __split_buffer_size_layout_8e14).is_null() {
            allocator_traits_allocator_Namespace_ptr::deallocate(
                __split_buffer_size_layout_8e14::__get_allocator(this as *mut __split_buffer_size_layout_8e14),
                __split_buffer_size_layout_8e14::__front_cap(this as *mut __split_buffer_size_layout_8e14),
                __split_buffer_size_layout_8e14::capacity(this as *const __split_buffer_size_layout_8e14),
            );
        }
    }
}

impl __split_buffer_ObjectSlotKind_dde7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_e353::__front_cap(this as *mut __split_buffer_size_layout_e353).is_null() {
            allocator_traits_allocator_ObjectSlotKind::deallocate(
                __split_buffer_size_layout_e353::__get_allocator(this as *mut __split_buffer_size_layout_e353),
                __split_buffer_size_layout_e353::__front_cap(this as *mut __split_buffer_size_layout_e353),
                __split_buffer_size_layout_e353::capacity(this as *const __split_buffer_size_layout_e353),
            );
        }
    }
}

impl __split_buffer_ParseResult_637d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7fc1::__front_cap(this as *mut __split_buffer_size_layout_7fc1).is_null() {
            allocator_traits_allocator_ParseResult::deallocate(
                __split_buffer_size_layout_7fc1::__get_allocator(this as *mut __split_buffer_size_layout_7fc1),
                __split_buffer_size_layout_7fc1::__front_cap(this as *mut __split_buffer_size_layout_7fc1),
                __split_buffer_size_layout_7fc1::capacity(this as *const __split_buffer_size_layout_7fc1),
            );
        }
    }
}

impl __split_buffer_9f83 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_f30a::__front_cap(this as *mut __split_buffer_size_layout_f30a).is_null() {
            allocator_traits_allocator_RuntimeFunction_ptr::deallocate(
                __split_buffer_size_layout_f30a::__get_allocator(this as *mut __split_buffer_size_layout_f30a),
                __split_buffer_size_layout_f30a::__front_cap(this as *mut __split_buffer_size_layout_f30a),
                __split_buffer_size_layout_f30a::capacity(this as *const __split_buffer_size_layout_f30a),
            );
        }
    }
}

impl __split_buffer_Signature_f588 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_5f2e::__front_cap(this as *mut __split_buffer_size_layout_5f2e).is_null() {
            allocator_traits_allocator_Signature::deallocate(
                __split_buffer_size_layout_5f2e::__get_allocator(this as *mut __split_buffer_size_layout_5f2e),
                __split_buffer_size_layout_5f2e::__front_cap(this as *mut __split_buffer_size_layout_5f2e),
                __split_buffer_size_layout_5f2e::capacity(this as *const __split_buffer_size_layout_5f2e),
            );
        }
    }
}

impl __split_buffer_SourceId_3837 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_b18e::__front_cap(this as *mut __split_buffer_size_layout_b18e).is_null() {
            allocator_traits_allocator_SourceId::deallocate(
                __split_buffer_size_layout_b18e::__get_allocator(this as *mut __split_buffer_size_layout_b18e),
                __split_buffer_size_layout_b18e::__front_cap(this as *mut __split_buffer_size_layout_b18e),
                __split_buffer_size_layout_b18e::capacity(this as *const __split_buffer_size_layout_b18e),
            );
        }
    }
}

impl __split_buffer_SourcePosition_145a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7ae8::__front_cap(this as *mut __split_buffer_size_layout_7ae8).is_null() {
            allocator_traits_allocator_SourcePosition::deallocate(
                __split_buffer_size_layout_7ae8::__get_allocator(this as *mut __split_buffer_size_layout_7ae8),
                __split_buffer_size_layout_7ae8::__front_cap(this as *mut __split_buffer_size_layout_7ae8),
                __split_buffer_size_layout_7ae8::capacity(this as *const __split_buffer_size_layout_7ae8),
            );
        }
    }
}

impl __split_buffer_Statement_ptr_c2fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_6971::__front_cap(this as *mut __split_buffer_size_layout_6971).is_null() {
            allocator_traits_allocator_Statement_ptr::deallocate(
                __split_buffer_size_layout_6971::__get_allocator(this as *mut __split_buffer_size_layout_6971),
                __split_buffer_size_layout_6971::__front_cap(this as *mut __split_buffer_size_layout_6971),
                __split_buffer_size_layout_6971::capacity(this as *const __split_buffer_size_layout_6971),
            );
        }
    }
}

impl __split_buffer_bcac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ec21::__front_cap(this as *mut __split_buffer_size_layout_ec21).is_null() {
            allocator_traits_allocator_StructFieldExpression::deallocate(
                __split_buffer_size_layout_ec21::__get_allocator(this as *mut __split_buffer_size_layout_ec21),
                __split_buffer_size_layout_ec21::__front_cap(this as *mut __split_buffer_size_layout_ec21),
                __split_buffer_size_layout_ec21::capacity(this as *const __split_buffer_size_layout_ec21),
            );
        }
    }
}

impl __split_buffer_Symbol_ptr_6ea3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_b8d1::__front_cap(this as *mut __split_buffer_size_layout_b8d1).is_null() {
            allocator_traits_allocator_Symbol_ptr::deallocate(
                __split_buffer_size_layout_b8d1::__get_allocator(this as *mut __split_buffer_size_layout_b8d1),
                __split_buffer_size_layout_b8d1::__front_cap(this as *mut __split_buffer_size_layout_b8d1),
                __split_buffer_size_layout_b8d1::capacity(this as *const __split_buffer_size_layout_b8d1),
            );
        }
    }
}

impl __split_buffer_TorqueMessage_2cca {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_b980::__front_cap(this as *mut __split_buffer_size_layout_b980).is_null() {
            allocator_traits_allocator_TorqueMessage::__Cr_deallocate_allocator_TorqueMessage_ref_TorqueMessage_ptr_u_12707(__split_buffer_size_layout_b980::__get_allocator(this as *mut __split_buffer_size_layout_b980), __split_buffer_size_layout_b980::__front_cap(this as *mut __split_buffer_size_layout_b980), __split_buffer_size_layout_b980::capacity(this as *const __split_buffer_size_layout_b980));
        }
    }
}

impl __split_buffer_TryHandler_ptr_aa26 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_7b2c::__front_cap(this as *mut __split_buffer_size_layout_7b2c).is_null() {
            allocator_traits_allocator_TryHandler_ptr::deallocate(
                __split_buffer_size_layout_7b2c::__get_allocator(this as *mut __split_buffer_size_layout_7b2c),
                __split_buffer_size_layout_7b2c::__front_cap(this as *mut __split_buffer_size_layout_7b2c),
                __split_buffer_size_layout_7b2c::capacity(this as *const __split_buffer_size_layout_7b2c),
            );
        }
    }
}

impl __split_buffer_TypeAlias_ptr_2a6e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_9b46::__front_cap(this as *mut __split_buffer_size_layout_9b46).is_null() {
            allocator_traits_allocator_TypeAlias_ptr::deallocate(
                __split_buffer_size_layout_9b46::__get_allocator(this as *mut __split_buffer_size_layout_9b46),
                __split_buffer_size_layout_9b46::__front_cap(this as *mut __split_buffer_size_layout_9b46),
                __split_buffer_size_layout_9b46::capacity(this as *const __split_buffer_size_layout_9b46),
            );
        }
    }
}

impl __split_buffer_TypeChecker_c211 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_6238::__front_cap(this as *mut __split_buffer_size_layout_6238).is_null() {
            allocator_traits_allocator_TypeChecker::deallocate(
                __split_buffer_size_layout_6238::__get_allocator(this as *mut __split_buffer_size_layout_6238),
                __split_buffer_size_layout_6238::__front_cap(this as *mut __split_buffer_size_layout_6238),
                __split_buffer_size_layout_6238::capacity(this as *const __split_buffer_size_layout_6238),
            );
        }
    }
}

impl __split_buffer_TypeConstraint_c88a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_9fdb::__front_cap(this as *mut __split_buffer_size_layout_9fdb).is_null() {
            allocator_traits_allocator_TypeConstraint::deallocate(
                __split_buffer_size_layout_9fdb::__get_allocator(this as *mut __split_buffer_size_layout_9fdb),
                __split_buffer_size_layout_9fdb::__front_cap(this as *mut __split_buffer_size_layout_9fdb),
                __split_buffer_size_layout_9fdb::capacity(this as *const __split_buffer_size_layout_9fdb),
            );
        }
    }
}

impl __split_buffer_90b6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_839c::__front_cap(this as *mut __split_buffer_size_layout_839c).is_null() {
            allocator_traits_allocator_TypeExpression_ptr::deallocate(
                __split_buffer_size_layout_839c::__get_allocator(this as *mut __split_buffer_size_layout_839c),
                __split_buffer_size_layout_839c::__front_cap(this as *mut __split_buffer_size_layout_839c),
                __split_buffer_size_layout_839c::capacity(this as *const __split_buffer_size_layout_839c),
            );
        }
    }
}

impl __split_buffer_TypeswitchCase_dc56 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_3087::__front_cap(this as *mut __split_buffer_size_layout_3087).is_null() {
            allocator_traits_allocator_TypeswitchCase::deallocate(
                __split_buffer_size_layout_3087::__get_allocator(this as *mut __split_buffer_size_layout_3087),
                __split_buffer_size_layout_3087::__front_cap(this as *mut __split_buffer_size_layout_3087),
                __split_buffer_size_layout_3087::capacity(this as *const __split_buffer_size_layout_3087),
            );
        }
    }
}

impl __split_buffer_Value_ptr_3d50 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_c901::__front_cap(this as *mut __split_buffer_size_layout_c901).is_null() {
            allocator_traits_allocator_Value_ptr::deallocate(
                __split_buffer_size_layout_c901::__get_allocator(this as *mut __split_buffer_size_layout_c901),
                __split_buffer_size_layout_c901::__front_cap(this as *mut __split_buffer_size_layout_c901),
                __split_buffer_size_layout_c901::capacity(this as *const __split_buffer_size_layout_c901),
            );
        }
    }
}

impl __split_buffer_VisitResult_f7bc {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_a00d::__front_cap(this as *mut __split_buffer_size_layout_a00d).is_null() {
            allocator_traits_allocator_VisitResult::deallocate(
                __split_buffer_size_layout_a00d::__get_allocator(this as *mut __split_buffer_size_layout_a00d),
                __split_buffer_size_layout_a00d::__front_cap(this as *mut __split_buffer_size_layout_a00d),
                __split_buffer_size_layout_a00d::capacity(this as *const __split_buffer_size_layout_a00d),
            );
        }
    }
}

impl __split_buffer_Parameter_b8e8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_ce14::__front_cap(this as *mut __split_buffer_size_layout_ce14).is_null() {
            allocator_traits_allocator_Parameter::deallocate(
                __split_buffer_size_layout_ce14::__get_allocator(this as *mut __split_buffer_size_layout_ce14),
                __split_buffer_size_layout_ce14::__front_cap(this as *mut __split_buffer_size_layout_ce14),
                __split_buffer_size_layout_ce14::capacity(this as *const __split_buffer_size_layout_ce14),
            );
        }
    }
}

impl __split_buffer_JsonValue_5bd3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Self::clear(this);
        if !__split_buffer_size_layout_f3d5::__front_cap(this as *mut __split_buffer_size_layout_f3d5).is_null() {
            allocator_traits_allocator_JsonValue::deallocate(
                __split_buffer_size_layout_f3d5::__get_allocator(this as *mut __split_buffer_size_layout_f3d5),
                __split_buffer_size_layout_f3d5::__front_cap(this as *mut __split_buffer_size_layout_f3d5),
                __split_buffer_size_layout_f3d5::capacity(this as *const __split_buffer_size_layout_f3d5),
            );
        }
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_emplace_front_string_ptr_ref_string_ptr_ref_919_20a8e(
        this: *mut Self,
        __args: *mut *mut string,
    ) {
        if __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_daa5d(
            this as *const __split_buffer_pointer_layout_1e63,
        ) == 0
        {
            let end =
                __split_buffer_pointer_layout_1e63::__Cr_end_e8361(this as *mut __split_buffer_pointer_layout_1e63);
            if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_2dbde(
                this as *const __split_buffer_pointer_layout_1e63,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_2dbde(
                    this as *const __split_buffer_pointer_layout_1e63,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut string = end.offset(d);
                __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_83188(
                    this as *mut __split_buffer_pointer_layout_1e63,
                    move_backward_string_ptr_ptr_string_ptr_ptr(
                        __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(
                            this as *mut __split_buffer_pointer_layout_1e63,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_e39ed(
                        this as *const __split_buffer_pointer_layout_1e63,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ptr_ref_7db5b(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_1432b(&raw mut t, move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_826ea(__split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63)), move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_826ea(end));
                __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_cea36(this as *mut __split_buffer_pointer_layout_1e63, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_ref_0_allocator_string_ptr_ref_string_ptr_ptr_string__5f902(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(__split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63).sub(1)), *__args);
        __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_usize_c4454(
            this as *mut __split_buffer_pointer_layout_1e63,
            __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63)
                .sub(1),
            __split_buffer_pointer_layout_1e63::__Cr_size_const_47261(
                this as *const __split_buffer_pointer_layout_1e63,
            )
            .wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_front_string_ptr_string_ptr_ref_919_881e3(this: *mut Self, __args: *mut *mut string) {
        if __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_daa5d(
            this as *const __split_buffer_pointer_layout_1e63,
        ) == 0
        {
            let end =
                __split_buffer_pointer_layout_1e63::__Cr_end_e8361(this as *mut __split_buffer_pointer_layout_1e63);
            if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_2dbde(
                this as *const __split_buffer_pointer_layout_1e63,
            ) > 0
            {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d = __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_2dbde(
                    this as *const __split_buffer_pointer_layout_1e63,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut string = end.offset(d);
                __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_83188(
                    this as *mut __split_buffer_pointer_layout_1e63,
                    move_backward_string_ptr_ptr_string_ptr_ptr(
                        __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(
                            this as *mut __split_buffer_pointer_layout_1e63,
                        ),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_e39ed(
                        this as *const __split_buffer_pointer_layout_1e63,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ptr_ref_7db5b(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_1432b(&raw mut t, move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_826ea(__split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63)), move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_826ea(end));
                __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_cea36(this as *mut __split_buffer_pointer_layout_1e63, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_0_allocator_string_ptr_ref_string_ptr_ptr_string__422ef(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(__split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63).sub(1)), *__args);
        __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_usize_c4454(
            this as *mut __split_buffer_pointer_layout_1e63,
            __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63)
                .sub(1),
            __split_buffer_pointer_layout_1e63::__Cr_size_const_47261(
                this as *const __split_buffer_pointer_layout_1e63,
            )
            .wrapping_add(1),
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn emplace_front_Block_ptr_ptr_ref(this: *mut Self, __args: *mut *mut *mut Block) {
        if __split_buffer_pointer_layout_d925::__front_spare(this as *const __split_buffer_pointer_layout_d925) == 0 {
            let end = __split_buffer_pointer_layout_d925::end(this as *mut __split_buffer_pointer_layout_d925);
            if __split_buffer_pointer_layout_d925::__back_spare(this as *const __split_buffer_pointer_layout_d925) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_d925::__back_spare(this as *const __split_buffer_pointer_layout_d925)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut *mut Block = end.offset(d);
                __split_buffer_pointer_layout_d925::__set_valid_range_Block_ptr_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_d925,
                    move_backward_8139(
                        __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_d925::capacity(
                        this as *const __split_buffer_pointer_layout_d925,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_d925::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_d925,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_089c(
                    &raw mut t,
                    move_iterator_Block_ptr_ptr_ptr::new(__split_buffer_pointer_layout_d925::begin(
                        this as *mut __split_buffer_pointer_layout_d925,
                    )),
                    move_iterator_Block_ptr_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_d925::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_d925,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Block_ptr_ptr::construct_Block_ptr_ptr_fbd0(
            *__split_buffer_pointer_layout_d925::__get_allocator(this as *mut __split_buffer_pointer_layout_d925),
            __to_address_Block_ptr_ptr(
                __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925).sub(1),
            ),
            *__args,
        );
        __split_buffer_pointer_layout_d925::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_d925,
            __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925).sub(1),
            __split_buffer_pointer_layout_d925::size(this as *const __split_buffer_pointer_layout_d925).wrapping_add(1),
        );
    }

    #[inline]
    pub unsafe fn emplace_front_Block_ptr_ptr(this: *mut Self, __args: *mut *mut *mut Block) {
        if __split_buffer_pointer_layout_d925::__front_spare(this as *const __split_buffer_pointer_layout_d925) == 0 {
            let end = __split_buffer_pointer_layout_d925::end(this as *mut __split_buffer_pointer_layout_d925);
            if __split_buffer_pointer_layout_d925::__back_spare(this as *const __split_buffer_pointer_layout_d925) > 0 {
                // The elements are pressed up against the front of the buffer: we need to move them back a
                // little bit to make `emplace_front` have amortised O(1) complexity.
                let mut d =
                    __split_buffer_pointer_layout_d925::__back_spare(this as *const __split_buffer_pointer_layout_d925)
                        as isize;
                d = d.wrapping_add(1) / 2;
                let new_end: *mut *mut *mut Block = end.offset(d);
                __split_buffer_pointer_layout_d925::__set_valid_range_Block_ptr_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_d925,
                    move_backward_8139(
                        __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925),
                        end,
                        new_end,
                    ),
                    new_end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_d925::capacity(
                        this as *const __split_buffer_pointer_layout_d925,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c.wrapping_add(3) / 4,
                    *__split_buffer_pointer_layout_d925::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_d925,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_089c(
                    &raw mut t,
                    move_iterator_Block_ptr_ptr_ptr::new(__split_buffer_pointer_layout_d925::begin(
                        this as *mut __split_buffer_pointer_layout_d925,
                    )),
                    move_iterator_Block_ptr_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_d925::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_d925,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Block_ptr_ptr::construct_Block_ptr_ptr_Block_ptr_ptr_0(
            *__split_buffer_pointer_layout_d925::__get_allocator(this as *mut __split_buffer_pointer_layout_d925),
            __to_address_Block_ptr_ptr(
                __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925).sub(1),
            ),
            *__args,
        );
        __split_buffer_pointer_layout_d925::__set_valid_range(
            this as *mut __split_buffer_pointer_layout_d925,
            __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925).sub(1),
            __split_buffer_pointer_layout_d925::size(this as *const __split_buffer_pointer_layout_d925).wrapping_add(1),
        );
    }
}

impl __split_buffer_d41d {
    #[inline]
    pub unsafe fn emplace_back_JsonObject_ptr_ref(this: *mut Self, __args: *const *const JsonObject) {
        let mut end = __split_buffer_size_layout_465a::end(this as *mut __split_buffer_size_layout_465a);
        if __split_buffer_size_layout_465a::__back_spare(this as *const __split_buffer_size_layout_465a) == 0 {
            if __split_buffer_size_layout_465a::__front_spare(this as *const __split_buffer_size_layout_465a) > 0 {
                let mut d =
                    __split_buffer_size_layout_465a::__front_spare(this as *const __split_buffer_size_layout_465a)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__3eb2(
                    __split_buffer_size_layout_465a::begin(this as *mut __split_buffer_size_layout_465a),
                    end,
                    __split_buffer_size_layout_465a::begin(this as *mut __split_buffer_size_layout_465a)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_465a::__set_valid_range(
                    this as *mut __split_buffer_size_layout_465a,
                    __split_buffer_size_layout_465a::begin(this as *mut __split_buffer_size_layout_465a)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_465a::capacity(
                        this as *const __split_buffer_size_layout_465a,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_465a::__get_allocator(this as *mut __split_buffer_size_layout_465a),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_333a(
                    &raw mut t,
                    move_iterator_JsonObject_ptr_ptr::new(__split_buffer_size_layout_465a::begin(
                        this as *mut __split_buffer_size_layout_465a,
                    )),
                    move_iterator_JsonObject_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_465a::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_465a,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_const_JsonObject_ptr::construct_c466(
            *__split_buffer_size_layout_465a::__get_allocator(this as *mut __split_buffer_size_layout_465a),
            __Cr___to_address_const_JsonObject_ptr_JsonObject_ptr_ptr_141_590e6(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_465a::__set_sentinel(this as *mut __split_buffer_size_layout_465a, end);
    }
}

impl __split_buffer_const_Type_ptr_ef15 {
    #[inline]
    pub unsafe fn emplace_back_const_Type_ptr(this: *mut Self, __args: *mut *const Type) {
        let mut end = __split_buffer_size_layout_1c0f::end(this as *mut __split_buffer_size_layout_1c0f);
        if __split_buffer_size_layout_1c0f::__back_spare(this as *const __split_buffer_size_layout_1c0f) == 0 {
            if __split_buffer_size_layout_1c0f::__front_spare(this as *const __split_buffer_size_layout_1c0f) > 0 {
                let mut d =
                    __split_buffer_size_layout_1c0f::__front_spare(this as *const __split_buffer_size_layout_1c0f)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__Type_ptr_ptr_Type_ptr_ptr(
                    __split_buffer_size_layout_1c0f::begin(this as *mut __split_buffer_size_layout_1c0f),
                    end,
                    __split_buffer_size_layout_1c0f::begin(this as *mut __split_buffer_size_layout_1c0f)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_1c0f::__set_valid_range(
                    this as *mut __split_buffer_size_layout_1c0f,
                    __split_buffer_size_layout_1c0f::begin(this as *mut __split_buffer_size_layout_1c0f)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_1c0f::capacity(
                        this as *const __split_buffer_size_layout_1c0f,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_1c0f::__get_allocator(this as *mut __split_buffer_size_layout_1c0f),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_move_iterator_Type_ptr_ptr_0(
                    &raw mut t,
                    move_iterator_Type_ptr_ptr::new(__split_buffer_size_layout_1c0f::begin(
                        this as *mut __split_buffer_size_layout_1c0f,
                    )),
                    move_iterator_Type_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_1c0f::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_1c0f,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_const_Type_ptr::construct_const_Type_ptr_const_Type_ptr_0(
            *__split_buffer_size_layout_1c0f::__get_allocator(this as *mut __split_buffer_size_layout_1c0f),
            __Cr___to_address_const_Type_ptr_Type_ptr_ptr_141_dcb69(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1c0f::__set_sentinel(this as *mut __split_buffer_size_layout_1c0f, end);
    }
}

impl __split_buffer_string_ptr_3201 {
    #[inline]
    pub unsafe fn __Cr_emplace_back_string_ptr_ref_string_ptr_ref_943_6eb4f(this: *mut Self, __args: *mut *mut string) {
        let mut end =
            __split_buffer_pointer_layout_1e63::__Cr_end_e8361(this as *mut __split_buffer_pointer_layout_1e63);
        if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_2dbde(
            this as *const __split_buffer_pointer_layout_1e63,
        ) == 0
        {
            if __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_daa5d(
                this as *const __split_buffer_pointer_layout_1e63,
            ) > 0
            {
                let mut d = __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_daa5d(
                    this as *const __split_buffer_pointer_layout_1e63,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__string_ptr_ptr_string_ptr_ptr(
                    __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                    end,
                    __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_83188(
                    this as *mut __split_buffer_pointer_layout_1e63,
                    __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_e39ed(
                        this as *const __split_buffer_pointer_layout_1e63,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ptr_ref_7db5b(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_1432b(&raw mut t, move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_826ea(__split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63)), move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_826ea(end));
                __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_cea36(this as *mut __split_buffer_pointer_layout_1e63, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_ref_0_allocator_string_ptr_ref_string_ptr_ptr_string__5f902(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(end), *__args);
        end = end.add(1);
        __split_buffer_pointer_layout_1e63::__Cr___set_sentinel_string_ptr_ptr_d2287(
            this as *mut __split_buffer_pointer_layout_1e63,
            end,
        );
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_ptr_string_ptr_ref_943_05558(this: *mut Self, __args: *mut *mut string) {
        let mut end =
            __split_buffer_pointer_layout_1e63::__Cr_end_e8361(this as *mut __split_buffer_pointer_layout_1e63);
        if __split_buffer_pointer_layout_1e63::__Cr___back_spare_const_2dbde(
            this as *const __split_buffer_pointer_layout_1e63,
        ) == 0
        {
            if __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_daa5d(
                this as *const __split_buffer_pointer_layout_1e63,
            ) > 0
            {
                let mut d = __split_buffer_pointer_layout_1e63::__Cr___front_spare_const_daa5d(
                    this as *const __split_buffer_pointer_layout_1e63,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__string_ptr_ptr_string_ptr_ptr(
                    __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                    end,
                    __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_1e63::__Cr___set_valid_range_string_ptr_ptr_string_ptr_ptr_83188(
                    this as *mut __split_buffer_pointer_layout_1e63,
                    __split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_1e63::__Cr_capacity_const_e39ed(
                        this as *const __split_buffer_pointer_layout_1e63,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ptr_ref_7db5b(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(
                        this as *mut __split_buffer_pointer_layout_1e63,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_ptr_0_move_iterator_string_ptr_ptr_move_iterator_stri_1432b(&raw mut t, move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_826ea(__split_buffer_pointer_layout_1e63::__Cr_begin_bc6c6(this as *mut __split_buffer_pointer_layout_1e63)), move_iterator_string_ptr_ptr::__Cr_new_string_ptr_ptr_826ea(end));
                __split_buffer_pointer_layout_1e63::__Cr___swap_without_allocator___split_buffer_pointer_layout_1e63_ref_cea36(this as *mut __split_buffer_pointer_layout_1e63, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string_ptr::__Cr_construct_string_ptr_string_ptr_0_allocator_string_ptr_ref_string_ptr_ptr_string__422ef(*__split_buffer_pointer_layout_1e63::__Cr___get_allocator_69745(this as *mut __split_buffer_pointer_layout_1e63), __to_address_string_ptr(end), *__args);
        end = end.add(1);
        __split_buffer_pointer_layout_1e63::__Cr___set_sentinel_string_ptr_ptr_d2287(
            this as *mut __split_buffer_pointer_layout_1e63,
            end,
        );
    }
}

impl __split_buffer_string_a8b6 {
    #[inline]
    pub unsafe fn __Cr_emplace_back_string_string_ref_943_15ce6(this: *mut Self, __args: *mut string) {
        let mut end = __split_buffer_size_layout_fe78::__Cr_end_7bf85(this as *mut __split_buffer_size_layout_fe78);
        if __split_buffer_size_layout_fe78::__Cr___back_spare_const_241ec(
            this as *const __split_buffer_size_layout_fe78,
        ) == 0
        {
            if __split_buffer_size_layout_fe78::__Cr___front_spare_const_8471a(
                this as *const __split_buffer_size_layout_fe78,
            ) > 0
            {
                let mut d = __split_buffer_size_layout_fe78::__Cr___front_spare_const_8471a(
                    this as *const __split_buffer_size_layout_fe78,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__string_ptr_string_ptr(
                    __split_buffer_size_layout_fe78::__Cr_begin_0ad0e(this as *mut __split_buffer_size_layout_fe78),
                    end,
                    __split_buffer_size_layout_fe78::__Cr_begin_0ad0e(this as *mut __split_buffer_size_layout_fe78)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_fe78::__Cr___set_valid_range_string_ptr_string_ptr_8c5b7(
                    this as *mut __split_buffer_size_layout_fe78,
                    __split_buffer_size_layout_fe78::__Cr_begin_0ad0e(this as *mut __split_buffer_size_layout_fe78)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_fe78::__Cr_capacity_const_387f4(
                        this as *const __split_buffer_size_layout_fe78,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::__Cr_ctor_usize_usize_allocator_string_ref_4f531(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_fe78::__Cr___get_allocator_7a28c(
                        this as *mut __split_buffer_size_layout_fe78,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__Cr___construct_at_end_move_iterator_string_ptr_0_move_iterator_string_ptr_move_iterator_string_p_93214(&raw mut t, move_iterator_string_ptr::__Cr_new_string_ptr_c438f(__split_buffer_size_layout_fe78::__Cr_begin_0ad0e(this as *mut __split_buffer_size_layout_fe78)), move_iterator_string_ptr::__Cr_new_string_ptr_c438f(end));
                __split_buffer_size_layout_fe78::__Cr___swap_without_allocator___split_buffer_size_layout_fe78_ref_4033f(this as *mut __split_buffer_size_layout_fe78, &raw mut t.base);
            }
        }
        allocator_traits_allocator_string::__Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_fa6d3(*__split_buffer_size_layout_fe78::__Cr___get_allocator_7a28c(this as *mut __split_buffer_size_layout_fe78), __to_address_string(end), __args);
        end = end.add(1);
        __split_buffer_size_layout_fe78::__Cr___set_sentinel_string_ptr_773ac(
            this as *mut __split_buffer_size_layout_fe78,
            end,
        );
    }
}

impl __split_buffer_Block_ptr_ptr_7b24 {
    #[inline]
    pub unsafe fn emplace_back_Block_ptr_ptr_ref(this: *mut Self, __args: *mut *mut *mut Block) {
        let mut end = __split_buffer_pointer_layout_d925::end(this as *mut __split_buffer_pointer_layout_d925);
        if __split_buffer_pointer_layout_d925::__back_spare(this as *const __split_buffer_pointer_layout_d925) == 0 {
            if __split_buffer_pointer_layout_d925::__front_spare(this as *const __split_buffer_pointer_layout_d925) > 0
            {
                let mut d = __split_buffer_pointer_layout_d925::__front_spare(
                    this as *const __split_buffer_pointer_layout_d925,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__f592(
                    __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925),
                    end,
                    __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_d925::__set_valid_range_Block_ptr_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_d925,
                    __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_d925::capacity(
                        this as *const __split_buffer_pointer_layout_d925,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_d925::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_d925,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_089c(
                    &raw mut t,
                    move_iterator_Block_ptr_ptr_ptr::new(__split_buffer_pointer_layout_d925::begin(
                        this as *mut __split_buffer_pointer_layout_d925,
                    )),
                    move_iterator_Block_ptr_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_d925::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_d925,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Block_ptr_ptr::construct_Block_ptr_ptr_fbd0(
            *__split_buffer_pointer_layout_d925::__get_allocator(this as *mut __split_buffer_pointer_layout_d925),
            __to_address_Block_ptr_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout_d925::__set_sentinel(this as *mut __split_buffer_pointer_layout_d925, end);
    }

    #[inline]
    pub unsafe fn emplace_back_Block_ptr_ptr(this: *mut Self, __args: *mut *mut *mut Block) {
        let mut end = __split_buffer_pointer_layout_d925::end(this as *mut __split_buffer_pointer_layout_d925);
        if __split_buffer_pointer_layout_d925::__back_spare(this as *const __split_buffer_pointer_layout_d925) == 0 {
            if __split_buffer_pointer_layout_d925::__front_spare(this as *const __split_buffer_pointer_layout_d925) > 0
            {
                let mut d = __split_buffer_pointer_layout_d925::__front_spare(
                    this as *const __split_buffer_pointer_layout_d925,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move__f592(
                    __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925),
                    end,
                    __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_pointer_layout_d925::__set_valid_range_Block_ptr_ptr_ptr(
                    this as *mut __split_buffer_pointer_layout_d925,
                    __split_buffer_pointer_layout_d925::begin(this as *mut __split_buffer_pointer_layout_d925)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_pointer_layout_d925::capacity(
                        this as *const __split_buffer_pointer_layout_d925,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_pointer_layout_d925::__get_allocator(
                        this as *mut __split_buffer_pointer_layout_d925,
                    ),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_089c(
                    &raw mut t,
                    move_iterator_Block_ptr_ptr_ptr::new(__split_buffer_pointer_layout_d925::begin(
                        this as *mut __split_buffer_pointer_layout_d925,
                    )),
                    move_iterator_Block_ptr_ptr_ptr::new(end),
                );
                __split_buffer_pointer_layout_d925::__swap_without_allocator(
                    this as *mut __split_buffer_pointer_layout_d925,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Block_ptr_ptr::construct_Block_ptr_ptr_Block_ptr_ptr_0(
            *__split_buffer_pointer_layout_d925::__get_allocator(this as *mut __split_buffer_pointer_layout_d925),
            __to_address_Block_ptr_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_pointer_layout_d925::__set_sentinel(this as *mut __split_buffer_pointer_layout_d925, end);
    }
}

impl __split_buffer_Identifier_ptr_2308 {
    #[inline]
    pub unsafe fn emplace_back_Identifier_ptr(this: *mut Self, __args: *mut *mut Identifier) {
        let mut end = __split_buffer_size_layout_e357::end(this as *mut __split_buffer_size_layout_e357);
        if __split_buffer_size_layout_e357::__back_spare(this as *const __split_buffer_size_layout_e357) == 0 {
            if __split_buffer_size_layout_e357::__front_spare(this as *const __split_buffer_size_layout_e357) > 0 {
                let mut d =
                    __split_buffer_size_layout_e357::__front_spare(this as *const __split_buffer_size_layout_e357)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move__f63f(
                    __split_buffer_size_layout_e357::begin(this as *mut __split_buffer_size_layout_e357),
                    end,
                    __split_buffer_size_layout_e357::begin(this as *mut __split_buffer_size_layout_e357)
                        .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout_e357::__set_valid_range(
                    this as *mut __split_buffer_size_layout_e357,
                    __split_buffer_size_layout_e357::begin(this as *mut __split_buffer_size_layout_e357)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout_e357::capacity(
                        this as *const __split_buffer_size_layout_e357,
                    ))
                    .max(1);
                let mut t = rt::room!(Self);
                Self::ctor(
                    &raw mut t,
                    c,
                    c / 4,
                    *__split_buffer_size_layout_e357::__get_allocator(this as *mut __split_buffer_size_layout_e357),
                );
                let ___t = rt::guard(&raw mut t);
                Self::__construct_at_end_b50d(
                    &raw mut t,
                    move_iterator_Identifier_ptr_ptr::new(__split_buffer_size_layout_e357::begin(
                        this as *mut __split_buffer_size_layout_e357,
                    )),
                    move_iterator_Identifier_ptr_ptr::new(end),
                );
                __split_buffer_size_layout_e357::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout_e357,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits_allocator_Identifier_ptr::construct_Identifier_ptr_Identifier_ptr_0(
            *__split_buffer_size_layout_e357::__get_allocator(this as *mut __split_buffer_size_layout_e357),
            __to_address_Identifier_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e357::__set_sentinel(this as *mut __split_buffer_size_layout_e357, end);
    }
}
