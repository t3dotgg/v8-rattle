// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator.h

use crate::lib::__hash_table::{
    __hash_node_459f, __hash_node_5ff8, __hash_node_9506, __hash_node_base_5e66, __hash_node_base_9383,
    __hash_node_base___hash_node_string_void_ptr_ptr, __hash_node_base_db03, __hash_node_string_void_ptr,
};
use crate::lib::__memory::allocator::{
    allocator_0e5e, allocator_13de, allocator_28b7, allocator_2c4f, allocator_3095, allocator_3c13, allocator_9476,
    allocator___hash_node_string_void_ptr, allocator___tree_node_string_void_ptr, allocator_a829, allocator_adf1,
    allocator_i8, allocator_pair_string_string, allocator_string, allocator_string_ptr, allocator_usize,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_30de, allocator_traits_3d58, allocator_traits_5304, allocator_traits_5957, allocator_traits_7034,
    allocator_traits_70da, allocator_traits_77e5, allocator_traits_a5a6, allocator_traits_a8ed,
    allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string,
    allocator_traits_allocator_string_ptr, allocator_traits_allocator_usize, allocator_traits_b7ad,
    allocator_traits_eb5f,
};
use crate::lib::__new::exceptions::__throw_bad_array_new_length;
use crate::lib::__tree::{__tree_node_2ade, __tree_node_7f6d, __tree_node_string_void_ptr};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__hash_table::{
    __hash_node_0053, __hash_node_0906, __hash_node_0dda, __hash_node_0f90, __hash_node_2dd3, __hash_node_30c1,
    __hash_node_3120, __hash_node_57fd, __hash_node_8139, __hash_node_8859, __hash_node_Block_ptr_void_ptr,
    __hash_node_BuiltinPointerType_void_ptr, __hash_node_UnionType_void_ptr, __hash_node_base_0385,
    __hash_node_base_1db0, __hash_node_base_3f9f, __hash_node_base_57c6, __hash_node_base_5ed9, __hash_node_base_6e6e,
    __hash_node_base_889a, __hash_node_base_8b6f, __hash_node_base_92e5, __hash_node_base_9947, __hash_node_base_afdb,
    __hash_node_base_b6af, __hash_node_base_c57a, __hash_node_base_d0b8, __hash_node_base_d60a, __hash_node_base_deba,
    __hash_node_base_e817, __hash_node_base_f157, __hash_node_const_ClassType_ptr_void_ptr,
    __hash_node_const_Macro_ptr_void_ptr, __hash_node_d4ca, __hash_node_ed6e, __hash_node_f7c6,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_04c6, allocator_traits_06d9, allocator_traits_09db, allocator_traits_09ec, allocator_traits_0a89,
    allocator_traits_133e, allocator_traits_14c6, allocator_traits_182f, allocator_traits_1b31, allocator_traits_1cd9,
    allocator_traits_1fc9, allocator_traits_214a, allocator_traits_22f4, allocator_traits_2940, allocator_traits_2c9e,
    allocator_traits_3088, allocator_traits_3276, allocator_traits_3326, allocator_traits_3401, allocator_traits_3413,
    allocator_traits_342b, allocator_traits_3448, allocator_traits_359d, allocator_traits_3b30, allocator_traits_3bac,
    allocator_traits_3df7, allocator_traits_428d, allocator_traits_446c, allocator_traits_4491, allocator_traits_46d2,
    allocator_traits_4906, allocator_traits_4d1f, allocator_traits_53d4, allocator_traits_65ad, allocator_traits_6a5a,
    allocator_traits_6daf, allocator_traits_6e03, allocator_traits_73ed, allocator_traits_7751, allocator_traits_7c07,
    allocator_traits_8ed2, allocator_traits_9095, allocator_traits_940a, allocator_traits_941a, allocator_traits_9458,
    allocator_traits_a1c7, allocator_traits_ac68, allocator_traits_ae01, allocator_traits_allocator_Annotation,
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
    allocator_traits_allocator_Symbol_ptr, allocator_traits_allocator_TemplateParameter,
    allocator_traits_allocator_TorqueMessage, allocator_traits_allocator_TryHandler_ptr,
    allocator_traits_allocator_TypeAlias_ptr, allocator_traits_allocator_TypeChecker,
    allocator_traits_allocator_TypeConstraint, allocator_traits_allocator_TypeExpression_ptr,
    allocator_traits_allocator_TypeswitchCase, allocator_traits_allocator_Value_ptr,
    allocator_traits_allocator_VisitResult, allocator_traits_allocator_const_ClassType_ptr,
    allocator_traits_allocator_const_ExternMacro_ptr, allocator_traits_allocator_const_Item_ptr,
    allocator_traits_allocator_const_JsonObject_ptr, allocator_traits_allocator_const_Type_ptr,
    allocator_traits_allocator_pair_string_JsonValue, allocator_traits_allocator_unique_ptr_AstNode,
    allocator_traits_allocator_unique_ptr_Declarable, allocator_traits_allocator_unique_ptr_Namespace,
    allocator_traits_allocator_unique_ptr_Rule, allocator_traits_allocator_unique_ptr_Symbol,
    allocator_traits_allocator_unique_ptr_Type, allocator_traits_allocator_vector_Declaration_ptr,
    allocator_traits_allocator_vector_string, allocator_traits_b079, allocator_traits_be25, allocator_traits_c1c6,
    allocator_traits_c460, allocator_traits_c849, allocator_traits_c916, allocator_traits_c9ca, allocator_traits_caf8,
    allocator_traits_cc9e, allocator_traits_cd13, allocator_traits_cdeb, allocator_traits_ceed, allocator_traits_d086,
    allocator_traits_d24b, allocator_traits_d7e2, allocator_traits_dfb6, allocator_traits_e17f, allocator_traits_e229,
    allocator_traits_e3e8, allocator_traits_e50a, allocator_traits_e922, allocator_traits_ec0f, allocator_traits_f049,
    allocator_traits_f8bd, allocator_traits_faab, allocator_traits_fcf9, allocator_traits_fe48, allocator_traits_ff93,
};
use crate::src::torque::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_ca6a;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__new::allocate::{
    __Cr___libcpp_allocate_ed19___element_count_usize_35_3ed19,
    __Cr___libcpp_allocate_ed19___element_count_usize_35_fed19, __libcpp_allocate_0109, __libcpp_allocate_0be9,
    __libcpp_allocate_0ec0, __libcpp_allocate_20a3, __libcpp_allocate_21aa, __libcpp_allocate_292d,
    __libcpp_allocate_29ae, __libcpp_allocate_2ceb, __libcpp_allocate_30b1, __libcpp_allocate_33c5,
    __libcpp_allocate_3e42, __libcpp_allocate_3eca, __libcpp_allocate_4a53, __libcpp_allocate_4f2a,
    __libcpp_allocate_4ff9, __libcpp_allocate_5097, __libcpp_allocate_50bc, __libcpp_allocate_5145,
    __libcpp_allocate_524d, __libcpp_allocate_58d1, __libcpp_allocate_5d57, __libcpp_allocate_625d,
    __libcpp_allocate_64f8, __libcpp_allocate_659f, __libcpp_allocate_65be, __libcpp_allocate_65bf,
    __libcpp_allocate_664f, __libcpp_allocate_6ab2, __libcpp_allocate_6ef5, __libcpp_allocate_70c5,
    __libcpp_allocate_76d1, __libcpp_allocate_7720, __libcpp_allocate_7bf0, __libcpp_allocate_8205,
    __libcpp_allocate_8a8b, __libcpp_allocate_8f93, __libcpp_allocate_9217, __libcpp_allocate_96c0,
    __libcpp_allocate_97b6, __libcpp_allocate_9812, __libcpp_allocate_998f, __libcpp_allocate_99a4,
    __libcpp_allocate_9e36, __libcpp_allocate_9f91, __libcpp_allocate_Annotation,
    __libcpp_allocate_Binding_LocalLabel_ptr, __libcpp_allocate_BitField, __libcpp_allocate_BitFieldDeclaration,
    __libcpp_allocate_Block_ptr, __libcpp_allocate_Block_ptr_ptr, __libcpp_allocate_Builtin_ptr,
    __libcpp_allocate_ClassFieldExpression, __libcpp_allocate_ConditionalAnnotation, __libcpp_allocate_Declarable_ptr,
    __libcpp_allocate_Declaration_ptr, __libcpp_allocate_DefinitionLocation, __libcpp_allocate_Entry,
    __libcpp_allocate_EnumDescription, __libcpp_allocate_EnumEntry, __libcpp_allocate_Expression_ptr,
    __libcpp_allocate_Field, __libcpp_allocate_GenericCallable_ptr, __libcpp_allocate_GenericParameter,
    __libcpp_allocate_GenericType_ptr, __libcpp_allocate_Identifier_ptr, __libcpp_allocate_Instruction,
    __libcpp_allocate_Item, __libcpp_allocate_JsonValue, __libcpp_allocate_KytheInlineMetadata,
    __libcpp_allocate_LabelAndTypes, __libcpp_allocate_LabelDeclaration, __libcpp_allocate_Macro_ptr,
    __libcpp_allocate_MatchedInput, __libcpp_allocate_Method_ptr, __libcpp_allocate_NameAndExpression,
    __libcpp_allocate_NameAndTypeExpression, __libcpp_allocate_Namespace_ptr, __libcpp_allocate_ObjectSlotKind,
    __libcpp_allocate_Parameter, __libcpp_allocate_ParseResult, __libcpp_allocate_RuntimeFunction_ptr,
    __libcpp_allocate_Signature, __libcpp_allocate_SourceId, __libcpp_allocate_SourcePosition,
    __libcpp_allocate_Statement_ptr, __libcpp_allocate_StructFieldExpression, __libcpp_allocate_Symbol_ptr,
    __libcpp_allocate_TemplateParameter, __libcpp_allocate_TorqueMessage, __libcpp_allocate_TryHandler_ptr,
    __libcpp_allocate_TypeAlias_ptr, __libcpp_allocate_TypeChecker, __libcpp_allocate_TypeConstraint,
    __libcpp_allocate_TypeExpression_ptr, __libcpp_allocate_TypeswitchCase, __libcpp_allocate_Value_ptr,
    __libcpp_allocate_VisitResult, __libcpp_allocate___hash_node_Block_ptr_void_ptr,
    __libcpp_allocate___hash_node_UnionType_void_ptr, __libcpp_allocate___hash_node_string_void_ptr,
    __libcpp_allocate___list_node_Block_void_ptr, __libcpp_allocate___tree_node_CppInclude_void_ptr,
    __libcpp_allocate___tree_node_SourceId_void_ptr, __libcpp_allocate___tree_node_string_void_ptr,
    __libcpp_allocate_a487, __libcpp_allocate_a63c, __libcpp_allocate_a68b, __libcpp_allocate_a9cd,
    __libcpp_allocate_ac3e, __libcpp_allocate_adf7, __libcpp_allocate_af5e, __libcpp_allocate_bc28,
    __libcpp_allocate_bd1e, __libcpp_allocate_bf15, __libcpp_allocate_c1ff, __libcpp_allocate_c74f,
    __libcpp_allocate_ca02, __libcpp_allocate_cc3f, __libcpp_allocate_ccff, __libcpp_allocate_const_AggregateType_ptr,
    __libcpp_allocate_const_BuiltinPointerType_ptr, __libcpp_allocate_const_ClassType_ptr,
    __libcpp_allocate_const_ExternMacro_ptr, __libcpp_allocate_const_Item_ptr, __libcpp_allocate_const_JsonObject_ptr,
    __libcpp_allocate_const_Type_ptr, __libcpp_allocate_d49a, __libcpp_allocate_d8cf, __libcpp_allocate_dabb,
    __libcpp_allocate_dbad, __libcpp_allocate_dcb0, __libcpp_allocate_e358, __libcpp_allocate_e442,
    __libcpp_allocate_f9b4, __libcpp_allocate_fe28, __libcpp_allocate_optional_const_Type_ptr,
    __libcpp_allocate_pair_GenericCallable_ptr_string, __libcpp_allocate_pair_TorqueMacro_ptr_SourceId,
    __libcpp_allocate_pair_string_JsonValue, __libcpp_allocate_pair_string_string, __libcpp_allocate_string,
    __libcpp_allocate_string_ptr, __libcpp_allocate_unique_ptr_AggregateType, __libcpp_allocate_unique_ptr_AstNode,
    __libcpp_allocate_unique_ptr_Binding_LocalLabel, __libcpp_allocate_unique_ptr_Binding_LocalValue,
    __libcpp_allocate_unique_ptr_BitFieldStructType, __libcpp_allocate_unique_ptr_Declarable,
    __libcpp_allocate_unique_ptr_InstanceTypeTree, __libcpp_allocate_unique_ptr_Namespace,
    __libcpp_allocate_unique_ptr_Rule, __libcpp_allocate_unique_ptr_Symbol, __libcpp_allocate_unique_ptr_Type,
    __libcpp_allocate_usize, __libcpp_allocate_vector_Declaration_ptr, __libcpp_allocate_vector_string,
    __libcpp_deallocate_105b, __libcpp_deallocate_10c4, __libcpp_deallocate_115d, __libcpp_deallocate_1ea9,
    __libcpp_deallocate_1ff5, __libcpp_deallocate_22f2, __libcpp_deallocate_2800, __libcpp_deallocate_2cba,
    __libcpp_deallocate_2f20, __libcpp_deallocate_2f86, __libcpp_deallocate_31cd, __libcpp_deallocate_3205,
    __libcpp_deallocate_3222, __libcpp_deallocate_3275, __libcpp_deallocate_32d4, __libcpp_deallocate_35c6,
    __libcpp_deallocate_36d3, __libcpp_deallocate_3b7b, __libcpp_deallocate_3c58, __libcpp_deallocate_3d7c,
    __libcpp_deallocate_3e84, __libcpp_deallocate_4343, __libcpp_deallocate_44ea, __libcpp_deallocate_4502,
    __libcpp_deallocate_4825, __libcpp_deallocate_4b7d, __libcpp_deallocate_6e9a, __libcpp_deallocate_6ffa,
    __libcpp_deallocate_7321, __libcpp_deallocate_7485, __libcpp_deallocate_749b, __libcpp_deallocate_75c8,
    __libcpp_deallocate_7636, __libcpp_deallocate_7d70, __libcpp_deallocate_7fd2, __libcpp_deallocate_827b,
    __libcpp_deallocate_86ca, __libcpp_deallocate_91af, __libcpp_deallocate_93f7, __libcpp_deallocate_967a,
    __libcpp_deallocate_9868, __libcpp_deallocate_993d, __libcpp_deallocate_9e89, __libcpp_deallocate_Annotation,
    __libcpp_deallocate_Binding_LocalLabel_ptr, __libcpp_deallocate_BitField, __libcpp_deallocate_BitFieldDeclaration,
    __libcpp_deallocate_Block_ptr, __libcpp_deallocate_Block_ptr_ptr, __libcpp_deallocate_Builtin_ptr,
    __libcpp_deallocate_ClassFieldExpression, __libcpp_deallocate_ConditionalAnnotation,
    __libcpp_deallocate_Declarable_ptr, __libcpp_deallocate_Declaration_ptr, __libcpp_deallocate_DefinitionLocation,
    __libcpp_deallocate_Entry, __libcpp_deallocate_EnumDescription, __libcpp_deallocate_EnumEntry,
    __libcpp_deallocate_Expression_ptr, __libcpp_deallocate_Field, __libcpp_deallocate_GenericCallable_ptr,
    __libcpp_deallocate_GenericParameter, __libcpp_deallocate_GenericType_ptr, __libcpp_deallocate_Identifier_ptr,
    __libcpp_deallocate_Instruction, __libcpp_deallocate_Item, __libcpp_deallocate_JsonValue,
    __libcpp_deallocate_KytheInlineMetadata, __libcpp_deallocate_LabelAndTypes, __libcpp_deallocate_LabelDeclaration,
    __libcpp_deallocate_Macro_ptr, __libcpp_deallocate_MatchedInput, __libcpp_deallocate_Method_ptr,
    __libcpp_deallocate_NameAndExpression, __libcpp_deallocate_NameAndTypeExpression,
    __libcpp_deallocate_Namespace_ptr, __libcpp_deallocate_ObjectSlotKind, __libcpp_deallocate_Parameter,
    __libcpp_deallocate_ParseResult, __libcpp_deallocate_RuntimeFunction_ptr, __libcpp_deallocate_Signature,
    __libcpp_deallocate_SourceId, __libcpp_deallocate_SourcePosition, __libcpp_deallocate_Statement_ptr,
    __libcpp_deallocate_StructFieldExpression, __libcpp_deallocate_Symbol_ptr, __libcpp_deallocate_TemplateParameter,
    __libcpp_deallocate_TorqueMessage, __libcpp_deallocate_TryHandler_ptr, __libcpp_deallocate_TypeAlias_ptr,
    __libcpp_deallocate_TypeChecker, __libcpp_deallocate_TypeConstraint, __libcpp_deallocate_TypeExpression_ptr,
    __libcpp_deallocate_TypeswitchCase, __libcpp_deallocate_Value_ptr, __libcpp_deallocate_VisitResult,
    __libcpp_deallocate___hash_node_Block_ptr_void_ptr, __libcpp_deallocate___hash_node_UnionType_void_ptr,
    __libcpp_deallocate___list_node_Block_void_ptr, __libcpp_deallocate___tree_node_CppInclude_void_ptr,
    __libcpp_deallocate___tree_node_SourceId_void_ptr, __libcpp_deallocate_a0df, __libcpp_deallocate_ae49,
    __libcpp_deallocate_b81c, __libcpp_deallocate_ba82, __libcpp_deallocate_bc62, __libcpp_deallocate_bce8,
    __libcpp_deallocate_c07e, __libcpp_deallocate_c4ca, __libcpp_deallocate_c4e5, __libcpp_deallocate_c6c1,
    __libcpp_deallocate_c832, __libcpp_deallocate_c89d, __libcpp_deallocate_ca40, __libcpp_deallocate_ce72,
    __libcpp_deallocate_cfc5, __libcpp_deallocate_const_AggregateType_ptr,
    __libcpp_deallocate_const_BuiltinPointerType_ptr, __libcpp_deallocate_const_ClassType_ptr,
    __libcpp_deallocate_const_ExternMacro_ptr, __libcpp_deallocate_const_Item_ptr,
    __libcpp_deallocate_const_JsonObject_ptr, __libcpp_deallocate_const_Type_ptr, __libcpp_deallocate_d73d,
    __libcpp_deallocate_d797, __libcpp_deallocate_da1c, __libcpp_deallocate_e2b4, __libcpp_deallocate_e879,
    __libcpp_deallocate_e965, __libcpp_deallocate_ec0d, __libcpp_deallocate_f87e,
    __libcpp_deallocate_optional_const_Type_ptr, __libcpp_deallocate_pair_GenericCallable_ptr_string,
    __libcpp_deallocate_pair_TorqueMacro_ptr_SourceId, __libcpp_deallocate_pair_string_JsonValue,
    __libcpp_deallocate_unique_ptr_AggregateType, __libcpp_deallocate_unique_ptr_AstNode,
    __libcpp_deallocate_unique_ptr_Binding_LocalLabel, __libcpp_deallocate_unique_ptr_Binding_LocalValue,
    __libcpp_deallocate_unique_ptr_BitFieldStructType, __libcpp_deallocate_unique_ptr_Declarable,
    __libcpp_deallocate_unique_ptr_InstanceTypeTree, __libcpp_deallocate_unique_ptr_Namespace,
    __libcpp_deallocate_unique_ptr_Rule, __libcpp_deallocate_unique_ptr_Symbol, __libcpp_deallocate_unique_ptr_Type,
    __libcpp_deallocate_vector_Declaration_ptr, __libcpp_deallocate_vector_string,
};
use crate::src::torque::copies::lib::__optional::optional::optional_const_Type_ptr;
use crate::src::torque::copies::lib::__tree::{
    __tree_node_0463, __tree_node_087f, __tree_node_0a9b, __tree_node_154f, __tree_node_327a, __tree_node_4225,
    __tree_node_5506, __tree_node_626b, __tree_node_6fc0, __tree_node_81d5, __tree_node_9539,
    __tree_node_CppInclude_void_ptr, __tree_node_SourceId_void_ptr, __tree_node_SourcePosition_void_ptr,
    __tree_node___value_type_fn_Symbol_void_ptr, __tree_node_a8af, __tree_node_c194, __tree_node_c5c5,
    __tree_node_c7d7, __tree_node_const_Item_ptr_void_ptr, __tree_node_const_Type_ptr_void_ptr, __tree_node_d861,
    __tree_node_dac4, __tree_node_db3d, __tree_node_e12c, __tree_node_e233, __tree_node_ebfa, __tree_node_ef39,
    __tree_node_f607,
};
use crate::src::torque::copies::lib::__utility::pair::{
    pair_61bd, pair_GenericCallable_ptr_string, pair_SourcePosition_SourcePosition, pair_TorqueMacro_ptr_SourceId,
    pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__vector::vector::vector_Declaration_ptr;
use crate::src::torque::copies::lib::list::__list_node_Block_void_ptr;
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
pub struct allocator_const_JsonObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_AggregateType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_BuiltinPointerType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_ClassType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_ExternMacro_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Item_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_const_Type_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5322 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_aeae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fa56 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9ae8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5d46 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8ea8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4e65 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a5f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a10f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_617b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e4eb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d05e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cab2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4602 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9344 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_Block_ptr_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9202 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___hash_node_UnionType_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c9cb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ca71 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_a2f3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f322 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fc92 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1edc {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6849 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f0b0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_aecf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e981 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_1d30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ed76 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fe2a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_42b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_05f1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b5c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_2df5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_16e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___list_node_Block_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_de51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_299f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cbad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_574c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_143e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_59ae {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4721 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_c36b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9528 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_200e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_9929 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_8968 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_eb67 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_f9d7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3112 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4b7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e28e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_b8d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4e6e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_fda3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_cbf4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_293a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_5e07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_d43d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_4da8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_3a15 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6006 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_CppInclude_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator___tree_node_SourceId_void_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e41d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_optional_const_Type_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_e390 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_string_JsonValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_GenericCallable_ptr_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_6962 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_pair_TorqueMacro_ptr_SourceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_InstanceTypeTree {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_AggregateType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_AstNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Binding_LocalLabel {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Binding_LocalValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_BitFieldStructType {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Declarable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Namespace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Rule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Symbol {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_unique_ptr_Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_vector_Declaration_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Annotation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Binding_LocalLabel_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BitField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_BitFieldDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Block_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Builtin_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ClassFieldExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ConditionalAnnotation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Declarable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Declaration_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_DefinitionLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Entry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EnumDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_EnumEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Field {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GenericCallable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GenericParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_GenericType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_KytheInlineMetadata {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Identifier_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Instruction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Item {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LabelAndTypes {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LabelDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_LocationReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Macro_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_MatchedInput {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Method_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NameAndExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_NameAndTypeExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Namespace_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ObjectSlotKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_ParseResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_RuntimeFunction_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Signature {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SourceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_SourcePosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_StructFieldExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Symbol_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TorqueMessage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TryHandler_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TypeAlias_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TypeChecker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TypeConstraint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TypeExpression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TypeswitchCase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Value_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_VisitResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_Parameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_TemplateParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_JsonValue {
    pub _empty: u8,
}

impl allocator_de51 {
    #[inline]
    pub unsafe fn new_LocationReference(p1: allocator_LocationReference) -> Self { Self { _empty: 0 } }
}

impl allocator_e390 {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_Item {
    #[inline]
    pub unsafe fn new_i8(p1: allocator_i8) -> Self { Self { _empty: 0 } }
}

impl allocator_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const JsonObject {
        if __n > allocator_traits_allocator_const_JsonObject_ptr::max_size_allocator_const_JsonObject_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_const_JsonObject_ptr(__n, align_of::<*const JsonObject>())
    }
}

impl allocator_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const AggregateType {
        if __n > allocator_traits_3088::max_size_c13b(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_const_AggregateType_ptr(__n, align_of::<*const AggregateType>())
    }
}

impl allocator_const_BuiltinPointerType_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const BuiltinPointerType {
        if __n > allocator_traits_d086::max_size_89b1(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_const_BuiltinPointerType_ptr(__n, align_of::<*const BuiltinPointerType>())
    }
}

impl allocator_const_ClassType_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const ClassType {
        if __n > allocator_traits_allocator_const_ClassType_ptr::max_size_allocator_const_ClassType_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_const_ClassType_ptr(__n, align_of::<*const ClassType>())
    }
}

impl allocator_const_ExternMacro_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const ExternMacro {
        if __n > allocator_traits_allocator_const_ExternMacro_ptr::max_size_9b70(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_const_ExternMacro_ptr(__n, align_of::<*const ExternMacro>())
    }
}

impl allocator_const_Item_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Item {
        if __n > allocator_traits_allocator_const_Item_ptr::max_size_allocator_const_Item_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_const_Item_ptr(__n, align_of::<*const Item>())
    }
}

impl allocator_const_Type_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *const Type {
        if __n > allocator_traits_allocator_const_Type_ptr::max_size_allocator_const_Type_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_const_Type_ptr(__n, align_of::<*const Type>())
    }
}

impl allocator_5322 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_ClassType_ptr_void_ptr {
        if __n > allocator_traits_46d2::max_size_30cc(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_99a4(__n, align_of::<__hash_node_const_ClassType_ptr_void_ptr>())
    }
}

impl allocator_aeae {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_const_Macro_ptr_void_ptr {
        if __n > allocator_traits_e50a::max_size_b3a8(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_50bc(__n, align_of::<__hash_node_const_Macro_ptr_void_ptr>())
    }
}

impl allocator_fa56 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_2dd3 {
        if __n > allocator_traits_fcf9::max_size_c767(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_e358(__n, align_of::<__hash_node_2dd3>())
    }
}

impl allocator_9ae8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_3120 {
        if __n > allocator_traits_4491::max_size_2121(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_33c5(__n, align_of::<__hash_node_3120>())
    }
}

impl allocator_5d46 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_f7c6 {
        if __n > allocator_traits_73ed::max_size_9cda(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_8205(__n, align_of::<__hash_node_f7c6>())
    }
}

impl allocator_4e65 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_0053 {
        if __n > allocator_traits_f8bd::max_size_1480(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_625d(__n, align_of::<__hash_node_0053>())
    }
}

impl allocator_a5f0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_0f90 {
        if __n > allocator_traits_1cd9::max_size_5558(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_d8cf(__n, align_of::<__hash_node_0f90>())
    }
}

impl allocator_a10f {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_a738b(this: *mut Self, __n: usize) -> *mut __hash_node_0dda {
        if __n > allocator_traits_342b::max_size_265f(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_96c0(__n, align_of::<__hash_node_0dda>())
    }
}

impl allocator_617b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_8859 {
        if __n > allocator_traits_06d9::max_size_aea8(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_e442(__n, align_of::<__hash_node_8859>())
    }
}

impl allocator_e4eb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_8139 {
        if __n > allocator_traits_3401::max_size_616c(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_65bf(__n, align_of::<__hash_node_8139>())
    }
}

impl allocator_0e5e {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_624dd(this: *mut Self, __n: usize) -> *mut __hash_node_459f {
        if __n > allocator_traits_b7ad::max_size_ec77(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_dcb0(__n, align_of::<__hash_node_459f>())
    }
}

impl allocator_d05e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_d4ca {
        if __n > allocator_traits_cdeb::max_size_bd13(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_5d57(__n, align_of::<__hash_node_d4ca>())
    }
}

impl allocator_9476 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_d477a(this: *mut Self, __n: usize) -> *mut __hash_node_5ff8 {
        if __n > allocator_traits_77e5::max_size_ce63(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_c74f(__n, align_of::<__hash_node_5ff8>())
    }
}

impl allocator_cab2 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_57fd {
        if __n > allocator_traits_c460::max_size_6fb7(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_dabb(__n, align_of::<__hash_node_57fd>())
    }
}

impl allocator_4602 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_0906 {
        if __n > allocator_traits_941a::max_size_49ea(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_4a53(__n, align_of::<__hash_node_0906>())
    }
}

impl allocator_13de {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_3ea6c(this: *mut Self, __n: usize) -> *mut __hash_node_9506 {
        if __n > allocator_traits_70da::max_size_67ba(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_58d1(__n, align_of::<__hash_node_9506>())
    }
}

impl allocator_9344 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_30c1 {
        if __n > allocator_traits_ceed::max_size_bc92(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_9e36(__n, align_of::<__hash_node_30c1>())
    }
}

impl allocator___hash_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_48f00(this: *mut Self, __n: usize) -> *mut __hash_node_string_void_ptr {
        if __n > allocator_traits_5957::max_size_4c4a(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate___hash_node_string_void_ptr(__n, align_of::<__hash_node_string_void_ptr>())
    }
}

impl allocator___hash_node_Block_ptr_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_Block_ptr_void_ptr {
        if __n > allocator_traits_8ed2::max_size_fb45(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate___hash_node_Block_ptr_void_ptr(__n, align_of::<__hash_node_Block_ptr_void_ptr>())
    }
}

impl allocator_9202 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_BuiltinPointerType_void_ptr {
        if __n > allocator_traits_cd13::max_size_9063(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_bf15(__n, align_of::<__hash_node_BuiltinPointerType_void_ptr>())
    }
}

impl allocator___hash_node_UnionType_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __hash_node_UnionType_void_ptr {
        if __n > allocator_traits_3276::max_size_716d(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate___hash_node_UnionType_void_ptr(__n, align_of::<__hash_node_UnionType_void_ptr>())
    }
}

impl allocator_c9cb {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_e817 {
        if __n > allocator_traits_c849::max_size_a586(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_65be(__n, align_of::<*mut __hash_node_base_e817>())
    }
}

impl allocator_ca71 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_6e6e {
        if __n > allocator_traits_9458::max_size_b539(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_cc3f(__n, align_of::<*mut __hash_node_base_6e6e>())
    }
}

impl allocator_a2f3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_deba {
        if __n > allocator_traits_4d1f::max_size_e8da(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_0109(__n, align_of::<*mut __hash_node_base_deba>())
    }
}

impl allocator_f322 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_afdb {
        if __n > allocator_traits_cc9e::max_size_8ddd(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_4f2a(__n, align_of::<*mut __hash_node_base_afdb>())
    }
}

impl allocator_fc92 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_3f9f {
        if __n > allocator_traits_e17f::max_size_aa42(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_5097(__n, align_of::<*mut __hash_node_base_3f9f>())
    }
}

impl allocator_6849 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_92e5 {
        if __n > allocator_traits_dfb6::max_size_d991(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_20a3(__n, align_of::<*mut __hash_node_base_92e5>())
    }
}

impl allocator_f0b0 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_8b6f {
        if __n > allocator_traits_3bac::max_size_78be(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_9f91(__n, align_of::<*mut __hash_node_base_8b6f>())
    }
}

impl allocator_aecf {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_96ef1(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5ed9 {
        if __n > allocator_traits_c916::max_size_506a(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_29ae(__n, align_of::<*mut __hash_node_base_5ed9>())
    }
}

impl allocator_e981 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_0385 {
        if __n > allocator_traits_3448::max_size_f26e(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_d49a(__n, align_of::<*mut __hash_node_base_0385>())
    }
}

impl allocator_1d30 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_57c6 {
        if __n > allocator_traits_3326::max_size_c249(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_7720(__n, align_of::<*mut __hash_node_base_57c6>())
    }
}

impl allocator_2c4f {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_8b6fa(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_db03 {
        if __n > allocator_traits_30de::max_size_fce1(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_a487(__n, align_of::<*mut __hash_node_base_db03>())
    }
}

impl allocator_ed76 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_1db0 {
        if __n > allocator_traits_09db::max_size_e3ae(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_6ef5(__n, align_of::<*mut __hash_node_base_1db0>())
    }
}

impl allocator_adf1 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_6ddcd(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_5e66 {
        if __n > allocator_traits_7034::max_size_a6c6(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_8f93(__n, align_of::<*mut __hash_node_base_5e66>())
    }
}

impl allocator_fe2a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_b6af {
        if __n > allocator_traits_e229::max_size_6bdf(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_7bf0(__n, align_of::<*mut __hash_node_base_b6af>())
    }
}

impl allocator_42b7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_c57a {
        if __n > allocator_traits_446c::max_size_9310(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_6ab2(__n, align_of::<*mut __hash_node_base_c57a>())
    }
}

impl allocator_a829 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_d5367(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_9383 {
        if __n > allocator_traits_a8ed::max_size_7209(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_21aa(__n, align_of::<*mut __hash_node_base_9383>())
    }
}

impl allocator_05f1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_f157 {
        if __n > allocator_traits_caf8::max_size_44df(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_3e42(__n, align_of::<*mut __hash_node_base_f157>())
    }
}

impl allocator_3095 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_312b7(
        this: *mut Self,
        __n: usize,
    ) -> *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr {
        if __n > allocator_traits_3d58::max_size_a686(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_3eca(__n, align_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>())
    }
}

impl allocator_b5c4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_9947 {
        if __n > allocator_traits_a1c7::max_size_fe7e(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_97b6(__n, align_of::<*mut __hash_node_base_9947>())
    }
}

impl allocator_2df5 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_889a {
        if __n > allocator_traits_214a::max_size_ce36(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_4ff9(__n, align_of::<*mut __hash_node_base_889a>())
    }
}

impl allocator_16e1 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut __hash_node_base_d60a {
        if __n > allocator_traits_ff93::max_size_0da3(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_9217(__n, align_of::<*mut __hash_node_base_d60a>())
    }
}

impl allocator___list_node_Block_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __list_node_Block_void_ptr {
        if __n > allocator_traits_6e03::max_size_ea16(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate___list_node_Block_void_ptr(__n, align_of::<__list_node_Block_void_ptr>())
    }
}

impl allocator_de51 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __shared_ptr_emplace_ca6a {
        if __n > allocator_traits_133e::max_size_65ec(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_f9b4(__n, align_of::<__shared_ptr_emplace_ca6a>())
    }
}

impl allocator_299f {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_const_Item_ptr_void_ptr {
        if __n > allocator_traits_22f4::max_size_bdad(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_bc28(__n, align_of::<__tree_node_const_Item_ptr_void_ptr>())
    }
}

impl allocator_cbad {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_const_Type_ptr_void_ptr {
        if __n > allocator_traits_9095::max_size_b441(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_2ceb(__n, align_of::<__tree_node_const_Type_ptr_void_ptr>())
    }
}

impl allocator_574c {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
        if __n > allocator_traits_940a::max_size_8716(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __Cr___libcpp_allocate_ed19___element_count_usize_35_fed19(
            __n,
            align_of::<__tree_node___value_type_fn_Symbol_void_ptr>(),
        )
    }
}

impl allocator_143e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_626b {
        if __n > allocator_traits_4906::max_size_bab8(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_524d(__n, align_of::<__tree_node_626b>())
    }
}

impl allocator_59ae {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_f607 {
        if __n > allocator_traits_1b31::max_size_6129(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_a68b(__n, align_of::<__tree_node_f607>())
    }
}

impl allocator_4721 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_dac4 {
        if __n > allocator_traits_be25::max_size_1b86(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_ccff(__n, align_of::<__tree_node_dac4>())
    }
}

impl allocator_c36b {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_e233 {
        if __n > allocator_traits_fe48::max_size_4802(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __Cr___libcpp_allocate_ed19___element_count_usize_35_3ed19(__n, align_of::<__tree_node_e233>())
    }
}

impl allocator_9528 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_9539 {
        if __n > allocator_traits_3df7::max_size_80f8(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_adf7(__n, align_of::<__tree_node_9539>())
    }
}

impl allocator_200e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_e12c {
        if __n > allocator_traits_3413::max_size_f354(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_c1ff(__n, align_of::<__tree_node_e12c>())
    }
}

impl allocator_9929 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_ef39 {
        if __n > allocator_traits_428d::max_size_aae9(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_0be9(__n, align_of::<__tree_node_ef39>())
    }
}

impl allocator_3c13 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_848e3(this: *mut Self, __n: usize) -> *mut __tree_node_7f6d {
        if __n > allocator_traits_eb5f::max_size_d5a4(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_70c5(__n, align_of::<__tree_node_7f6d>())
    }
}

impl allocator_8968 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_0a9b {
        if __n > allocator_traits_09ec::max_size_5593(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_bd1e(__n, align_of::<__tree_node_0a9b>())
    }
}

impl allocator_28b7 {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_a32db(this: *mut Self, __n: usize) -> *mut __tree_node_2ade {
        if __n > allocator_traits_a5a6::max_size_435b(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_0ec0(__n, align_of::<__tree_node_2ade>())
    }
}

impl allocator_eb67 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_5506 {
        if __n > allocator_traits_0a89::max_size_4188(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_5145(__n, align_of::<__tree_node_5506>())
    }
}

impl allocator_f9d7 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_c194 {
        if __n > allocator_traits_53d4::max_size_1ff4(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_fe28(__n, align_of::<__tree_node_c194>())
    }
}

impl allocator_3112 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_0463 {
        if __n > allocator_traits_e922::max_size_6690(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_292d(__n, align_of::<__tree_node_0463>())
    }
}

impl allocator_4b7e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_6fc0 {
        if __n > allocator_traits_6a5a::max_size_7d05(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_9812(__n, align_of::<__tree_node_6fc0>())
    }
}

impl allocator_e28e {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_a8af {
        if __n > allocator_traits_ae01::max_size_c4bf(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_8a8b(__n, align_of::<__tree_node_a8af>())
    }
}

impl allocator_b8d9 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_d861 {
        if __n > allocator_traits_ec0f::max_size_535c(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_af5e(__n, align_of::<__tree_node_d861>())
    }
}

impl allocator_4e6e {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_fbbbe(this: *mut Self, __n: usize) -> *mut __tree_node_c7d7 {
        if __n > allocator_traits_04c6::max_size_bdbb(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_76d1(__n, align_of::<__tree_node_c7d7>())
    }
}

impl allocator_fda3 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_087f {
        if __n > allocator_traits_6daf::max_size_1647(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_998f(__n, align_of::<__tree_node_087f>())
    }
}

impl allocator_cbf4 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_154f {
        if __n > allocator_traits_f049::max_size_1057(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_659f(__n, align_of::<__tree_node_154f>())
    }
}

impl allocator_293a {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_ebfa {
        if __n > allocator_traits_c1c6::max_size_406a(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_dbad(__n, align_of::<__tree_node_ebfa>())
    }
}

impl allocator_5e07 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_db3d {
        if __n > allocator_traits_e3e8::max_size_f353(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_664f(__n, align_of::<__tree_node_db3d>())
    }
}

impl allocator_d43d {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_81d5 {
        if __n > allocator_traits_2c9e::max_size_e595(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_ca02(__n, align_of::<__tree_node_81d5>())
    }
}

impl allocator_4da8 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_327a {
        if __n > allocator_traits_359d::max_size_8c72(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_a9cd(__n, align_of::<__tree_node_327a>())
    }
}

impl allocator_3a15 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_4225 {
        if __n > allocator_traits_7c07::max_size_0c42(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_ac3e(__n, align_of::<__tree_node_4225>())
    }
}

impl allocator_6006 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_c5c5 {
        if __n > allocator_traits_c9ca::max_size_8a4d(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_30b1(__n, align_of::<__tree_node_c5c5>())
    }
}

impl allocator___tree_node_string_void_ptr {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_11dc8(this: *mut Self, __n: usize) -> *mut __tree_node_string_void_ptr {
        if __n > allocator_traits_5304::max_size_f317(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate___tree_node_string_void_ptr(__n, align_of::<__tree_node_string_void_ptr>())
    }
}

impl allocator___tree_node_CppInclude_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_CppInclude_void_ptr {
        if __n > allocator_traits_14c6::max_size_bfe0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate___tree_node_CppInclude_void_ptr(__n, align_of::<__tree_node_CppInclude_void_ptr>())
    }
}

impl allocator___tree_node_SourceId_void_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut __tree_node_SourceId_void_ptr {
        if __n > allocator_traits_b079::max_size_d2fe(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate___tree_node_SourceId_void_ptr(__n, align_of::<__tree_node_SourceId_void_ptr>())
    }
}

impl allocator_optional_const_Type_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut optional_const_Type_ptr {
        if __n > allocator_traits_d24b::max_size_b7cb(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_optional_const_Type_ptr(__n, align_of::<optional_const_Type_ptr>())
    }
}

impl allocator_e390 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_61bd {
        if __n > allocator_traits_d7e2::max_size_10ee(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_64f8(__n, align_of::<pair_61bd>())
    }
}

impl allocator_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_52114(this: *mut Self, __n: usize) -> *mut pair_string_string {
        if __n > allocator_traits_allocator_pair_string_string::__Cr_max_size_allocator_pair_string_string_0_allocator_pair_string_string_ref_385_0d5a1(*this) {
            { __throw_bad_array_new_length(); return rt::nothing() };
        }
        __libcpp_allocate_pair_string_string(__n, align_of::<pair_string_string>())
    }
}

impl allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_string_JsonValue {
        if __n > allocator_traits_allocator_pair_string_JsonValue::max_size_51ec(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_pair_string_JsonValue(__n, align_of::<pair_string_JsonValue>())
    }
}

impl allocator_pair_GenericCallable_ptr_string {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_GenericCallable_ptr_string {
        if __n > allocator_traits_182f::max_size_f71b(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_pair_GenericCallable_ptr_string(__n, align_of::<pair_GenericCallable_ptr_string>())
    }
}

impl allocator_6962 {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_SourcePosition_SourcePosition {
        if __n > allocator_traits_2940::max_size_edc7(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_a63c(__n, align_of::<pair_SourcePosition_SourcePosition>())
    }
}

impl allocator_pair_TorqueMacro_ptr_SourceId {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut pair_TorqueMacro_ptr_SourceId {
        if __n > allocator_traits_ac68::max_size_8af1(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_pair_TorqueMacro_ptr_SourceId(__n, align_of::<pair_TorqueMacro_ptr_SourceId>())
    }
}

impl allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_19a63(this: *mut Self, __n: usize) -> *mut *mut string {
        if __n > allocator_traits_allocator_string_ptr::__Cr_max_size_allocator_string_ptr_0_allocator_string_ptr_ref_385_84120(*this) {
            { __throw_bad_array_new_length(); return rt::nothing() };
        }
        __libcpp_allocate_string_ptr(__n, align_of::<*mut string>())
    }
}

impl allocator_string {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_c4c42(this: *mut Self, __n: usize) -> *mut string {
        if __n
            > allocator_traits_allocator_string::__Cr_max_size_allocator_string_0_allocator_string_ref_385_e6949(*this)
        {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_string(__n, align_of::<string>())
    }
}

impl allocator_unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_InstanceTypeTree {
        if __n > allocator_traits_faab::max_size_efe9(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_InstanceTypeTree(__n, align_of::<unique_ptr_InstanceTypeTree>())
    }
}

impl allocator_unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_AggregateType {
        if __n > allocator_traits_1fc9::max_size_5abc(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_AggregateType(__n, align_of::<unique_ptr_AggregateType>())
    }
}

impl allocator_unique_ptr_AstNode {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_AstNode {
        if __n > allocator_traits_allocator_unique_ptr_AstNode::max_size_allocator_unique_ptr_AstNode_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_AstNode(__n, align_of::<unique_ptr_AstNode>())
    }
}

impl allocator_unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Binding_LocalLabel {
        if __n > allocator_traits_65ad::max_size_8612(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_Binding_LocalLabel(__n, align_of::<unique_ptr_Binding_LocalLabel>())
    }
}

impl allocator_unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Binding_LocalValue {
        if __n > allocator_traits_7751::max_size_3442(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_Binding_LocalValue(__n, align_of::<unique_ptr_Binding_LocalValue>())
    }
}

impl allocator_unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_BitFieldStructType {
        if __n > allocator_traits_3b30::max_size_d377(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_BitFieldStructType(__n, align_of::<unique_ptr_BitFieldStructType>())
    }
}

impl allocator_unique_ptr_Declarable {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Declarable {
        if __n > allocator_traits_allocator_unique_ptr_Declarable::max_size_d913(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_Declarable(__n, align_of::<unique_ptr_Declarable>())
    }
}

impl allocator_unique_ptr_Namespace {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Namespace {
        if __n > allocator_traits_allocator_unique_ptr_Namespace::max_size_allocator_unique_ptr_Namespace_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_Namespace(__n, align_of::<unique_ptr_Namespace>())
    }
}

impl allocator_unique_ptr_Rule {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Rule {
        if __n > allocator_traits_allocator_unique_ptr_Rule::max_size_allocator_unique_ptr_Rule_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_Rule(__n, align_of::<unique_ptr_Rule>())
    }
}

impl allocator_unique_ptr_Symbol {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Symbol {
        if __n > allocator_traits_allocator_unique_ptr_Symbol::max_size_allocator_unique_ptr_Symbol_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_Symbol(__n, align_of::<unique_ptr_Symbol>())
    }
}

impl allocator_unique_ptr_Type {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut unique_ptr_Type {
        if __n > allocator_traits_allocator_unique_ptr_Type::max_size_allocator_unique_ptr_Type_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_unique_ptr_Type(__n, align_of::<unique_ptr_Type>())
    }
}

impl allocator_vector_string {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_8af99(this: *mut Self, __n: usize) -> *mut vector_string {
        if __n > allocator_traits_allocator_vector_string::__Cr_max_size_allocator_vector_string_0_allocator_vector_string_ref_385_5a64d(*this) {
            { __throw_bad_array_new_length(); return rt::nothing() };
        }
        __libcpp_allocate_vector_string(__n, align_of::<vector_string>())
    }
}

impl allocator_vector_Declaration_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut vector_Declaration_ptr {
        if __n > allocator_traits_allocator_vector_Declaration_ptr::max_size_f1ad(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_vector_Declaration_ptr(__n, align_of::<vector_Declaration_ptr>())
    }
}

impl allocator_usize {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_6a4a4(this: *mut Self, __n: usize) -> *mut usize {
        if __n > allocator_traits_allocator_usize::__Cr_max_size_allocator_usize_0_allocator_usize_ref_385_c6e6c(*this)
        {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_usize(__n, align_of::<usize>())
    }
}

impl allocator_Annotation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Annotation {
        if __n > allocator_traits_allocator_Annotation::max_size_allocator_Annotation_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Annotation(__n, align_of::<Annotation>())
    }
}

impl allocator_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Binding_LocalLabel {
        if __n > allocator_traits_allocator_Binding_LocalLabel_ptr::max_size_f31e(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Binding_LocalLabel_ptr(__n, align_of::<*mut Binding_LocalLabel>())
    }
}

impl allocator_BitField {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BitField {
        if __n > allocator_traits_allocator_BitField::max_size_allocator_BitField_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_BitField(__n, align_of::<BitField>())
    }
}

impl allocator_BitFieldDeclaration {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut BitFieldDeclaration {
        if __n > allocator_traits_allocator_BitFieldDeclaration::max_size_allocator_BitFieldDeclaration_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_BitFieldDeclaration(__n, align_of::<BitFieldDeclaration>())
    }
}

impl allocator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut *mut Block {
        if __n > allocator_traits_allocator_Block_ptr_ptr::max_size_allocator_Block_ptr_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Block_ptr_ptr(__n, align_of::<*mut *mut Block>())
    }
}

impl allocator_Block_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Block {
        if __n > allocator_traits_allocator_Block_ptr::max_size_allocator_Block_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Block_ptr(__n, align_of::<*mut Block>())
    }
}

impl allocator_Builtin_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Builtin {
        if __n > allocator_traits_allocator_Builtin_ptr::max_size_allocator_Builtin_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Builtin_ptr(__n, align_of::<*mut Builtin>())
    }
}

impl allocator_ClassFieldExpression {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ClassFieldExpression {
        if __n > allocator_traits_allocator_ClassFieldExpression::max_size_allocator_ClassFieldExpression_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_ClassFieldExpression(__n, align_of::<ClassFieldExpression>())
    }
}

impl allocator_ConditionalAnnotation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ConditionalAnnotation {
        if __n > allocator_traits_allocator_ConditionalAnnotation::max_size_7bf7(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_ConditionalAnnotation(__n, align_of::<ConditionalAnnotation>())
    }
}

impl allocator_Declarable_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Declarable {
        if __n > allocator_traits_allocator_Declarable_ptr::max_size_allocator_Declarable_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Declarable_ptr(__n, align_of::<*mut Declarable>())
    }
}

impl allocator_Declaration_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Declaration {
        if __n > allocator_traits_allocator_Declaration_ptr::max_size_allocator_Declaration_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Declaration_ptr(__n, align_of::<*mut Declaration>())
    }
}

impl allocator_DefinitionLocation {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut DefinitionLocation {
        if __n > allocator_traits_allocator_DefinitionLocation::max_size_allocator_DefinitionLocation_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_DefinitionLocation(__n, align_of::<DefinitionLocation>())
    }
}

impl allocator_Entry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EnumDescription_Entry {
        if __n > allocator_traits_allocator_Entry::max_size_allocator_Entry_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Entry(__n, align_of::<EnumDescription_Entry>())
    }
}

impl allocator_EnumDescription {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EnumDescription {
        if __n > allocator_traits_allocator_EnumDescription::max_size_allocator_EnumDescription_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_EnumDescription(__n, align_of::<EnumDescription>())
    }
}

impl allocator_EnumEntry {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut EnumEntry {
        if __n > allocator_traits_allocator_EnumEntry::max_size_allocator_EnumEntry_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_EnumEntry(__n, align_of::<EnumEntry>())
    }
}

impl allocator_Expression_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Expression {
        if __n > allocator_traits_allocator_Expression_ptr::max_size_allocator_Expression_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Expression_ptr(__n, align_of::<*mut Expression>())
    }
}

impl allocator_Field {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Field {
        if __n > allocator_traits_allocator_Field::max_size_allocator_Field_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Field(__n, align_of::<Field>())
    }
}

impl allocator_GenericCallable_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut GenericCallable {
        if __n > allocator_traits_allocator_GenericCallable_ptr::max_size_allocator_GenericCallable_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_GenericCallable_ptr(__n, align_of::<*mut GenericCallable>())
    }
}

impl allocator_GenericParameter {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GenericParameter {
        if __n > allocator_traits_allocator_GenericParameter::max_size_allocator_GenericParameter_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_GenericParameter(__n, align_of::<GenericParameter>())
    }
}

impl allocator_GenericType_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut GenericType {
        if __n > allocator_traits_allocator_GenericType_ptr::max_size_allocator_GenericType_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_GenericType_ptr(__n, align_of::<*mut GenericType>())
    }
}

impl allocator_KytheInlineMetadata {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut GlobalContext_KytheInlineMetadata {
        if __n > allocator_traits_allocator_KytheInlineMetadata::max_size_allocator_KytheInlineMetadata_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_KytheInlineMetadata(__n, align_of::<GlobalContext_KytheInlineMetadata>())
    }
}

impl allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Identifier {
        if __n > allocator_traits_allocator_Identifier_ptr::max_size_allocator_Identifier_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Identifier_ptr(__n, align_of::<*mut Identifier>())
    }
}

impl allocator_Instruction {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Instruction {
        if __n > allocator_traits_allocator_Instruction::max_size_allocator_Instruction_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Instruction(__n, align_of::<Instruction>())
    }
}

impl allocator_Item {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Item {
        if __n > allocator_traits_allocator_Item::max_size_allocator_Item_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Item(__n, align_of::<Item>())
    }
}

impl allocator_LabelAndTypes {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LabelAndTypes {
        if __n > allocator_traits_allocator_LabelAndTypes::max_size_allocator_LabelAndTypes_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_LabelAndTypes(__n, align_of::<LabelAndTypes>())
    }
}

impl allocator_LabelDeclaration {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut LabelDeclaration {
        if __n > allocator_traits_allocator_LabelDeclaration::max_size_allocator_LabelDeclaration_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_LabelDeclaration(__n, align_of::<LabelDeclaration>())
    }
}

impl allocator_Macro_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Macro {
        if __n > allocator_traits_allocator_Macro_ptr::max_size_allocator_Macro_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Macro_ptr(__n, align_of::<*mut Macro>())
    }
}

impl allocator_MatchedInput {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut MatchedInput {
        if __n > allocator_traits_allocator_MatchedInput::max_size_allocator_MatchedInput_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_MatchedInput(__n, align_of::<MatchedInput>())
    }
}

impl allocator_Method_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Method {
        if __n > allocator_traits_allocator_Method_ptr::max_size_allocator_Method_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Method_ptr(__n, align_of::<*mut Method>())
    }
}

impl allocator_NameAndExpression {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NameAndExpression {
        if __n > allocator_traits_allocator_NameAndExpression::max_size_allocator_NameAndExpression_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_NameAndExpression(__n, align_of::<NameAndExpression>())
    }
}

impl allocator_NameAndTypeExpression {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut NameAndTypeExpression {
        if __n > allocator_traits_allocator_NameAndTypeExpression::max_size_9707(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_NameAndTypeExpression(__n, align_of::<NameAndTypeExpression>())
    }
}

impl allocator_Namespace_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Namespace {
        if __n > allocator_traits_allocator_Namespace_ptr::max_size_allocator_Namespace_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Namespace_ptr(__n, align_of::<*mut Namespace>())
    }
}

impl allocator_ObjectSlotKind {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ObjectSlotKind {
        if __n > allocator_traits_allocator_ObjectSlotKind::max_size_allocator_ObjectSlotKind_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_ObjectSlotKind(__n, align_of::<ObjectSlotKind>())
    }
}

impl allocator_ParseResult {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut ParseResult {
        if __n > allocator_traits_allocator_ParseResult::max_size_allocator_ParseResult_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_ParseResult(__n, align_of::<ParseResult>())
    }
}

impl allocator_RuntimeFunction_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut RuntimeFunction {
        if __n > allocator_traits_allocator_RuntimeFunction_ptr::max_size_allocator_RuntimeFunction_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_RuntimeFunction_ptr(__n, align_of::<*mut RuntimeFunction>())
    }
}

impl allocator_Signature {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Signature {
        if __n > allocator_traits_allocator_Signature::max_size_allocator_Signature_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Signature(__n, align_of::<Signature>())
    }
}

impl allocator_SourceId {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SourceId {
        if __n > allocator_traits_allocator_SourceId::max_size_allocator_SourceId_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_SourceId(__n, align_of::<SourceId>())
    }
}

impl allocator_SourcePosition {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut SourcePosition {
        if __n > allocator_traits_allocator_SourcePosition::max_size_allocator_SourcePosition_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_SourcePosition(__n, align_of::<SourcePosition>())
    }
}

impl allocator_Statement_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Statement {
        if __n > allocator_traits_allocator_Statement_ptr::max_size_allocator_Statement_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Statement_ptr(__n, align_of::<*mut Statement>())
    }
}

impl allocator_StructFieldExpression {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut StructFieldExpression {
        if __n > allocator_traits_allocator_StructFieldExpression::max_size_45a4(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_StructFieldExpression(__n, align_of::<StructFieldExpression>())
    }
}

impl allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr_allocate_usize_af695(this: *mut Self, __n: usize) -> *mut *mut Symbol {
        if __n > allocator_traits_allocator_Symbol_ptr::__Cr_max_size_allocator_Symbol_ptr_0_allocator_Symbol_ptr_ref_385_9ca34(*this) {
            { __throw_bad_array_new_length(); return rt::nothing() };
        }
        __libcpp_allocate_Symbol_ptr(__n, align_of::<*mut Symbol>())
    }
}

impl allocator_TorqueMessage {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TorqueMessage {
        if __n > allocator_traits_allocator_TorqueMessage::max_size_allocator_TorqueMessage_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_TorqueMessage(__n, align_of::<TorqueMessage>())
    }
}

impl allocator_TryHandler_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TryHandler {
        if __n > allocator_traits_allocator_TryHandler_ptr::max_size_allocator_TryHandler_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_TryHandler_ptr(__n, align_of::<*mut TryHandler>())
    }
}

impl allocator_TypeAlias_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TypeAlias {
        if __n > allocator_traits_allocator_TypeAlias_ptr::max_size_allocator_TypeAlias_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_TypeAlias_ptr(__n, align_of::<*mut TypeAlias>())
    }
}

impl allocator_TypeChecker {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TypeChecker {
        if __n > allocator_traits_allocator_TypeChecker::max_size_allocator_TypeChecker_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_TypeChecker(__n, align_of::<TypeChecker>())
    }
}

impl allocator_TypeConstraint {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TypeConstraint {
        if __n > allocator_traits_allocator_TypeConstraint::max_size_allocator_TypeConstraint_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_TypeConstraint(__n, align_of::<TypeConstraint>())
    }
}

impl allocator_TypeExpression_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut TypeExpression {
        if __n > allocator_traits_allocator_TypeExpression_ptr::max_size_allocator_TypeExpression_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_TypeExpression_ptr(__n, align_of::<*mut TypeExpression>())
    }
}

impl allocator_TypeswitchCase {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TypeswitchCase {
        if __n > allocator_traits_allocator_TypeswitchCase::max_size_allocator_TypeswitchCase_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_TypeswitchCase(__n, align_of::<TypeswitchCase>())
    }
}

impl allocator_Value_ptr {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut *mut Value {
        if __n > allocator_traits_allocator_Value_ptr::max_size_allocator_Value_ptr_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Value_ptr(__n, align_of::<*mut Value>())
    }
}

impl allocator_VisitResult {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut VisitResult {
        if __n > allocator_traits_allocator_VisitResult::max_size_allocator_VisitResult_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_VisitResult(__n, align_of::<VisitResult>())
    }
}

impl allocator_Parameter {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut Function_Parameter {
        if __n > allocator_traits_allocator_Parameter::max_size_allocator_Parameter_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_Parameter(__n, align_of::<Function_Parameter>())
    }
}

impl allocator_TemplateParameter {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut TemplateParameter {
        if __n > allocator_traits_allocator_TemplateParameter::max_size_allocator_TemplateParameter_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_TemplateParameter(__n, align_of::<TemplateParameter>())
    }
}

impl allocator_JsonValue {
    #[inline]
    pub unsafe fn allocate(this: *mut Self, __n: usize) -> *mut JsonValue {
        if __n > allocator_traits_allocator_JsonValue::max_size_allocator_JsonValue_0(*this) {
            {
                __throw_bad_array_new_length();
                return rt::nothing();
            };
        }
        __libcpp_allocate_JsonValue(__n, align_of::<JsonValue>())
    }
}

impl allocator_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const JsonObject, __n: usize) {
        __libcpp_deallocate_const_JsonObject_ptr(__p, __n, align_of::<*const JsonObject>());
    }
}

impl allocator_const_AggregateType_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const AggregateType, __n: usize) {
        __libcpp_deallocate_const_AggregateType_ptr(__p, __n, align_of::<*const AggregateType>());
    }
}

impl allocator_const_BuiltinPointerType_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const BuiltinPointerType, __n: usize) {
        __libcpp_deallocate_const_BuiltinPointerType_ptr(__p, __n, align_of::<*const BuiltinPointerType>());
    }
}

impl allocator_const_ClassType_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const ClassType, __n: usize) {
        __libcpp_deallocate_const_ClassType_ptr(__p, __n, align_of::<*const ClassType>());
    }
}

impl allocator_const_ExternMacro_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const ExternMacro, __n: usize) {
        __libcpp_deallocate_const_ExternMacro_ptr(__p, __n, align_of::<*const ExternMacro>());
    }
}

impl allocator_const_Item_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Item, __n: usize) {
        __libcpp_deallocate_const_Item_ptr(__p, __n, align_of::<*const Item>());
    }
}

impl allocator_const_Type_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *const Type, __n: usize) {
        __libcpp_deallocate_const_Type_ptr(__p, __n, align_of::<*const Type>());
    }
}

impl allocator_5322 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_ClassType_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_d797(__p, __n, align_of::<__hash_node_const_ClassType_ptr_void_ptr>());
    }
}

impl allocator_aeae {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_const_Macro_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_c4ca(__p, __n, align_of::<__hash_node_const_Macro_ptr_void_ptr>());
    }
}

impl allocator_fa56 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_2dd3, __n: usize) {
        __libcpp_deallocate_3205(__p, __n, align_of::<__hash_node_2dd3>());
    }
}

impl allocator_9ae8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_3120, __n: usize) {
        __libcpp_deallocate_32d4(__p, __n, align_of::<__hash_node_3120>());
    }
}

impl allocator_5d46 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_f7c6, __n: usize) {
        __libcpp_deallocate_4343(__p, __n, align_of::<__hash_node_f7c6>());
    }
}

impl allocator_8ea8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_ed6e, __n: usize) {
        __libcpp_deallocate_3e84(__p, __n, align_of::<__hash_node_ed6e>());
    }
}

impl allocator_4e65 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_0053, __n: usize) {
        __libcpp_deallocate_ec0d(__p, __n, align_of::<__hash_node_0053>());
    }
}

impl allocator_a5f0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_0f90, __n: usize) {
        __libcpp_deallocate_ae49(__p, __n, align_of::<__hash_node_0f90>());
    }
}

impl allocator_a10f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_0dda, __n: usize) {
        __libcpp_deallocate_4825(__p, __n, align_of::<__hash_node_0dda>());
    }
}

impl allocator_617b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_8859, __n: usize) {
        __libcpp_deallocate_93f7(__p, __n, align_of::<__hash_node_8859>());
    }
}

impl allocator_e4eb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_8139, __n: usize) {
        __libcpp_deallocate_c89d(__p, __n, align_of::<__hash_node_8139>());
    }
}

impl allocator_d05e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_d4ca, __n: usize) {
        __libcpp_deallocate_967a(__p, __n, align_of::<__hash_node_d4ca>());
    }
}

impl allocator_9476 {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_5ff8_ptr_usize_b78c4(
        this: *mut Self,
        __p: *mut __hash_node_5ff8,
        __n: usize,
    ) {
        __libcpp_deallocate_7485(__p, __n, align_of::<__hash_node_5ff8>());
    }
}

impl allocator_cab2 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_57fd, __n: usize) {
        __libcpp_deallocate_10c4(__p, __n, align_of::<__hash_node_57fd>());
    }
}

impl allocator_4602 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_0906, __n: usize) {
        __libcpp_deallocate_4b7d(__p, __n, align_of::<__hash_node_0906>());
    }
}

impl allocator_9344 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_30c1, __n: usize) {
        __libcpp_deallocate_4502(__p, __n, align_of::<__hash_node_30c1>());
    }
}

impl allocator___hash_node_Block_ptr_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_Block_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_Block_ptr_void_ptr(__p, __n, align_of::<__hash_node_Block_ptr_void_ptr>());
    }
}

impl allocator_9202 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_BuiltinPointerType_void_ptr, __n: usize) {
        __libcpp_deallocate_f87e(__p, __n, align_of::<__hash_node_BuiltinPointerType_void_ptr>());
    }
}

impl allocator___hash_node_UnionType_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __hash_node_UnionType_void_ptr, __n: usize) {
        __libcpp_deallocate___hash_node_UnionType_void_ptr(__p, __n, align_of::<__hash_node_UnionType_void_ptr>());
    }
}

impl allocator_c9cb {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_e817, __n: usize) {
        __libcpp_deallocate_6ffa(__p, __n, align_of::<*mut __hash_node_base_e817>());
    }
}

impl allocator_ca71 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_6e6e, __n: usize) {
        __libcpp_deallocate_1ea9(__p, __n, align_of::<*mut __hash_node_base_6e6e>());
    }
}

impl allocator_a2f3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_deba, __n: usize) {
        __libcpp_deallocate_749b(__p, __n, align_of::<*mut __hash_node_base_deba>());
    }
}

impl allocator_f322 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_afdb, __n: usize) {
        __libcpp_deallocate_3c58(__p, __n, align_of::<*mut __hash_node_base_afdb>());
    }
}

impl allocator_fc92 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_3f9f, __n: usize) {
        __libcpp_deallocate_7fd2(__p, __n, align_of::<*mut __hash_node_base_3f9f>());
    }
}

impl allocator_1edc {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_d0b8, __n: usize) {
        __libcpp_deallocate_115d(__p, __n, align_of::<*mut __hash_node_base_d0b8>());
    }
}

impl allocator_6849 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_92e5, __n: usize) {
        __libcpp_deallocate_105b(__p, __n, align_of::<*mut __hash_node_base_92e5>());
    }
}

impl allocator_f0b0 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_8b6f, __n: usize) {
        __libcpp_deallocate_7d70(__p, __n, align_of::<*mut __hash_node_base_8b6f>());
    }
}

impl allocator_aecf {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base_5ed9_ptr_ptr_usize_d0588(
        this: *mut Self,
        __p: *mut *mut __hash_node_base_5ed9,
        __n: usize,
    ) {
        __libcpp_deallocate_827b(__p, __n, align_of::<*mut __hash_node_base_5ed9>());
    }
}

impl allocator_e981 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_0385, __n: usize) {
        __libcpp_deallocate_c832(__p, __n, align_of::<*mut __hash_node_base_0385>());
    }
}

impl allocator_1d30 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_57c6, __n: usize) {
        __libcpp_deallocate_35c6(__p, __n, align_of::<*mut __hash_node_base_57c6>());
    }
}

impl allocator_ed76 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_1db0, __n: usize) {
        __libcpp_deallocate_993d(__p, __n, align_of::<*mut __hash_node_base_1db0>());
    }
}

impl allocator_adf1 {
    #[inline]
    pub unsafe fn __Cr_deallocate___hash_node_base_5e66_ptr_ptr_usize_53cdc(
        this: *mut Self,
        __p: *mut *mut __hash_node_base_5e66,
        __n: usize,
    ) {
        __libcpp_deallocate_91af(__p, __n, align_of::<*mut __hash_node_base_5e66>());
    }
}

impl allocator_fe2a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_b6af, __n: usize) {
        __libcpp_deallocate_3222(__p, __n, align_of::<*mut __hash_node_base_b6af>());
    }
}

impl allocator_42b7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_c57a, __n: usize) {
        __libcpp_deallocate_bce8(__p, __n, align_of::<*mut __hash_node_base_c57a>());
    }
}

impl allocator_05f1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_f157, __n: usize) {
        __libcpp_deallocate_75c8(__p, __n, align_of::<*mut __hash_node_base_f157>());
    }
}

impl allocator_b5c4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_9947, __n: usize) {
        __libcpp_deallocate_ce72(__p, __n, align_of::<*mut __hash_node_base_9947>());
    }
}

impl allocator_2df5 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_889a, __n: usize) {
        __libcpp_deallocate_da1c(__p, __n, align_of::<*mut __hash_node_base_889a>());
    }
}

impl allocator_16e1 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut __hash_node_base_d60a, __n: usize) {
        __libcpp_deallocate_9e89(__p, __n, align_of::<*mut __hash_node_base_d60a>());
    }
}

impl allocator___list_node_Block_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __list_node_Block_void_ptr, __n: usize) {
        __libcpp_deallocate___list_node_Block_void_ptr(__p, __n, align_of::<__list_node_Block_void_ptr>());
    }
}

impl allocator_de51 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __shared_ptr_emplace_ca6a, __n: usize) {
        __libcpp_deallocate_ca40(__p, __n, align_of::<__shared_ptr_emplace_ca6a>());
    }
}

impl allocator_299f {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_const_Item_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_2cba(__p, __n, align_of::<__tree_node_const_Item_ptr_void_ptr>());
    }
}

impl allocator_cbad {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_const_Type_ptr_void_ptr, __n: usize) {
        __libcpp_deallocate_1ff5(__p, __n, align_of::<__tree_node_const_Type_ptr_void_ptr>());
    }
}

impl allocator_574c {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node___value_type_fn_Symbol_void_ptr, __n: usize) {
        __libcpp_deallocate_7636(__p, __n, align_of::<__tree_node___value_type_fn_Symbol_void_ptr>());
    }
}

impl allocator_143e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_626b, __n: usize) {
        __libcpp_deallocate_86ca(__p, __n, align_of::<__tree_node_626b>());
    }
}

impl allocator_59ae {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_f607, __n: usize) {
        __libcpp_deallocate_e965(__p, __n, align_of::<__tree_node_f607>());
    }
}

impl allocator_4721 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_dac4, __n: usize) {
        __libcpp_deallocate_a0df(__p, __n, align_of::<__tree_node_dac4>());
    }
}

impl allocator_c36b {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_e233, __n: usize) {
        __libcpp_deallocate_c07e(__p, __n, align_of::<__tree_node_e233>());
    }
}

impl allocator_9528 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_9539, __n: usize) {
        __libcpp_deallocate_7321(__p, __n, align_of::<__tree_node_9539>());
    }
}

impl allocator_200e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_e12c, __n: usize) {
        __libcpp_deallocate_cfc5(__p, __n, align_of::<__tree_node_e12c>());
    }
}

impl allocator_9929 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_ef39, __n: usize) {
        __libcpp_deallocate_2f86(__p, __n, align_of::<__tree_node_ef39>());
    }
}

impl allocator_8968 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_0a9b, __n: usize) {
        __libcpp_deallocate_bc62(__p, __n, align_of::<__tree_node_0a9b>());
    }
}

impl allocator_eb67 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_5506, __n: usize) {
        __libcpp_deallocate_36d3(__p, __n, align_of::<__tree_node_5506>());
    }
}

impl allocator_f9d7 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_c194, __n: usize) {
        __libcpp_deallocate_e879(__p, __n, align_of::<__tree_node_c194>());
    }
}

impl allocator_3112 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_0463, __n: usize) {
        __libcpp_deallocate_2f20(__p, __n, align_of::<__tree_node_0463>());
    }
}

impl allocator_4b7e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_6fc0, __n: usize) {
        __libcpp_deallocate_c6c1(__p, __n, align_of::<__tree_node_6fc0>());
    }
}

impl allocator_e28e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_a8af, __n: usize) {
        __libcpp_deallocate_b81c(__p, __n, align_of::<__tree_node_a8af>());
    }
}

impl allocator_b8d9 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_d861, __n: usize) {
        __libcpp_deallocate_c4e5(__p, __n, align_of::<__tree_node_d861>());
    }
}

impl allocator_4e6e {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_c7d7, __n: usize) {
        __libcpp_deallocate_ba82(__p, __n, align_of::<__tree_node_c7d7>());
    }
}

impl allocator_fda3 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_087f, __n: usize) {
        __libcpp_deallocate_3b7b(__p, __n, align_of::<__tree_node_087f>());
    }
}

impl allocator_cbf4 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_154f, __n: usize) {
        __libcpp_deallocate_3275(__p, __n, align_of::<__tree_node_154f>());
    }
}

impl allocator_293a {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_ebfa, __n: usize) {
        __libcpp_deallocate_9868(__p, __n, align_of::<__tree_node_ebfa>());
    }
}

impl allocator_5e07 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_db3d, __n: usize) {
        __libcpp_deallocate_2800(__p, __n, align_of::<__tree_node_db3d>());
    }
}

impl allocator_d43d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_81d5, __n: usize) {
        __libcpp_deallocate_22f2(__p, __n, align_of::<__tree_node_81d5>());
    }
}

impl allocator_4da8 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_327a, __n: usize) {
        __libcpp_deallocate_3d7c(__p, __n, align_of::<__tree_node_327a>());
    }
}

impl allocator_3a15 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_4225, __n: usize) {
        __libcpp_deallocate_6e9a(__p, __n, align_of::<__tree_node_4225>());
    }
}

impl allocator_6006 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_c5c5, __n: usize) {
        __libcpp_deallocate_d73d(__p, __n, align_of::<__tree_node_c5c5>());
    }
}

impl allocator___tree_node_CppInclude_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_CppInclude_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_CppInclude_void_ptr(__p, __n, align_of::<__tree_node_CppInclude_void_ptr>());
    }
}

impl allocator___tree_node_SourceId_void_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_SourceId_void_ptr, __n: usize) {
        __libcpp_deallocate___tree_node_SourceId_void_ptr(__p, __n, align_of::<__tree_node_SourceId_void_ptr>());
    }
}

impl allocator_e41d {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut __tree_node_SourcePosition_void_ptr, __n: usize) {
        __libcpp_deallocate_44ea(__p, __n, align_of::<__tree_node_SourcePosition_void_ptr>());
    }
}

impl allocator_optional_const_Type_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut optional_const_Type_ptr, __n: usize) {
        __libcpp_deallocate_optional_const_Type_ptr(__p, __n, align_of::<optional_const_Type_ptr>());
    }
}

impl allocator_e390 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_61bd, __n: usize) {
        __libcpp_deallocate_31cd(__p, __n, align_of::<pair_61bd>());
    }
}

impl allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_string_JsonValue, __n: usize) {
        __libcpp_deallocate_pair_string_JsonValue(__p, __n, align_of::<pair_string_JsonValue>());
    }
}

impl allocator_pair_GenericCallable_ptr_string {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_GenericCallable_ptr_string, __n: usize) {
        __libcpp_deallocate_pair_GenericCallable_ptr_string(__p, __n, align_of::<pair_GenericCallable_ptr_string>());
    }
}

impl allocator_6962 {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_SourcePosition_SourcePosition, __n: usize) {
        __libcpp_deallocate_e2b4(__p, __n, align_of::<pair_SourcePosition_SourcePosition>());
    }
}

impl allocator_pair_TorqueMacro_ptr_SourceId {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut pair_TorqueMacro_ptr_SourceId, __n: usize) {
        __libcpp_deallocate_pair_TorqueMacro_ptr_SourceId(__p, __n, align_of::<pair_TorqueMacro_ptr_SourceId>());
    }
}

impl allocator_unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_InstanceTypeTree, __n: usize) {
        __libcpp_deallocate_unique_ptr_InstanceTypeTree(__p, __n, align_of::<unique_ptr_InstanceTypeTree>());
    }
}

impl allocator_unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_AggregateType, __n: usize) {
        __libcpp_deallocate_unique_ptr_AggregateType(__p, __n, align_of::<unique_ptr_AggregateType>());
    }
}

impl allocator_unique_ptr_AstNode {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_AstNode, __n: usize) {
        __libcpp_deallocate_unique_ptr_AstNode(__p, __n, align_of::<unique_ptr_AstNode>());
    }
}

impl allocator_unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Binding_LocalLabel, __n: usize) {
        __libcpp_deallocate_unique_ptr_Binding_LocalLabel(__p, __n, align_of::<unique_ptr_Binding_LocalLabel>());
    }
}

impl allocator_unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Binding_LocalValue, __n: usize) {
        __libcpp_deallocate_unique_ptr_Binding_LocalValue(__p, __n, align_of::<unique_ptr_Binding_LocalValue>());
    }
}

impl allocator_unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_BitFieldStructType, __n: usize) {
        __libcpp_deallocate_unique_ptr_BitFieldStructType(__p, __n, align_of::<unique_ptr_BitFieldStructType>());
    }
}

impl allocator_unique_ptr_Declarable {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Declarable, __n: usize) {
        __libcpp_deallocate_unique_ptr_Declarable(__p, __n, align_of::<unique_ptr_Declarable>());
    }
}

impl allocator_unique_ptr_Namespace {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Namespace, __n: usize) {
        __libcpp_deallocate_unique_ptr_Namespace(__p, __n, align_of::<unique_ptr_Namespace>());
    }
}

impl allocator_unique_ptr_Rule {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Rule, __n: usize) {
        __libcpp_deallocate_unique_ptr_Rule(__p, __n, align_of::<unique_ptr_Rule>());
    }
}

impl allocator_unique_ptr_Symbol {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Symbol, __n: usize) {
        __libcpp_deallocate_unique_ptr_Symbol(__p, __n, align_of::<unique_ptr_Symbol>());
    }
}

impl allocator_unique_ptr_Type {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut unique_ptr_Type, __n: usize) {
        __libcpp_deallocate_unique_ptr_Type(__p, __n, align_of::<unique_ptr_Type>());
    }
}

impl allocator_vector_string {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_string, __n: usize) {
        __libcpp_deallocate_vector_string(__p, __n, align_of::<vector_string>());
    }
}

impl allocator_vector_Declaration_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut vector_Declaration_ptr, __n: usize) {
        __libcpp_deallocate_vector_Declaration_ptr(__p, __n, align_of::<vector_Declaration_ptr>());
    }
}

impl allocator_Annotation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Annotation, __n: usize) {
        __libcpp_deallocate_Annotation(__p, __n, align_of::<Annotation>());
    }
}

impl allocator_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Binding_LocalLabel, __n: usize) {
        __libcpp_deallocate_Binding_LocalLabel_ptr(__p, __n, align_of::<*mut Binding_LocalLabel>());
    }
}

impl allocator_BitField {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BitField, __n: usize) {
        __libcpp_deallocate_BitField(__p, __n, align_of::<BitField>());
    }
}

impl allocator_BitFieldDeclaration {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut BitFieldDeclaration, __n: usize) {
        __libcpp_deallocate_BitFieldDeclaration(__p, __n, align_of::<BitFieldDeclaration>());
    }
}

impl allocator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut *mut Block, __n: usize) {
        __libcpp_deallocate_Block_ptr_ptr(__p, __n, align_of::<*mut *mut Block>());
    }
}

impl allocator_Block_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Block, __n: usize) {
        __libcpp_deallocate_Block_ptr(__p, __n, align_of::<*mut Block>());
    }
}

impl allocator_Builtin_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Builtin, __n: usize) {
        __libcpp_deallocate_Builtin_ptr(__p, __n, align_of::<*mut Builtin>());
    }
}

impl allocator_ClassFieldExpression {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ClassFieldExpression, __n: usize) {
        __libcpp_deallocate_ClassFieldExpression(__p, __n, align_of::<ClassFieldExpression>());
    }
}

impl allocator_ConditionalAnnotation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ConditionalAnnotation, __n: usize) {
        __libcpp_deallocate_ConditionalAnnotation(__p, __n, align_of::<ConditionalAnnotation>());
    }
}

impl allocator_Declarable_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Declarable, __n: usize) {
        __libcpp_deallocate_Declarable_ptr(__p, __n, align_of::<*mut Declarable>());
    }
}

impl allocator_Declaration_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Declaration, __n: usize) {
        __libcpp_deallocate_Declaration_ptr(__p, __n, align_of::<*mut Declaration>());
    }
}

impl allocator_DefinitionLocation {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut DefinitionLocation, __n: usize) {
        __libcpp_deallocate_DefinitionLocation(__p, __n, align_of::<DefinitionLocation>());
    }
}

impl allocator_Entry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EnumDescription_Entry, __n: usize) {
        __libcpp_deallocate_Entry(__p, __n, align_of::<EnumDescription_Entry>());
    }
}

impl allocator_EnumDescription {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EnumDescription, __n: usize) {
        __libcpp_deallocate_EnumDescription(__p, __n, align_of::<EnumDescription>());
    }
}

impl allocator_EnumEntry {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut EnumEntry, __n: usize) {
        __libcpp_deallocate_EnumEntry(__p, __n, align_of::<EnumEntry>());
    }
}

impl allocator_Expression_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Expression, __n: usize) {
        __libcpp_deallocate_Expression_ptr(__p, __n, align_of::<*mut Expression>());
    }
}

impl allocator_Field {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Field, __n: usize) {
        __libcpp_deallocate_Field(__p, __n, align_of::<Field>());
    }
}

impl allocator_GenericCallable_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut GenericCallable, __n: usize) {
        __libcpp_deallocate_GenericCallable_ptr(__p, __n, align_of::<*mut GenericCallable>());
    }
}

impl allocator_GenericParameter {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GenericParameter, __n: usize) {
        __libcpp_deallocate_GenericParameter(__p, __n, align_of::<GenericParameter>());
    }
}

impl allocator_GenericType_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut GenericType, __n: usize) {
        __libcpp_deallocate_GenericType_ptr(__p, __n, align_of::<*mut GenericType>());
    }
}

impl allocator_KytheInlineMetadata {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut GlobalContext_KytheInlineMetadata, __n: usize) {
        __libcpp_deallocate_KytheInlineMetadata(__p, __n, align_of::<GlobalContext_KytheInlineMetadata>());
    }
}

impl allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Identifier, __n: usize) {
        __libcpp_deallocate_Identifier_ptr(__p, __n, align_of::<*mut Identifier>());
    }
}

impl allocator_Instruction {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Instruction, __n: usize) {
        __libcpp_deallocate_Instruction(__p, __n, align_of::<Instruction>());
    }
}

impl allocator_Item {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Item, __n: usize) {
        __libcpp_deallocate_Item(__p, __n, align_of::<Item>());
    }
}

impl allocator_LabelAndTypes {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LabelAndTypes, __n: usize) {
        __libcpp_deallocate_LabelAndTypes(__p, __n, align_of::<LabelAndTypes>());
    }
}

impl allocator_LabelDeclaration {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut LabelDeclaration, __n: usize) {
        __libcpp_deallocate_LabelDeclaration(__p, __n, align_of::<LabelDeclaration>());
    }
}

impl allocator_Macro_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Macro, __n: usize) {
        __libcpp_deallocate_Macro_ptr(__p, __n, align_of::<*mut Macro>());
    }
}

impl allocator_MatchedInput {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut MatchedInput, __n: usize) {
        __libcpp_deallocate_MatchedInput(__p, __n, align_of::<MatchedInput>());
    }
}

impl allocator_Method_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Method, __n: usize) {
        __libcpp_deallocate_Method_ptr(__p, __n, align_of::<*mut Method>());
    }
}

impl allocator_NameAndExpression {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NameAndExpression, __n: usize) {
        __libcpp_deallocate_NameAndExpression(__p, __n, align_of::<NameAndExpression>());
    }
}

impl allocator_NameAndTypeExpression {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut NameAndTypeExpression, __n: usize) {
        __libcpp_deallocate_NameAndTypeExpression(__p, __n, align_of::<NameAndTypeExpression>());
    }
}

impl allocator_Namespace_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Namespace, __n: usize) {
        __libcpp_deallocate_Namespace_ptr(__p, __n, align_of::<*mut Namespace>());
    }
}

impl allocator_ObjectSlotKind {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ObjectSlotKind, __n: usize) {
        __libcpp_deallocate_ObjectSlotKind(__p, __n, align_of::<ObjectSlotKind>());
    }
}

impl allocator_ParseResult {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut ParseResult, __n: usize) {
        __libcpp_deallocate_ParseResult(__p, __n, align_of::<ParseResult>());
    }
}

impl allocator_RuntimeFunction_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut RuntimeFunction, __n: usize) {
        __libcpp_deallocate_RuntimeFunction_ptr(__p, __n, align_of::<*mut RuntimeFunction>());
    }
}

impl allocator_Signature {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Signature, __n: usize) {
        __libcpp_deallocate_Signature(__p, __n, align_of::<Signature>());
    }
}

impl allocator_SourceId {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SourceId, __n: usize) {
        __libcpp_deallocate_SourceId(__p, __n, align_of::<SourceId>());
    }
}

impl allocator_SourcePosition {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut SourcePosition, __n: usize) {
        __libcpp_deallocate_SourcePosition(__p, __n, align_of::<SourcePosition>());
    }
}

impl allocator_Statement_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Statement, __n: usize) {
        __libcpp_deallocate_Statement_ptr(__p, __n, align_of::<*mut Statement>());
    }
}

impl allocator_StructFieldExpression {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut StructFieldExpression, __n: usize) {
        __libcpp_deallocate_StructFieldExpression(__p, __n, align_of::<StructFieldExpression>());
    }
}

impl allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Symbol, __n: usize) {
        __libcpp_deallocate_Symbol_ptr(__p, __n, align_of::<*mut Symbol>());
    }
}

impl allocator_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_deallocate_TorqueMessage_ptr_usize_d186d(this: *mut Self, __p: *mut TorqueMessage, __n: usize) {
        __libcpp_deallocate_TorqueMessage(__p, __n, align_of::<TorqueMessage>());
    }
}

impl allocator_TryHandler_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TryHandler, __n: usize) {
        __libcpp_deallocate_TryHandler_ptr(__p, __n, align_of::<*mut TryHandler>());
    }
}

impl allocator_TypeAlias_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TypeAlias, __n: usize) {
        __libcpp_deallocate_TypeAlias_ptr(__p, __n, align_of::<*mut TypeAlias>());
    }
}

impl allocator_TypeChecker {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TypeChecker, __n: usize) {
        __libcpp_deallocate_TypeChecker(__p, __n, align_of::<TypeChecker>());
    }
}

impl allocator_TypeConstraint {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TypeConstraint, __n: usize) {
        __libcpp_deallocate_TypeConstraint(__p, __n, align_of::<TypeConstraint>());
    }
}

impl allocator_TypeExpression_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut TypeExpression, __n: usize) {
        __libcpp_deallocate_TypeExpression_ptr(__p, __n, align_of::<*mut TypeExpression>());
    }
}

impl allocator_TypeswitchCase {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TypeswitchCase, __n: usize) {
        __libcpp_deallocate_TypeswitchCase(__p, __n, align_of::<TypeswitchCase>());
    }
}

impl allocator_Value_ptr {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut *mut Value, __n: usize) {
        __libcpp_deallocate_Value_ptr(__p, __n, align_of::<*mut Value>());
    }
}

impl allocator_VisitResult {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut VisitResult, __n: usize) {
        __libcpp_deallocate_VisitResult(__p, __n, align_of::<VisitResult>());
    }
}

impl allocator_Parameter {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut Function_Parameter, __n: usize) {
        __libcpp_deallocate_Parameter(__p, __n, align_of::<Function_Parameter>());
    }
}

impl allocator_TemplateParameter {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut TemplateParameter, __n: usize) {
        __libcpp_deallocate_TemplateParameter(__p, __n, align_of::<TemplateParameter>());
    }
}

impl allocator_JsonValue {
    #[inline]
    pub unsafe fn deallocate(this: *mut Self, __p: *mut JsonValue, __n: usize) {
        __libcpp_deallocate_JsonValue(__p, __n, align_of::<JsonValue>());
    }
}

#[inline]
pub unsafe fn op_eq_Item_Item(p1: allocator_Item, p2: allocator_Item) -> bool { true }
