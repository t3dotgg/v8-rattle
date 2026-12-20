// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::lib::__hash_table::{
    __hash_node_459f, __hash_node_5ff8, __hash_node_9506, __hash_node_base_5e66, __hash_node_base_9383,
    __hash_node_base___hash_node_string_void_ptr_ptr, __hash_node_base_db03, __hash_node_string_void_ptr,
};
use crate::lib::__memory::allocator::{
    allocator_0e5e, allocator_13de, allocator_28b7, allocator_2c4f, allocator_3095, allocator_3c13, allocator_9476,
    allocator___hash_node_string_void_ptr, allocator___tree_node_string_void_ptr, allocator_a829, allocator_adf1,
    allocator_pair_string_string, allocator_string, allocator_string_ptr, allocator_usize,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_30de, allocator_traits_3d58, allocator_traits_5304, allocator_traits_5957, allocator_traits_7034,
    allocator_traits_70da, allocator_traits_77e5, allocator_traits_a5a6, allocator_traits_a8ed,
    allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string,
    allocator_traits_allocator_string_ptr, allocator_traits_allocator_usize, allocator_traits_b7ad,
    allocator_traits_eb5f,
};
use crate::lib::__memory::construct_at::__destroy_at_pair_const_string_usize;
use crate::lib::__tree::{__tree_node_2ade, __tree_node_7f6d, __tree_node_string_void_ptr};
use crate::lib::__utility::pair::{
    pair_const_string_string, pair_const_string_usize, pair_const_usize_usize, pair_string_string, pair_usize_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, BitFieldStructDeclaration, ClassFieldExpression, ConditionalAnnotation,
    Declaration, EnumDescription, EnumDescription_Entry, Expression, GenericParameter, Identifier, LabelAndTypes,
    NameAndExpression, NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression,
    TypeswitchCase,
};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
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
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_05f1, allocator_143e, allocator_16e1, allocator_1d30, allocator_1edc, allocator_200e, allocator_293a,
    allocator_299f, allocator_2df5, allocator_3112, allocator_3a15, allocator_42b7, allocator_4602, allocator_4721,
    allocator_4b7e, allocator_4da8, allocator_4e65, allocator_4e6e, allocator_5322, allocator_574c, allocator_59ae,
    allocator_5d46, allocator_5e07, allocator_6006, allocator_617b, allocator_6849, allocator_6962, allocator_8968,
    allocator_8ea8, allocator_9202, allocator_9344, allocator_9528, allocator_9929, allocator_9ae8,
    allocator_Annotation, allocator_Binding_LocalLabel_ptr, allocator_BitField, allocator_BitFieldDeclaration,
    allocator_Block_ptr, allocator_Block_ptr_ptr, allocator_Builtin_ptr, allocator_ClassFieldExpression,
    allocator_ConditionalAnnotation, allocator_Declarable_ptr, allocator_Declaration_ptr, allocator_DefinitionLocation,
    allocator_Entry, allocator_EnumDescription, allocator_EnumEntry, allocator_Expression_ptr, allocator_Field,
    allocator_GenericCallable_ptr, allocator_GenericParameter, allocator_GenericType_ptr, allocator_Identifier_ptr,
    allocator_Instruction, allocator_Item, allocator_JsonValue, allocator_KytheInlineMetadata, allocator_LabelAndTypes,
    allocator_LabelDeclaration, allocator_LocationReference, allocator_Macro_ptr, allocator_MatchedInput,
    allocator_Method_ptr, allocator_NameAndExpression, allocator_NameAndTypeExpression, allocator_Namespace_ptr,
    allocator_ObjectSlotKind, allocator_Parameter, allocator_ParseResult, allocator_RuntimeFunction_ptr,
    allocator_Signature, allocator_SourceId, allocator_SourcePosition, allocator_Statement_ptr,
    allocator_StructFieldExpression, allocator_Symbol_ptr, allocator_TemplateParameter, allocator_TorqueMessage,
    allocator_TryHandler_ptr, allocator_TypeAlias_ptr, allocator_TypeChecker, allocator_TypeConstraint,
    allocator_TypeExpression_ptr, allocator_TypeswitchCase, allocator_Value_ptr, allocator_VisitResult,
    allocator___hash_node_Block_ptr_void_ptr, allocator___hash_node_UnionType_void_ptr,
    allocator___list_node_Block_void_ptr, allocator___tree_node_CppInclude_void_ptr,
    allocator___tree_node_SourceId_void_ptr, allocator_a10f, allocator_a2f3, allocator_a5f0, allocator_aeae,
    allocator_aecf, allocator_b5c4, allocator_b8d9, allocator_c36b, allocator_c9cb, allocator_ca71, allocator_cab2,
    allocator_cbad, allocator_cbf4, allocator_const_AggregateType_ptr, allocator_const_BuiltinPointerType_ptr,
    allocator_const_ClassType_ptr, allocator_const_ExternMacro_ptr, allocator_const_Item_ptr,
    allocator_const_JsonObject_ptr, allocator_const_Type_ptr, allocator_d05e, allocator_d43d, allocator_de51,
    allocator_e28e, allocator_e390, allocator_e41d, allocator_e4eb, allocator_e981, allocator_eb67, allocator_ed76,
    allocator_f0b0, allocator_f322, allocator_f9d7, allocator_fa56, allocator_fc92, allocator_fda3, allocator_fe2a,
    allocator_optional_const_Type_ptr, allocator_pair_GenericCallable_ptr_string,
    allocator_pair_TorqueMacro_ptr_SourceId, allocator_pair_string_JsonValue, allocator_unique_ptr_AggregateType,
    allocator_unique_ptr_AstNode, allocator_unique_ptr_Binding_LocalLabel, allocator_unique_ptr_Binding_LocalValue,
    allocator_unique_ptr_BitFieldStructType, allocator_unique_ptr_Declarable, allocator_unique_ptr_InstanceTypeTree,
    allocator_unique_ptr_Namespace, allocator_unique_ptr_Rule, allocator_unique_ptr_Symbol, allocator_unique_ptr_Type,
    allocator_vector_Declaration_ptr, allocator_vector_string,
};
use crate::src::torque::copies::lib::__memory::construct_at::{
    __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_4d227,
    __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_d2ad1, __construct_at_0097,
    __construct_at_0866, __construct_at_0a1e, __construct_at_0ad9, __construct_at_0bd6, __construct_at_0c21,
    __construct_at_0c57, __construct_at_14c4, __construct_at_1778, __construct_at_1b06, __construct_at_1b29,
    __construct_at_1c18, __construct_at_1cbf, __construct_at_1e20, __construct_at_2079, __construct_at_21c4,
    __construct_at_228d, __construct_at_25e4, __construct_at_26b7, __construct_at_28a4, __construct_at_2e54,
    __construct_at_32cc, __construct_at_3f86, __construct_at_4405, __construct_at_461e, __construct_at_485d,
    __construct_at_4917, __construct_at_4c6e, __construct_at_51c8, __construct_at_53eb, __construct_at_551d,
    __construct_at_5722, __construct_at_5b54, __construct_at_5e50, __construct_at_6113, __construct_at_61f2,
    __construct_at_62f6, __construct_at_679b, __construct_at_69bc, __construct_at_6dbb, __construct_at_7411,
    __construct_at_75c5, __construct_at_7758, __construct_at_7b19, __construct_at_7fc7, __construct_at_83cd,
    __construct_at_858e, __construct_at_85a9, __construct_at_8621, __construct_at_8712, __construct_at_8d06,
    __construct_at_916c, __construct_at_9440, __construct_at_961f, __construct_at_9943, __construct_at_9a46,
    __construct_at_9f79, __construct_at_Annotation_4369, __construct_at_BitField_BitField_BitField_ptr,
    __construct_at_Block_eab7, __construct_at_Block_ptr_0589, __construct_at_Block_ptr_d560,
    __construct_at_Block_ptr_ptr_35cd, __construct_at_Block_ptr_ptr_3810, __construct_at_Builtin_ptr_fb14,
    __construct_at_CppInclude_97f3, __construct_at_Declarable_ptr_18f2, __construct_at_Declarable_ptr_6e9d,
    __construct_at_Declaration_ptr_0614, __construct_at_Declaration_ptr_3edd, __construct_at_Declaration_ptr_5693,
    __construct_at_Entry_Entry_Entry_ptr, __construct_at_Entry_string_f6a9, __construct_at_EnumDescription_be31,
    __construct_at_EnumEntry_8b4f, __construct_at_Expression_ptr_690c, __construct_at_Field_Field_Field_ptr,
    __construct_at_Field_Field_ref_Field_ptr, __construct_at_GenericParameter_b858,
    __construct_at_GenericType_ptr_b2b4, __construct_at_Identifier_ptr_1c7e, __construct_at_Identifier_ptr_5f6d,
    __construct_at_Instruction_981e, __construct_at_Instruction_a2c9, __construct_at_Item_Item_Item_ptr,
    __construct_at_Item_const_Item_Item_ptr, __construct_at_JsonValue_9e37, __construct_at_LabelAndTypes_3b49,
    __construct_at_LabelDeclaration_0eec, __construct_at_LabelDeclaration_8264, __construct_at_Macro_ptr_edfc,
    __construct_at_MatchedInput_14c2, __construct_at_Method_ptr_b970, __construct_at_Namespace_ptr_3229,
    __construct_at_ObjectSlotKind_7839, __construct_at_Parameter_bf25, __construct_at_Parameter_string_c65b,
    __construct_at_ParseResult_8387, __construct_at_Signature_2997, __construct_at_Signature_4a74,
    __construct_at_SourceId_SourceId_SourceId_ptr, __construct_at_SourceId_a370, __construct_at_SourcePosition_6aa6,
    __construct_at_Statement_ptr_32b4, __construct_at_Statement_ptr_3d01, __construct_at_Symbol_ptr_fa7a,
    __construct_at_TorqueMessage_46c2, __construct_at_TorqueMessage_5c49, __construct_at_TryHandler_ptr_54a9,
    __construct_at_TryHandler_ptr_a2a7, __construct_at_TypeAlias_ptr_ac8a, __construct_at_TypeChecker_9181,
    __construct_at_TypeChecker_d955, __construct_at_TypeChecker_f195, __construct_at_TypeConstraint_a54b,
    __construct_at_TypeswitchCase_bbed, __construct_at_UnionType_ee4b, __construct_at_Value_ptr_0759,
    __construct_at_VisitResult_12c1, __construct_at_VisitResult_9ae1, __construct_at_VisitResult_d843,
    __construct_at_a049, __construct_at_a159, __construct_at_a181, __construct_at_a293, __construct_at_ac5c,
    __construct_at_b05e, __construct_at_b275, __construct_at_b572, __construct_at_bce7, __construct_at_bdde,
    __construct_at_be0d, __construct_at_c120, __construct_at_c196, __construct_at_c463, __construct_at_c487,
    __construct_at_c515, __construct_at_c8c2, __construct_at_const_Item_ptr_9cec, __construct_at_const_Item_ptr_aa3b,
    __construct_at_const_Macro_ptr_6c7c, __construct_at_const_Type_ptr_0926, __construct_at_const_Type_ptr_9236,
    __construct_at_const_Type_ptr_Type_ptr_ptr, __construct_at_d03a, __construct_at_d16e, __construct_at_d367,
    __construct_at_d53b, __construct_at_d6d2, __construct_at_da35, __construct_at_e325, __construct_at_e607,
    __construct_at_e697, __construct_at_e8aa, __construct_at_e8f8, __construct_at_e95d, __construct_at_ee76,
    __construct_at_f03c, __construct_at_f99d, __construct_at_fa16, __construct_at_fd7c, __construct_at_fe07,
    __construct_at_ffa7, __construct_at_string_ptr_1ea8, __construct_at_string_ptr_4f97,
    __construct_at_string_string_ptr, __construct_at_string_string_string_ptr,
    __construct_at_string_string_view_string_ptr, __construct_at_unique_ptr_Rule_2688,
    __construct_at_unique_ptr_Type_acef, __construct_at_usize_usize_ref_usize_ptr, __construct_at_vector_string_02df,
    __destroy_at_06f6, __destroy_at_07fb, __destroy_at_08d9, __destroy_at_1993, __destroy_at_231c, __destroy_at_26fb,
    __destroy_at_528b, __destroy_at_5510, __destroy_at_55ee, __destroy_at_6ddc, __destroy_at_6e03, __destroy_at_76f6,
    __destroy_at_809d, __destroy_at_Annotation, __destroy_at_BitField, __destroy_at_Block,
    __destroy_at_BuiltinPointerType, __destroy_at_ClassFieldExpression, __destroy_at_ConditionalAnnotation,
    __destroy_at_CppInclude, __destroy_at_Entry, __destroy_at_EnumDescription, __destroy_at_EnumEntry,
    __destroy_at_Field, __destroy_at_Instruction, __destroy_at_JsonValue, __destroy_at_KytheInlineMetadata,
    __destroy_at_LabelAndTypes, __destroy_at_LabelDeclaration, __destroy_at_LocationReference, __destroy_at_Parameter,
    __destroy_at_ParseResult, __destroy_at_Signature, __destroy_at_TemplateParameter, __destroy_at_TorqueMessage,
    __destroy_at_TypeChecker, __destroy_at_UnionType, __destroy_at_VisitResult, __destroy_at_a069, __destroy_at_b0a3,
    __destroy_at_d5ca, __destroy_at_d5dd, __destroy_at_d81f, __destroy_at_db97, __destroy_at_ec1d, __destroy_at_f5ba,
    __destroy_at_feee, __destroy_at_pair_GenericCallable_ptr_string, __destroy_at_pair_const_SourceId_set_SourceId,
    __destroy_at_pair_const_fn_Symbol, __destroy_at_pair_const_string_JsonValue,
    __destroy_at_pair_const_string_LocalValue, __destroy_at_pair_const_string_SourceId,
    __destroy_at_pair_const_string_SourcePosition, __destroy_at_pair_const_string_Symbol,
    __destroy_at_pair_const_string_VisitResult, __destroy_at_pair_const_string_bool,
    __destroy_at_pair_string_JsonValue, __destroy_at_unique_ptr_AggregateType, __destroy_at_unique_ptr_AstNode,
    __destroy_at_unique_ptr_Binding_LocalLabel, __destroy_at_unique_ptr_Binding_LocalValue,
    __destroy_at_unique_ptr_BitFieldStructType, __destroy_at_unique_ptr_Declarable,
    __destroy_at_unique_ptr_InstanceTypeTree, __destroy_at_unique_ptr_Namespace, __destroy_at_unique_ptr_Rule,
    __destroy_at_unique_ptr_Symbol, __destroy_at_unique_ptr_Type, __destroy_at_vector_Declaration_ptr,
    __destroy_at_vector_string,
};
use crate::src::torque::copies::lib::__memory::shared_ptr::__shared_ptr_emplace_ca6a;
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__optional::optional::{optional_Stack_const_Type_ptr, optional_const_Type_ptr};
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
    __Cr_pair_const_Declarable_ptr_usize_3b261, __Cr_pair_const_Declarable_ptr_usize_df493,
    __Cr_pair_const_Field_ptr_usize_5a304, __Cr_pair_const_Field_ptr_usize_6cb85,
    __Cr_pair_const_Value_ptr_usize_4884e, __Cr_pair_const_Value_ptr_usize_c6b82, pair_0c4a, pair_4759, pair_61bd,
    pair_Callable_ptr_usize, pair_DefinitionLocation_string, pair_GenericCallable_ptr_string,
    pair_SourcePosition_SourcePosition, pair_TorqueMacro_ptr_SourceId, pair_a1ab, pair_b889,
    pair_const_Callable_ptr_usize, pair_const_DefinitionLocation_string, pair_const_ExternMacro_ptr_string,
    pair_const_Field_ptr_2a5b, pair_const_SourceId_0463, pair_const_SourceId_10c5, pair_const_SourceId_4ea1,
    pair_const_SourceId_PerFileStreams, pair_const_SourceId_set_SourceId, pair_const_fn_Symbol, pair_const_i32_0c2c,
    pair_const_string_0af9, pair_const_string_2a2a, pair_const_string_3e97, pair_const_string_5287,
    pair_const_string_61c3, pair_const_string_7ce9, pair_const_string_8989, pair_const_string_JsonValue,
    pair_const_string_LocalValue, pair_const_string_SourceId, pair_const_string_SourcePosition,
    pair_const_string_Symbol, pair_const_string_VisitResult, pair_const_string_ab2a, pair_const_string_b4f6,
    pair_const_string_bool, pair_const_string_const_ClassType_ptr, pair_e64d, pair_f69b,
    pair_i32_unique_ptr_InstanceTypeTree, pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__vector::vector::vector_Declaration_ptr;
use crate::src::torque::copies::lib::list::__list_node_Block_void_ptr;
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::copies::lib::tuple::{
    __Cr_tuple_Expression_ptr_ref_1ab56, __Cr_tuple_Expression_ptr_ref_be346, tuple_ClassType_ptr_ref,
    tuple_ExternMacro_ptr_ref, tuple_SourceId_ref, tuple_fn_ref, tuple_pair_usize_Symbol_ptr_ref,
    tuple_vector_const_Type_ptr_ref,
};
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
use crate::src::torque::global_context::{CppInclude, GlobalContext_KytheInlineMetadata};
use crate::src::torque::implementation_visitor::{Binding_LocalLabel, LocationReference};
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, UnionType, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_JsonObject_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3088 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d086 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_ClassType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_ExternMacro_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Item_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_const_Type_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_46d2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e50a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_fcf9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4491 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_73ed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c09b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f8bd {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1cd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_342b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_06d9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3401 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cdeb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c460 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_941a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ceed {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_8ed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cd13 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3276 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c849 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9458 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4d1f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_cc9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e17f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ed8a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_dfb6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3bac {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c916 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3448 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3326 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_09db {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e229 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_446c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_caf8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_a1c7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_214a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ff93 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6e03 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_133e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_22f4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_9095 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_940a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_4906 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1b31 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_be25 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_fe48 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3df7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3413 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_428d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_09ec {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_0a89 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_53d4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e922 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6a5a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ae01 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ec0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_04c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_6daf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_f049 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c1c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_e3e8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2c9e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_359d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7c07 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_c9ca {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_14c6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_b079 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1ed7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d24b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_d7e2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_pair_string_JsonValue {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_182f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_2940 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_ac68 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_faab {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_1fc9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_AstNode {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_65ad {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_7751 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_3b30 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Declarable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Namespace {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Rule {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Symbol {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_unique_ptr_Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_vector_Declaration_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Annotation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Binding_LocalLabel_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BitField {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_BitFieldDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Block_ptr_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Builtin_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ClassFieldExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ConditionalAnnotation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Declarable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Declaration_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_DefinitionLocation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Entry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_EnumDescription {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_EnumEntry {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Expression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Field {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_GenericCallable_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_GenericParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_GenericType_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_KytheInlineMetadata {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Identifier_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Instruction {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Item {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_LabelAndTypes {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_LabelDeclaration {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_LocationReference {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Macro_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_MatchedInput {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Method_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_NameAndExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_NameAndTypeExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Namespace_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ObjectSlotKind {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_ParseResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_RuntimeFunction_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Signature {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SourceId {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_SourcePosition {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Statement_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_StructFieldExpression {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Symbol_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TorqueMessage {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TryHandler_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TypeAlias_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TypeChecker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TypeConstraint {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TypeExpression_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TypeswitchCase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Value_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_VisitResult {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_Parameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_TemplateParameter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct allocator_traits_allocator_JsonValue {
    pub _empty: u8,
}

impl allocator_traits_46d2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5322, __n: usize) -> *mut __hash_node_const_ClassType_ptr_void_ptr {
        allocator_5322::allocate(__a, __n)
    }
}

impl allocator_traits_e50a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_aeae, __n: usize) -> *mut __hash_node_const_Macro_ptr_void_ptr {
        allocator_aeae::allocate(__a, __n)
    }
}

impl allocator_traits_fcf9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_fa56, __n: usize) -> *mut __hash_node_2dd3 {
        allocator_fa56::allocate(__a, __n)
    }
}

impl allocator_traits_4491 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9ae8, __n: usize) -> *mut __hash_node_3120 {
        allocator_9ae8::allocate(__a, __n)
    }
}

impl allocator_traits_73ed {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5d46, __n: usize) -> *mut __hash_node_f7c6 {
        allocator_5d46::allocate(__a, __n)
    }
}

impl allocator_traits_f8bd {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4e65, __n: usize) -> *mut __hash_node_0053 {
        allocator_4e65::allocate(__a, __n)
    }
}

impl allocator_traits_1cd9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_a5f0, __n: usize) -> *mut __hash_node_0f90 {
        allocator_a5f0::allocate(__a, __n)
    }
}

impl allocator_traits_342b {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_a10f_ref_usize_d6aee(
        __a: *mut allocator_a10f,
        __n: usize,
    ) -> *mut __hash_node_0dda {
        allocator_a10f::__Cr_allocate_usize_a738b(__a, __n)
    }
}

impl allocator_traits_06d9 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_617b, __n: usize) -> *mut __hash_node_8859 {
        allocator_617b::allocate(__a, __n)
    }
}

impl allocator_traits_3401 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e4eb, __n: usize) -> *mut __hash_node_8139 {
        allocator_e4eb::allocate(__a, __n)
    }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_0e5e_ref_usize_5d3b9(
        __a: *mut allocator_0e5e,
        __n: usize,
    ) -> *mut __hash_node_459f {
        allocator_0e5e::__Cr_allocate_usize_624dd(__a, __n)
    }
}

impl allocator_traits_cdeb {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_d05e, __n: usize) -> *mut __hash_node_d4ca {
        allocator_d05e::allocate(__a, __n)
    }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_9476_ref_usize_2f389(
        __a: *mut allocator_9476,
        __n: usize,
    ) -> *mut __hash_node_5ff8 {
        allocator_9476::__Cr_allocate_usize_d477a(__a, __n)
    }
}

impl allocator_traits_c460 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_cab2, __n: usize) -> *mut __hash_node_57fd {
        allocator_cab2::allocate(__a, __n)
    }
}

impl allocator_traits_941a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4602, __n: usize) -> *mut __hash_node_0906 {
        allocator_4602::allocate(__a, __n)
    }
}

impl allocator_traits_70da {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_13de_ref_usize_7a506(
        __a: *mut allocator_13de,
        __n: usize,
    ) -> *mut __hash_node_9506 {
        allocator_13de::__Cr_allocate_usize_3ea6c(__a, __n)
    }
}

impl allocator_traits_ceed {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9344, __n: usize) -> *mut __hash_node_30c1 {
        allocator_9344::allocate(__a, __n)
    }
}

impl allocator_traits_5957 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator___hash_node_string_void_ptr_ref_usize_5e0a8(
        __a: *mut allocator___hash_node_string_void_ptr,
        __n: usize,
    ) -> *mut __hash_node_string_void_ptr {
        allocator___hash_node_string_void_ptr::__Cr_allocate_usize_48f00(__a, __n)
    }
}

impl allocator_traits_8ed2 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___hash_node_Block_ptr_void_ptr,
        __n: usize,
    ) -> *mut __hash_node_Block_ptr_void_ptr {
        allocator___hash_node_Block_ptr_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_cd13 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9202, __n: usize) -> *mut __hash_node_BuiltinPointerType_void_ptr {
        allocator_9202::allocate(__a, __n)
    }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___hash_node_UnionType_void_ptr,
        __n: usize,
    ) -> *mut __hash_node_UnionType_void_ptr {
        allocator___hash_node_UnionType_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_c849 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c9cb, __n: usize) -> *mut *mut __hash_node_base_e817 {
        allocator_c9cb::allocate(__a, __n)
    }
}

impl allocator_traits_9458 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ca71, __n: usize) -> *mut *mut __hash_node_base_6e6e {
        allocator_ca71::allocate(__a, __n)
    }
}

impl allocator_traits_4d1f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_a2f3, __n: usize) -> *mut *mut __hash_node_base_deba {
        allocator_a2f3::allocate(__a, __n)
    }
}

impl allocator_traits_cc9e {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f322, __n: usize) -> *mut *mut __hash_node_base_afdb {
        allocator_f322::allocate(__a, __n)
    }
}

impl allocator_traits_e17f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_fc92, __n: usize) -> *mut *mut __hash_node_base_3f9f {
        allocator_fc92::allocate(__a, __n)
    }
}

impl allocator_traits_dfb6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6849, __n: usize) -> *mut *mut __hash_node_base_92e5 {
        allocator_6849::allocate(__a, __n)
    }
}

impl allocator_traits_3bac {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f0b0, __n: usize) -> *mut *mut __hash_node_base_8b6f {
        allocator_f0b0::allocate(__a, __n)
    }
}

impl allocator_traits_c916 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_aecf_ref_usize_e2a27(
        __a: *mut allocator_aecf,
        __n: usize,
    ) -> *mut *mut __hash_node_base_5ed9 {
        allocator_aecf::__Cr_allocate_usize_96ef1(__a, __n)
    }
}

impl allocator_traits_3448 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e981, __n: usize) -> *mut *mut __hash_node_base_0385 {
        allocator_e981::allocate(__a, __n)
    }
}

impl allocator_traits_3326 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_1d30, __n: usize) -> *mut *mut __hash_node_base_57c6 {
        allocator_1d30::allocate(__a, __n)
    }
}

impl allocator_traits_30de {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_2c4f_ref_usize_19f7b(
        __a: *mut allocator_2c4f,
        __n: usize,
    ) -> *mut *mut __hash_node_base_db03 {
        allocator_2c4f::__Cr_allocate_usize_8b6fa(__a, __n)
    }
}

impl allocator_traits_09db {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_ed76, __n: usize) -> *mut *mut __hash_node_base_1db0 {
        allocator_ed76::allocate(__a, __n)
    }
}

impl allocator_traits_7034 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_adf1_ref_usize_0c4c1(
        __a: *mut allocator_adf1,
        __n: usize,
    ) -> *mut *mut __hash_node_base_5e66 {
        allocator_adf1::__Cr_allocate_usize_6ddcd(__a, __n)
    }
}

impl allocator_traits_e229 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_fe2a, __n: usize) -> *mut *mut __hash_node_base_b6af {
        allocator_fe2a::allocate(__a, __n)
    }
}

impl allocator_traits_446c {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_42b7, __n: usize) -> *mut *mut __hash_node_base_c57a {
        allocator_42b7::allocate(__a, __n)
    }
}

impl allocator_traits_a8ed {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_a829_ref_usize_7801f(
        __a: *mut allocator_a829,
        __n: usize,
    ) -> *mut *mut __hash_node_base_9383 {
        allocator_a829::__Cr_allocate_usize_d5367(__a, __n)
    }
}

impl allocator_traits_caf8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_05f1, __n: usize) -> *mut *mut __hash_node_base_f157 {
        allocator_05f1::allocate(__a, __n)
    }
}

impl allocator_traits_3d58 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_3095_ref_usize_037e3(
        __a: *mut allocator_3095,
        __n: usize,
    ) -> *mut *mut __hash_node_base___hash_node_string_void_ptr_ptr {
        allocator_3095::__Cr_allocate_usize_312b7(__a, __n)
    }
}

impl allocator_traits_a1c7 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_b5c4, __n: usize) -> *mut *mut __hash_node_base_9947 {
        allocator_b5c4::allocate(__a, __n)
    }
}

impl allocator_traits_214a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_2df5, __n: usize) -> *mut *mut __hash_node_base_889a {
        allocator_2df5::allocate(__a, __n)
    }
}

impl allocator_traits_ff93 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_16e1, __n: usize) -> *mut *mut __hash_node_base_d60a {
        allocator_16e1::allocate(__a, __n)
    }
}

impl allocator_traits_6e03 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___list_node_Block_void_ptr,
        __n: usize,
    ) -> *mut __list_node_Block_void_ptr {
        allocator___list_node_Block_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_133e {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_de51, __n: usize) -> *mut __shared_ptr_emplace_ca6a {
        allocator_de51::allocate(__a, __n)
    }
}

impl allocator_traits_22f4 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_299f, __n: usize) -> *mut __tree_node_const_Item_ptr_void_ptr {
        allocator_299f::allocate(__a, __n)
    }
}

impl allocator_traits_9095 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_cbad, __n: usize) -> *mut __tree_node_const_Type_ptr_void_ptr {
        allocator_cbad::allocate(__a, __n)
    }
}

impl allocator_traits_940a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_574c, __n: usize) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
        allocator_574c::allocate(__a, __n)
    }
}

impl allocator_traits_4906 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_143e, __n: usize) -> *mut __tree_node_626b {
        allocator_143e::allocate(__a, __n)
    }
}

impl allocator_traits_1b31 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_59ae, __n: usize) -> *mut __tree_node_f607 {
        allocator_59ae::allocate(__a, __n)
    }
}

impl allocator_traits_be25 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4721, __n: usize) -> *mut __tree_node_dac4 {
        allocator_4721::allocate(__a, __n)
    }
}

impl allocator_traits_fe48 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_c36b, __n: usize) -> *mut __tree_node_e233 {
        allocator_c36b::allocate(__a, __n)
    }
}

impl allocator_traits_3df7 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9528, __n: usize) -> *mut __tree_node_9539 {
        allocator_9528::allocate(__a, __n)
    }
}

impl allocator_traits_3413 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_200e, __n: usize) -> *mut __tree_node_e12c {
        allocator_200e::allocate(__a, __n)
    }
}

impl allocator_traits_428d {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_9929, __n: usize) -> *mut __tree_node_ef39 {
        allocator_9929::allocate(__a, __n)
    }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_3c13_ref_usize_a6322(
        __a: *mut allocator_3c13,
        __n: usize,
    ) -> *mut __tree_node_7f6d {
        allocator_3c13::__Cr_allocate_usize_848e3(__a, __n)
    }
}

impl allocator_traits_09ec {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_8968, __n: usize) -> *mut __tree_node_0a9b {
        allocator_8968::allocate(__a, __n)
    }
}

impl allocator_traits_a5a6 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_28b7_ref_usize_341fa(
        __a: *mut allocator_28b7,
        __n: usize,
    ) -> *mut __tree_node_2ade {
        allocator_28b7::__Cr_allocate_usize_a32db(__a, __n)
    }
}

impl allocator_traits_0a89 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_eb67, __n: usize) -> *mut __tree_node_5506 {
        allocator_eb67::allocate(__a, __n)
    }
}

impl allocator_traits_53d4 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_f9d7, __n: usize) -> *mut __tree_node_c194 {
        allocator_f9d7::allocate(__a, __n)
    }
}

impl allocator_traits_e922 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3112, __n: usize) -> *mut __tree_node_0463 {
        allocator_3112::allocate(__a, __n)
    }
}

impl allocator_traits_6a5a {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4b7e, __n: usize) -> *mut __tree_node_6fc0 {
        allocator_4b7e::allocate(__a, __n)
    }
}

impl allocator_traits_ae01 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e28e, __n: usize) -> *mut __tree_node_a8af {
        allocator_e28e::allocate(__a, __n)
    }
}

impl allocator_traits_ec0f {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_b8d9, __n: usize) -> *mut __tree_node_d861 {
        allocator_b8d9::allocate(__a, __n)
    }
}

impl allocator_traits_04c6 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_4e6e_ref_usize_0ff32(
        __a: *mut allocator_4e6e,
        __n: usize,
    ) -> *mut __tree_node_c7d7 {
        allocator_4e6e::__Cr_allocate_usize_fbbbe(__a, __n)
    }
}

impl allocator_traits_6daf {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_fda3, __n: usize) -> *mut __tree_node_087f {
        allocator_fda3::allocate(__a, __n)
    }
}

impl allocator_traits_f049 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_cbf4, __n: usize) -> *mut __tree_node_154f {
        allocator_cbf4::allocate(__a, __n)
    }
}

impl allocator_traits_c1c6 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_293a, __n: usize) -> *mut __tree_node_ebfa {
        allocator_293a::allocate(__a, __n)
    }
}

impl allocator_traits_e3e8 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_5e07, __n: usize) -> *mut __tree_node_db3d {
        allocator_5e07::allocate(__a, __n)
    }
}

impl allocator_traits_2c9e {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_d43d, __n: usize) -> *mut __tree_node_81d5 {
        allocator_d43d::allocate(__a, __n)
    }
}

impl allocator_traits_359d {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_4da8, __n: usize) -> *mut __tree_node_327a {
        allocator_4da8::allocate(__a, __n)
    }
}

impl allocator_traits_7c07 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_3a15, __n: usize) -> *mut __tree_node_4225 {
        allocator_3a15::allocate(__a, __n)
    }
}

impl allocator_traits_c9ca {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_6006, __n: usize) -> *mut __tree_node_c5c5 {
        allocator_6006::allocate(__a, __n)
    }
}

impl allocator_traits_5304 {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator___tree_node_string_void_ptr_ref_usize_6f23f(
        __a: *mut allocator___tree_node_string_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_string_void_ptr {
        allocator___tree_node_string_void_ptr::__Cr_allocate_usize_11dc8(__a, __n)
    }
}

impl allocator_traits_14c6 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_CppInclude_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_CppInclude_void_ptr {
        allocator___tree_node_CppInclude_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_b079 {
    #[inline]
    pub unsafe fn allocate(
        __a: *mut allocator___tree_node_SourceId_void_ptr,
        __n: usize,
    ) -> *mut __tree_node_SourceId_void_ptr {
        allocator___tree_node_SourceId_void_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_d7e2 {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_e390, __n: usize) -> *mut pair_61bd {
        allocator_e390::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_allocate_allocator_string_ref_usize_e85f8(
        __a: *mut allocator_string,
        __n: usize,
    ) -> *mut string {
        allocator_string::__Cr_allocate_usize_c4c42(__a, __n)
    }
}

impl allocator_traits_allocator_Block_ptr {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_Block_ptr, __n: usize) -> *mut *mut Block {
        allocator_Block_ptr::allocate(__a, __n)
    }
}

impl allocator_traits_allocator_Item {
    #[inline]
    pub unsafe fn allocate(__a: *mut allocator_Item, __n: usize) -> *mut Item { allocator_Item::allocate(__a, __n) }
}

impl allocator_traits_allocator_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_JsonObject_ptr, __p: *mut *const JsonObject, __n: usize) {
        allocator_const_JsonObject_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3088 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_AggregateType_ptr, __p: *mut *const AggregateType, __n: usize) {
        allocator_const_AggregateType_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d086 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_const_BuiltinPointerType_ptr,
        __p: *mut *const BuiltinPointerType,
        __n: usize,
    ) {
        allocator_const_BuiltinPointerType_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_ClassType_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_ClassType_ptr, __p: *mut *const ClassType, __n: usize) {
        allocator_const_ClassType_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_ExternMacro_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_ExternMacro_ptr, __p: *mut *const ExternMacro, __n: usize) {
        allocator_const_ExternMacro_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_Item_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_Item_ptr, __p: *mut *const Item, __n: usize) {
        allocator_const_Item_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_Type_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_const_Type_ptr, __p: *mut *const Type, __n: usize) {
        allocator_const_Type_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_46d2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5322, __p: *mut __hash_node_const_ClassType_ptr_void_ptr, __n: usize) {
        allocator_5322::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e50a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_aeae, __p: *mut __hash_node_const_Macro_ptr_void_ptr, __n: usize) {
        allocator_aeae::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_fcf9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_fa56, __p: *mut __hash_node_2dd3, __n: usize) {
        allocator_fa56::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4491 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9ae8, __p: *mut __hash_node_3120, __n: usize) {
        allocator_9ae8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_73ed {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5d46, __p: *mut __hash_node_f7c6, __n: usize) {
        allocator_5d46::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c09b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8ea8, __p: *mut __hash_node_ed6e, __n: usize) {
        allocator_8ea8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f8bd {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4e65, __p: *mut __hash_node_0053, __n: usize) {
        allocator_4e65::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1cd9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a5f0, __p: *mut __hash_node_0f90, __n: usize) {
        allocator_a5f0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_342b {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a10f, __p: *mut __hash_node_0dda, __n: usize) {
        allocator_a10f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_06d9 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_617b, __p: *mut __hash_node_8859, __n: usize) {
        allocator_617b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3401 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e4eb, __p: *mut __hash_node_8139, __n: usize) {
        allocator_e4eb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_cdeb {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d05e, __p: *mut __hash_node_d4ca, __n: usize) {
        allocator_d05e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_9476_ref___hash_node_5ff8_ptr_usize_4b766(
        __a: *mut allocator_9476,
        __p: *mut __hash_node_5ff8,
        __n: usize,
    ) {
        allocator_9476::__Cr_deallocate___hash_node_5ff8_ptr_usize_b78c4(__a, __p, __n);
    }
}

impl allocator_traits_c460 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_cab2, __p: *mut __hash_node_57fd, __n: usize) {
        allocator_cab2::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_941a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4602, __p: *mut __hash_node_0906, __n: usize) {
        allocator_4602::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ceed {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9344, __p: *mut __hash_node_30c1, __n: usize) {
        allocator_9344::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_8ed2 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___hash_node_Block_ptr_void_ptr,
        __p: *mut __hash_node_Block_ptr_void_ptr,
        __n: usize,
    ) {
        allocator___hash_node_Block_ptr_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_cd13 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9202, __p: *mut __hash_node_BuiltinPointerType_void_ptr, __n: usize) {
        allocator_9202::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___hash_node_UnionType_void_ptr,
        __p: *mut __hash_node_UnionType_void_ptr,
        __n: usize,
    ) {
        allocator___hash_node_UnionType_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c849 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c9cb, __p: *mut *mut __hash_node_base_e817, __n: usize) {
        allocator_c9cb::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9458 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ca71, __p: *mut *mut __hash_node_base_6e6e, __n: usize) {
        allocator_ca71::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4d1f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_a2f3, __p: *mut *mut __hash_node_base_deba, __n: usize) {
        allocator_a2f3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_cc9e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f322, __p: *mut *mut __hash_node_base_afdb, __n: usize) {
        allocator_f322::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e17f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_fc92, __p: *mut *mut __hash_node_base_3f9f, __n: usize) {
        allocator_fc92::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ed8a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1edc, __p: *mut *mut __hash_node_base_d0b8, __n: usize) {
        allocator_1edc::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_dfb6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6849, __p: *mut *mut __hash_node_base_92e5, __n: usize) {
        allocator_6849::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3bac {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f0b0, __p: *mut *mut __hash_node_base_8b6f, __n: usize) {
        allocator_f0b0::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c916 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_aecf_ref___hash_node_base_5ed9_ptr_pt_93620(
        __a: *mut allocator_aecf,
        __p: *mut *mut __hash_node_base_5ed9,
        __n: usize,
    ) {
        allocator_aecf::__Cr_deallocate___hash_node_base_5ed9_ptr_ptr_usize_d0588(__a, __p, __n);
    }
}

impl allocator_traits_3448 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e981, __p: *mut *mut __hash_node_base_0385, __n: usize) {
        allocator_e981::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3326 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_1d30, __p: *mut *mut __hash_node_base_57c6, __n: usize) {
        allocator_1d30::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_09db {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ed76, __p: *mut *mut __hash_node_base_1db0, __n: usize) {
        allocator_ed76::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7034 {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_adf1_ref___hash_node_base_5e66_ptr_pt_a0ee4(
        __a: *mut allocator_adf1,
        __p: *mut *mut __hash_node_base_5e66,
        __n: usize,
    ) {
        allocator_adf1::__Cr_deallocate___hash_node_base_5e66_ptr_ptr_usize_53cdc(__a, __p, __n);
    }
}

impl allocator_traits_e229 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_fe2a, __p: *mut *mut __hash_node_base_b6af, __n: usize) {
        allocator_fe2a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_446c {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_42b7, __p: *mut *mut __hash_node_base_c57a, __n: usize) {
        allocator_42b7::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_caf8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_05f1, __p: *mut *mut __hash_node_base_f157, __n: usize) {
        allocator_05f1::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_a1c7 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b5c4, __p: *mut *mut __hash_node_base_9947, __n: usize) {
        allocator_b5c4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_214a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_2df5, __p: *mut *mut __hash_node_base_889a, __n: usize) {
        allocator_2df5::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ff93 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_16e1, __p: *mut *mut __hash_node_base_d60a, __n: usize) {
        allocator_16e1::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6e03 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___list_node_Block_void_ptr,
        __p: *mut __list_node_Block_void_ptr,
        __n: usize,
    ) {
        allocator___list_node_Block_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_133e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_de51, __p: *mut __shared_ptr_emplace_ca6a, __n: usize) {
        allocator_de51::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_22f4 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_299f, __p: *mut __tree_node_const_Item_ptr_void_ptr, __n: usize) {
        allocator_299f::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_9095 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_cbad, __p: *mut __tree_node_const_Type_ptr_void_ptr, __n: usize) {
        allocator_cbad::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_940a {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_574c,
        __p: *mut __tree_node___value_type_fn_Symbol_void_ptr,
        __n: usize,
    ) {
        allocator_574c::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_4906 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_143e, __p: *mut __tree_node_626b, __n: usize) {
        allocator_143e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1b31 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_59ae, __p: *mut __tree_node_f607, __n: usize) {
        allocator_59ae::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_be25 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4721, __p: *mut __tree_node_dac4, __n: usize) {
        allocator_4721::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_fe48 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_c36b, __p: *mut __tree_node_e233, __n: usize) {
        allocator_c36b::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3df7 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9528, __p: *mut __tree_node_9539, __n: usize) {
        allocator_9528::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3413 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_200e, __p: *mut __tree_node_e12c, __n: usize) {
        allocator_200e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_428d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_9929, __p: *mut __tree_node_ef39, __n: usize) {
        allocator_9929::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_09ec {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_8968, __p: *mut __tree_node_0a9b, __n: usize) {
        allocator_8968::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_0a89 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_eb67, __p: *mut __tree_node_5506, __n: usize) {
        allocator_eb67::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_53d4 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_f9d7, __p: *mut __tree_node_c194, __n: usize) {
        allocator_f9d7::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e922 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3112, __p: *mut __tree_node_0463, __n: usize) {
        allocator_3112::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6a5a {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4b7e, __p: *mut __tree_node_6fc0, __n: usize) {
        allocator_4b7e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ae01 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e28e, __p: *mut __tree_node_a8af, __n: usize) {
        allocator_e28e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ec0f {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_b8d9, __p: *mut __tree_node_d861, __n: usize) {
        allocator_b8d9::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_04c6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4e6e, __p: *mut __tree_node_c7d7, __n: usize) {
        allocator_4e6e::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_6daf {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_fda3, __p: *mut __tree_node_087f, __n: usize) {
        allocator_fda3::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_f049 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_cbf4, __p: *mut __tree_node_154f, __n: usize) {
        allocator_cbf4::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c1c6 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_293a, __p: *mut __tree_node_ebfa, __n: usize) {
        allocator_293a::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_e3e8 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_5e07, __p: *mut __tree_node_db3d, __n: usize) {
        allocator_5e07::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2c9e {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_d43d, __p: *mut __tree_node_81d5, __n: usize) {
        allocator_d43d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_359d {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_4da8, __p: *mut __tree_node_327a, __n: usize) {
        allocator_4da8::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7c07 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_3a15, __p: *mut __tree_node_4225, __n: usize) {
        allocator_3a15::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_c9ca {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6006, __p: *mut __tree_node_c5c5, __n: usize) {
        allocator_6006::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_14c6 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_CppInclude_void_ptr,
        __p: *mut __tree_node_CppInclude_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_CppInclude_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_b079 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator___tree_node_SourceId_void_ptr,
        __p: *mut __tree_node_SourceId_void_ptr,
        __n: usize,
    ) {
        allocator___tree_node_SourceId_void_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1ed7 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e41d, __p: *mut __tree_node_SourcePosition_void_ptr, __n: usize) {
        allocator_e41d::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d24b {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_optional_const_Type_ptr,
        __p: *mut optional_const_Type_ptr,
        __n: usize,
    ) {
        allocator_optional_const_Type_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_d7e2 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_e390, __p: *mut pair_61bd, __n: usize) {
        allocator_e390::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_pair_string_JsonValue, __p: *mut pair_string_JsonValue, __n: usize) {
        allocator_pair_string_JsonValue::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_182f {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_GenericCallable_ptr_string,
        __p: *mut pair_GenericCallable_ptr_string,
        __n: usize,
    ) {
        allocator_pair_GenericCallable_ptr_string::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_2940 {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_6962, __p: *mut pair_SourcePosition_SourcePosition, __n: usize) {
        allocator_6962::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_ac68 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_pair_TorqueMacro_ptr_SourceId,
        __p: *mut pair_TorqueMacro_ptr_SourceId,
        __n: usize,
    ) {
        allocator_pair_TorqueMacro_ptr_SourceId::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_faab {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_InstanceTypeTree,
        __p: *mut unique_ptr_InstanceTypeTree,
        __n: usize,
    ) {
        allocator_unique_ptr_InstanceTypeTree::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_1fc9 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_AggregateType,
        __p: *mut unique_ptr_AggregateType,
        __n: usize,
    ) {
        allocator_unique_ptr_AggregateType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_AstNode {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_AstNode, __p: *mut unique_ptr_AstNode, __n: usize) {
        allocator_unique_ptr_AstNode::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_65ad {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_Binding_LocalLabel,
        __p: *mut unique_ptr_Binding_LocalLabel,
        __n: usize,
    ) {
        allocator_unique_ptr_Binding_LocalLabel::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_7751 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_Binding_LocalValue,
        __p: *mut unique_ptr_Binding_LocalValue,
        __n: usize,
    ) {
        allocator_unique_ptr_Binding_LocalValue::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_3b30 {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_unique_ptr_BitFieldStructType,
        __p: *mut unique_ptr_BitFieldStructType,
        __n: usize,
    ) {
        allocator_unique_ptr_BitFieldStructType::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Declarable {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Declarable, __p: *mut unique_ptr_Declarable, __n: usize) {
        allocator_unique_ptr_Declarable::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Namespace {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Namespace, __p: *mut unique_ptr_Namespace, __n: usize) {
        allocator_unique_ptr_Namespace::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Rule {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Rule, __p: *mut unique_ptr_Rule, __n: usize) {
        allocator_unique_ptr_Rule::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Symbol {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Symbol, __p: *mut unique_ptr_Symbol, __n: usize) {
        allocator_unique_ptr_Symbol::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_unique_ptr_Type {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_unique_ptr_Type, __p: *mut unique_ptr_Type, __n: usize) {
        allocator_unique_ptr_Type::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_string {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_string, __p: *mut vector_string, __n: usize) {
        allocator_vector_string::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_vector_Declaration_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_vector_Declaration_ptr, __p: *mut vector_Declaration_ptr, __n: usize) {
        allocator_vector_Declaration_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Annotation {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Annotation, __p: *mut Annotation, __n: usize) {
        allocator_Annotation::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_Binding_LocalLabel_ptr,
        __p: *mut *mut Binding_LocalLabel,
        __n: usize,
    ) {
        allocator_Binding_LocalLabel_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BitField {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BitField, __p: *mut BitField, __n: usize) {
        allocator_BitField::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_BitFieldDeclaration {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_BitFieldDeclaration, __p: *mut BitFieldDeclaration, __n: usize) {
        allocator_BitFieldDeclaration::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Block_ptr_ptr, __p: *mut *mut *mut Block, __n: usize) {
        allocator_Block_ptr_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Block_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Block_ptr, __p: *mut *mut Block, __n: usize) {
        allocator_Block_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Builtin_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Builtin_ptr, __p: *mut *mut Builtin, __n: usize) {
        allocator_Builtin_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ClassFieldExpression {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ClassFieldExpression, __p: *mut ClassFieldExpression, __n: usize) {
        allocator_ClassFieldExpression::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ConditionalAnnotation {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ConditionalAnnotation, __p: *mut ConditionalAnnotation, __n: usize) {
        allocator_ConditionalAnnotation::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Declarable_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Declarable_ptr, __p: *mut *mut Declarable, __n: usize) {
        allocator_Declarable_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Declaration_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Declaration_ptr, __p: *mut *mut Declaration, __n: usize) {
        allocator_Declaration_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_DefinitionLocation {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_DefinitionLocation, __p: *mut DefinitionLocation, __n: usize) {
        allocator_DefinitionLocation::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Entry, __p: *mut EnumDescription_Entry, __n: usize) {
        allocator_Entry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_EnumDescription {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_EnumDescription, __p: *mut EnumDescription, __n: usize) {
        allocator_EnumDescription::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_EnumEntry {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_EnumEntry, __p: *mut EnumEntry, __n: usize) {
        allocator_EnumEntry::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Expression_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Expression_ptr, __p: *mut *mut Expression, __n: usize) {
        allocator_Expression_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Field {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Field, __p: *mut Field, __n: usize) {
        allocator_Field::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_GenericCallable_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_GenericCallable_ptr, __p: *mut *mut GenericCallable, __n: usize) {
        allocator_GenericCallable_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_GenericParameter {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_GenericParameter, __p: *mut GenericParameter, __n: usize) {
        allocator_GenericParameter::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_GenericType_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_GenericType_ptr, __p: *mut *mut GenericType, __n: usize) {
        allocator_GenericType_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_KytheInlineMetadata {
    #[inline]
    pub unsafe fn deallocate(
        __a: *mut allocator_KytheInlineMetadata,
        __p: *mut GlobalContext_KytheInlineMetadata,
        __n: usize,
    ) {
        allocator_KytheInlineMetadata::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Identifier_ptr, __p: *mut *mut Identifier, __n: usize) {
        allocator_Identifier_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Instruction {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Instruction, __p: *mut Instruction, __n: usize) {
        allocator_Instruction::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Item {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Item, __p: *mut Item, __n: usize) {
        allocator_Item::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_LabelAndTypes {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_LabelAndTypes, __p: *mut LabelAndTypes, __n: usize) {
        allocator_LabelAndTypes::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_LabelDeclaration {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_LabelDeclaration, __p: *mut LabelDeclaration, __n: usize) {
        allocator_LabelDeclaration::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Macro_ptr, __p: *mut *mut Macro, __n: usize) {
        allocator_Macro_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_MatchedInput {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_MatchedInput, __p: *mut MatchedInput, __n: usize) {
        allocator_MatchedInput::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Method_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Method_ptr, __p: *mut *mut Method, __n: usize) {
        allocator_Method_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_NameAndExpression {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_NameAndExpression, __p: *mut NameAndExpression, __n: usize) {
        allocator_NameAndExpression::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_NameAndTypeExpression {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_NameAndTypeExpression, __p: *mut NameAndTypeExpression, __n: usize) {
        allocator_NameAndTypeExpression::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Namespace_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Namespace_ptr, __p: *mut *mut Namespace, __n: usize) {
        allocator_Namespace_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ObjectSlotKind {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ObjectSlotKind, __p: *mut ObjectSlotKind, __n: usize) {
        allocator_ObjectSlotKind::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_ParseResult {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_ParseResult, __p: *mut ParseResult, __n: usize) {
        allocator_ParseResult::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_RuntimeFunction_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_RuntimeFunction_ptr, __p: *mut *mut RuntimeFunction, __n: usize) {
        allocator_RuntimeFunction_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Signature {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Signature, __p: *mut Signature, __n: usize) {
        allocator_Signature::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SourceId {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SourceId, __p: *mut SourceId, __n: usize) {
        allocator_SourceId::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_SourcePosition {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_SourcePosition, __p: *mut SourcePosition, __n: usize) {
        allocator_SourcePosition::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Statement_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Statement_ptr, __p: *mut *mut Statement, __n: usize) {
        allocator_Statement_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_StructFieldExpression {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_StructFieldExpression, __p: *mut StructFieldExpression, __n: usize) {
        allocator_StructFieldExpression::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Symbol_ptr, __p: *mut *mut Symbol, __n: usize) {
        allocator_Symbol_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_deallocate_allocator_TorqueMessage_ref_TorqueMessage_ptr_u_12707(
        __a: *mut allocator_TorqueMessage,
        __p: *mut TorqueMessage,
        __n: usize,
    ) {
        allocator_TorqueMessage::__Cr_deallocate_TorqueMessage_ptr_usize_d186d(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TryHandler_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TryHandler_ptr, __p: *mut *mut TryHandler, __n: usize) {
        allocator_TryHandler_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TypeAlias_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TypeAlias_ptr, __p: *mut *mut TypeAlias, __n: usize) {
        allocator_TypeAlias_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TypeChecker {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TypeChecker, __p: *mut TypeChecker, __n: usize) {
        allocator_TypeChecker::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TypeConstraint {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TypeConstraint, __p: *mut TypeConstraint, __n: usize) {
        allocator_TypeConstraint::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TypeExpression_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TypeExpression_ptr, __p: *mut *mut TypeExpression, __n: usize) {
        allocator_TypeExpression_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TypeswitchCase {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TypeswitchCase, __p: *mut TypeswitchCase, __n: usize) {
        allocator_TypeswitchCase::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Value_ptr {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Value_ptr, __p: *mut *mut Value, __n: usize) {
        allocator_Value_ptr::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_VisitResult {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_VisitResult, __p: *mut VisitResult, __n: usize) {
        allocator_VisitResult::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_Parameter {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_Parameter, __p: *mut Function_Parameter, __n: usize) {
        allocator_Parameter::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_TemplateParameter {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_TemplateParameter, __p: *mut TemplateParameter, __n: usize) {
        allocator_TemplateParameter::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn deallocate(__a: *mut allocator_JsonValue, __p: *mut JsonValue, __n: usize) {
        allocator_JsonValue::deallocate(__a, __p, __n);
    }
}

impl allocator_traits_allocator_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn construct_12bb(
        p1: allocator_const_JsonObject_ptr,
        __p: *mut *const JsonObject,
        __args: *const JsonObject,
    ) {
        __construct_at_53eb(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c466(
        p1: allocator_const_JsonObject_ptr,
        __p: *mut *const JsonObject,
        __args: *const JsonObject,
    ) {
        __construct_at_3f86(__p, __args);
    }
}

impl allocator_traits_3088 {
    #[inline]
    pub unsafe fn construct_77b8(
        p1: allocator_const_AggregateType_ptr,
        __p: *mut *const AggregateType,
        __args: *const AggregateType,
    ) {
        __construct_at_7b19(__p, __args);
    }
}

impl allocator_traits_d086 {
    #[inline]
    pub unsafe fn construct_2f49(
        p1: allocator_const_BuiltinPointerType_ptr,
        __p: *mut *const BuiltinPointerType,
        __args: *const BuiltinPointerType,
    ) {
        __construct_at_1b29(__p, __args);
    }
}

impl allocator_traits_allocator_const_ClassType_ptr {
    #[inline]
    pub unsafe fn construct_afee(
        p1: allocator_const_ClassType_ptr,
        __p: *mut *const ClassType,
        __args: *const ClassType,
    ) {
        __construct_at_f03c(__p, __args);
    }
}

impl allocator_traits_allocator_const_ExternMacro_ptr {
    #[inline]
    pub unsafe fn construct_d339(
        p1: allocator_const_ExternMacro_ptr,
        __p: *mut *const ExternMacro,
        __args: *const ExternMacro,
    ) {
        __construct_at_c196(__p, __args);
    }
}

impl allocator_traits_allocator_const_Item_ptr {
    #[inline]
    pub unsafe fn construct_const_Item_ptr_const_Item_ptr_0(
        p1: allocator_const_Item_ptr,
        __p: *mut *const Item,
        __args: *const Item,
    ) {
        __construct_at_const_Item_ptr_9cec(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_const_Item_ptr_Item_ptr_ref_0(
        p1: allocator_const_Item_ptr,
        __p: *mut *const Item,
        __args: *const Item,
    ) {
        __construct_at_const_Item_ptr_aa3b(__p, __args);
    }
}

impl allocator_traits_allocator_const_Type_ptr {
    #[inline]
    pub unsafe fn construct_const_Type_ptr_0(p1: allocator_const_Type_ptr, __p: *mut *const Type) {
        __construct_at_const_Type_ptr_Type_ptr_ptr(__p);
    }

    #[inline]
    pub unsafe fn construct_const_Type_ptr_const_Type_ptr_0(
        p1: allocator_const_Type_ptr,
        __p: *mut *const Type,
        __args: *const Type,
    ) {
        __construct_at_const_Type_ptr_9236(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_const_Type_ptr_Type_ptr_ref_0(
        p1: allocator_const_Type_ptr,
        __p: *mut *const Type,
        __args: *const Type,
    ) {
        __construct_at_const_Type_ptr_0926(__p, __args);
    }
}

impl allocator_traits_46d2 {
    #[inline]
    pub unsafe fn construct_da3a(p1: allocator_5322, __p: *mut *const ClassType, __args: *const ClassType) {
        __construct_at_4917(__p, __args);
    }
}

impl allocator_traits_e50a {
    #[inline]
    pub unsafe fn construct_const_Macro_ptr_Macro_ptr_ref_0(
        p1: allocator_aeae,
        __p: *mut *const Macro,
        __args: *const Macro,
    ) {
        __construct_at_const_Macro_ptr_6c7c(__p, __args);
    }
}

impl allocator_traits_fcf9 {
    #[inline]
    pub unsafe fn construct_9696(
        p1: allocator_fa56,
        __p: *mut pair_0c4a,
        __args: piecewise_construct_t,
        __args_4: tuple_ClassType_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_228d(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_4491 {
    #[inline]
    pub unsafe fn construct_4cae(
        p1: allocator_9ae8,
        __p: *mut __Cr_pair_const_Declarable_ptr_usize_3b261,
        __args: __Cr_pair_const_Declarable_ptr_usize_df493,
    ) {
        __construct_at_d6d2(__p, __args);
    }
}

impl allocator_traits_73ed {
    #[inline]
    pub unsafe fn construct_3741(
        p1: allocator_5d46,
        __p: *mut pair_a1ab,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_Expression_ptr_ref_1ab56,
        __args_5: tuple,
    ) {
        __construct_at_d367(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_c14d(
        p1: allocator_5d46,
        __p: *mut pair_a1ab,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_Expression_ptr_ref_be346,
        __args_5: tuple,
    ) {
        __construct_at_fe07(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_f8bd {
    #[inline]
    pub unsafe fn construct_2612(
        p1: allocator_4e65,
        __p: *mut __Cr_pair_const_Field_ptr_usize_6cb85,
        __args: __Cr_pair_const_Field_ptr_usize_5a304,
    ) {
        __construct_at_fd7c(__p, __args);
    }
}

impl allocator_traits_1cd9 {
    #[inline]
    pub unsafe fn construct_c997(
        p1: allocator_a5f0,
        __p: *mut __Cr_pair_const_Value_ptr_usize_c6b82,
        __args: __Cr_pair_const_Value_ptr_usize_4884e,
    ) {
        __construct_at_2e54(__p, __args);
    }
}

impl allocator_traits_342b {
    #[inline]
    pub unsafe fn construct_d6af(
        p1: allocator_a10f,
        __p: *mut pair_const_string_bool,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_1b06(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_06d9 {
    #[inline]
    pub unsafe fn construct_f497(
        p1: allocator_617b,
        __p: *mut pair_const_string_5287,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_9943(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_3401 {
    #[inline]
    pub unsafe fn construct_d0cc(
        p1: allocator_e4eb,
        __p: *mut pair_const_string_0af9,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_32cc(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn construct_7a34(
        p1: allocator_0e5e,
        __p: *mut pair_const_string_string,
        __args: *const pair_const_string_string,
    ) {
        __construct_at_b275(__p, __args);
    }
}

impl allocator_traits_cdeb {
    #[inline]
    pub unsafe fn construct_da85(
        p1: allocator_d05e,
        __p: *mut pair_const_string_b4f6,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_61f2(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn construct_8593(
        p1: allocator_9476,
        __p: *mut pair_const_string_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_1e20(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_c460 {
    #[inline]
    pub unsafe fn construct_a594(
        p1: allocator_cab2,
        __p: *mut pair_b889,
        __args: piecewise_construct_t,
        __args_4: tuple_vector_const_Type_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_c120(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_941a {
    #[inline]
    pub unsafe fn construct_9648(
        p1: allocator_4602,
        __p: *mut pair_f69b,
        __args: piecewise_construct_t,
        __args_4: tuple_vector_const_Type_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_c8c2(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_70da {
    #[inline]
    pub unsafe fn construct_a67f(p1: allocator_13de, __p: *mut pair_const_usize_usize, __args: pair_usize_usize) {
        __construct_at_e95d(__p, __args);
    }
}

impl allocator_traits_ceed {
    #[inline]
    pub unsafe fn construct_d852(
        p1: allocator_9344,
        __p: *mut pair_const_Callable_ptr_usize,
        __args: pair_Callable_ptr_usize,
    ) {
        __construct_at_461e(__p, __args);
    }
}

impl allocator_traits_5957 {
    #[inline]
    pub unsafe fn __Cr_construct_string_string_ref_0_allocator___hash_node_string_void_ptr_ref_strin_385d0(
        p1: allocator___hash_node_string_void_ptr,
        __p: *mut string,
        __args: *const string,
    ) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_4d227(__p, __args);
    }
}

impl allocator_traits_8ed2 {
    #[inline]
    pub unsafe fn construct_Block_ptr_Block_ptr_ref_0(
        p1: allocator___hash_node_Block_ptr_void_ptr,
        __p: *mut *mut Block,
        __args: *mut Block,
    ) {
        __construct_at_Block_ptr_d560(__p, __args);
    }
}

impl allocator_traits_cd13 {
    #[inline]
    pub unsafe fn construct_e3fd(p1: allocator_9202, __p: *mut BuiltinPointerType, __args: *mut BuiltinPointerType) {
        __construct_at_5b54(__p, __args);
    }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn construct_UnionType_UnionType_0(
        p1: allocator___hash_node_UnionType_void_ptr,
        __p: *mut UnionType,
        __args: *mut UnionType,
    ) {
        __construct_at_UnionType_ee4b(__p, __args);
    }
}

impl allocator_traits_6e03 {
    #[inline]
    pub unsafe fn construct_Block_52c5(
        p1: allocator___list_node_Block_void_ptr,
        __p: *mut Block,
        __args: *mut ControlFlowGraph,
        __args_4: usize,
        __args_5: *mut optional_Stack_const_Type_ptr,
        __args_6: *mut bool,
    ) {
        __construct_at_Block_eab7(__p, __args, __args_4, __args_5, __args_6);
    }
}

impl allocator_traits_22f4 {
    #[inline]
    pub unsafe fn construct_const_Item_ptr_const_Item_ptr_0(
        p1: allocator_299f,
        __p: *mut *const Item,
        __args: *const Item,
    ) {
        __construct_at_const_Item_ptr_9cec(__p, __args);
    }
}

impl allocator_traits_9095 {
    #[inline]
    pub unsafe fn construct_const_Type_ptr_const_Type_ptr_0(
        p1: allocator_cbad,
        __p: *mut *const Type,
        __args: *const Type,
    ) {
        __construct_at_const_Type_ptr_9236(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_const_Type_ptr_Type_ptr_ref_0(
        p1: allocator_cbad,
        __p: *mut *const Type,
        __args: *const Type,
    ) {
        __construct_at_const_Type_ptr_0926(__p, __args);
    }
}

impl allocator_traits_940a {
    #[inline]
    pub unsafe fn construct_bf9e(
        p1: allocator_574c,
        __p: *mut pair_const_fn_Symbol,
        __args: piecewise_construct_t,
        __args_4: tuple_fn_ref,
        __args_5: tuple,
    ) {
        __construct_at_c463(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_4906 {
    #[inline]
    pub unsafe fn construct_abc0(
        p1: allocator_143e,
        __p: *mut pair_const_ExternMacro_ptr_string,
        __args: piecewise_construct_t,
        __args_4: tuple_ExternMacro_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_a293(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_1b31 {
    #[inline]
    pub unsafe fn construct_0d01(
        p1: allocator_59ae,
        __p: *mut pair_const_i32_0c2c,
        __args: *mut pair_i32_unique_ptr_InstanceTypeTree,
    ) {
        __construct_at_d53b(__p, __args);
    }
}

impl allocator_traits_be25 {
    #[inline]
    pub unsafe fn construct_4d6d(
        p1: allocator_4721,
        __p: *mut pair_const_string_8989,
        __args: *const string,
        __args_4: *mut *const JsonObject,
    ) {
        __construct_at_a159(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_f161(
        p1: allocator_4721,
        __p: *mut pair_const_string_8989,
        __args: *mut string,
        __args_4: *mut *const JsonObject,
    ) {
        __construct_at_d16e(__p, __args, __args_4);
    }
}

impl allocator_traits_fe48 {
    #[inline]
    pub unsafe fn construct_24db(
        p1: allocator_c36b,
        __p: *mut pair_const_string_61c3,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_be0d(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_3df7 {
    #[inline]
    pub unsafe fn construct_61c0(
        p1: allocator_9528,
        __p: *mut pair_const_string_const_ClassType_ptr,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_69bc(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_3413 {
    #[inline]
    pub unsafe fn construct_eebc(
        p1: allocator_200e,
        __p: *mut pair_const_string_2a2a,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_14c4(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_428d {
    #[inline]
    pub unsafe fn construct_c23a(
        p1: allocator_9929,
        __p: *mut pair_const_string_ab2a,
        __args: *mut pair_const_string_ab2a,
    ) {
        __construct_at_0a1e(__p, __args);
    }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn construct_6616(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: *const pair_const_string_string,
    ) {
        __construct_at_b275(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_de5c(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_e325(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_e132(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_7fc7(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_b755(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: *mut pair_const_string_string,
    ) {
        __construct_at_8712(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_39cb(
        p1: allocator_3c13,
        __p: *mut pair_const_string_string,
        __args: *mut string,
        __args_4: *const string,
    ) {
        __construct_at_85a9(__p, __args, __args_4);
    }
}

impl allocator_traits_09ec {
    #[inline]
    pub unsafe fn construct_5d91(
        p1: allocator_8968,
        __p: *mut pair_const_string_7ce9,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_4c6e(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_a5a6 {
    #[inline]
    pub unsafe fn construct_6a15(
        p1: allocator_28b7,
        __p: *mut pair_const_string_usize,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_1e20(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_0a89 {
    #[inline]
    pub unsafe fn construct_9aaf(
        p1: allocator_eb67,
        __p: *mut pair_const_string_3e97,
        __args: *const string,
        __args_4: *mut *mut BitFieldStructDeclaration,
    ) {
        __construct_at_ffa7(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_db86(
        p1: allocator_eb67,
        __p: *mut pair_const_string_3e97,
        __args: *mut string,
        __args_4: *mut *mut BitFieldStructDeclaration,
    ) {
        __construct_at_f99d(__p, __args, __args_4);
    }
}

impl allocator_traits_53d4 {
    #[inline]
    pub unsafe fn construct_7994(
        p1: allocator_f9d7,
        __p: *mut pair_const_string_LocalValue,
        __args: *mut pair_const_string_LocalValue,
    ) {
        __construct_at_1778(__p, __args);
    }
}

impl allocator_traits_e922 {
    #[inline]
    pub unsafe fn construct_92f2(
        p1: allocator_3112,
        __p: *mut pair_const_string_SourceId,
        __args: *mut string,
        __args_4: *mut SourceId,
    ) {
        __construct_at_25e4(__p, __args, __args_4);
    }
}

impl allocator_traits_6a5a {
    #[inline]
    pub unsafe fn construct_8453(
        p1: allocator_4b7e,
        __p: *mut pair_const_string_SourcePosition,
        __args: *const string,
        __args_4: *mut SourcePosition,
    ) {
        __construct_at_679b(__p, __args, __args_4);
    }
}

impl allocator_traits_ae01 {
    #[inline]
    pub unsafe fn construct_f60d(
        p1: allocator_e28e,
        __p: *mut pair_const_string_Symbol,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_c515(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_ec0f {
    #[inline]
    pub unsafe fn construct_f9f3(
        p1: allocator_b8d9,
        __p: *mut pair_const_string_VisitResult,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_1c18(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_04c6 {
    #[inline]
    pub unsafe fn construct_eb5d(
        p1: allocator_4e6e,
        __p: *mut pair_const_string_JsonValue,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_3e9f0,
        __args_5: tuple,
    ) {
        __construct_at_9a46(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_c4b6(
        p1: allocator_4e6e,
        __p: *mut pair_const_string_JsonValue,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_c487(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_c6c5(
        p1: allocator_4e6e,
        __p: *mut pair_const_string_JsonValue,
        __args: *mut pair_string_JsonValue,
    ) {
        __construct_at_5722(__p, __args);
    }
}

impl allocator_traits_6daf {
    #[inline]
    pub unsafe fn construct_839e(p1: allocator_fda3, __p: *mut pair_4759, __args: *mut pair_e64d) {
        __construct_at_1cbf(__p, __args);
    }
}

impl allocator_traits_f049 {
    #[inline]
    pub unsafe fn construct_ef23(
        p1: allocator_cbf4,
        __p: *mut pair_const_DefinitionLocation_string,
        __args: *mut pair_DefinitionLocation_string,
    ) {
        __construct_at_83cd(__p, __args);
    }
}

impl allocator_traits_c1c6 {
    #[inline]
    pub unsafe fn construct_9eba(
        p1: allocator_293a,
        __p: *mut pair_const_SourceId_set_SourceId,
        __args: piecewise_construct_t,
        __args_4: tuple_SourceId_ref,
        __args_5: tuple,
    ) {
        __construct_at_961f(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_e3e8 {
    #[inline]
    pub unsafe fn construct_3143(
        p1: allocator_5e07,
        __p: *mut pair_const_SourceId_10c5,
        __args: piecewise_construct_t,
        __args_4: tuple_SourceId_ref,
        __args_5: tuple,
    ) {
        __construct_at_0bd6(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_2c9e {
    #[inline]
    pub unsafe fn construct_bd7e(
        p1: allocator_d43d,
        __p: *mut pair_const_SourceId_0463,
        __args: piecewise_construct_t,
        __args_4: tuple_SourceId_ref,
        __args_5: tuple,
    ) {
        __construct_at_d03a(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_359d {
    #[inline]
    pub unsafe fn construct_5dd5(
        p1: allocator_4da8,
        __p: *mut pair_const_SourceId_PerFileStreams,
        __args: piecewise_construct_t,
        __args_4: tuple_SourceId_ref,
        __args_5: tuple,
    ) {
        __construct_at_da35(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_7c07 {
    #[inline]
    pub unsafe fn construct_d60f(
        p1: allocator_3a15,
        __p: *mut pair_const_SourceId_4ea1,
        __args: piecewise_construct_t,
        __args_4: tuple_SourceId_ref,
        __args_5: tuple,
    ) {
        __construct_at_0c21(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_c9ca {
    #[inline]
    pub unsafe fn construct_32c5(
        p1: allocator_6006,
        __p: *mut pair_TorqueMacro_ptr_SourceId,
        __args: pair_TorqueMacro_ptr_SourceId,
    ) {
        __construct_at_4405(__p, __args);
    }
}

impl allocator_traits_5304 {
    #[inline]
    pub unsafe fn __Cr_construct_string_string_ref_0_allocator___tree_node_string_void_ptr_ref_strin_72841(
        p1: allocator___tree_node_string_void_ptr,
        __p: *mut string,
        __args: *const string,
    ) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_4d227(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_0_allocator___tree_node_string_void_ptr_ref_strin_c85dd(
        p1: allocator___tree_node_string_void_ptr,
        __p: *mut string,
        __args: *mut string,
    ) {
        __construct_at_string_string_string_ptr(__p, __args);
    }
}

impl allocator_traits_14c6 {
    #[inline]
    pub unsafe fn construct_CppInclude_CppInclude_0(
        p1: allocator___tree_node_CppInclude_void_ptr,
        __p: *mut CppInclude,
        __args: *mut CppInclude,
    ) {
        __construct_at_CppInclude_97f3(__p, __args);
    }
}

impl allocator_traits_b079 {
    #[inline]
    pub unsafe fn construct_SourceId_SourceId_ref_0(
        p1: allocator___tree_node_SourceId_void_ptr,
        __p: *mut SourceId,
        __args: SourceId,
    ) {
        __construct_at_SourceId_a370(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SourceId_SourceId_0(
        p1: allocator___tree_node_SourceId_void_ptr,
        __p: *mut SourceId,
        __args: SourceId,
    ) {
        __construct_at_SourceId_SourceId_SourceId_ptr(__p, __args);
    }
}

impl allocator_traits_d24b {
    #[inline]
    pub unsafe fn construct_optional_const_Type_ptr_0(
        p1: allocator_optional_const_Type_ptr,
        __p: *mut optional_const_Type_ptr,
    ) {
        __construct_at_b572(__p);
    }

    #[inline]
    pub unsafe fn construct_b55d(
        p1: allocator_optional_const_Type_ptr,
        __p: *mut optional_const_Type_ptr,
        __args: optional_const_Type_ptr,
    ) {
        __construct_at_e8f8(__p, __args);
    }
}

impl allocator_traits_d7e2 {
    #[inline]
    pub unsafe fn construct_55c0(
        p1: allocator_e390,
        __p: *mut pair_61bd,
        __args: piecewise_construct_t,
        __args_4: tuple_pair_usize_Symbol_ptr_ref,
        __args_5: tuple,
    ) {
        __construct_at_5e50(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits_allocator_pair_string_string {
    #[inline]
    pub unsafe fn construct_3ddb(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *const pair_string_string,
    ) {
        __construct_at_21c4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_da4b(
        p1: allocator_pair_string_string,
        __p: *mut pair_string_string,
        __args: *mut pair_string_string,
    ) {
        __construct_at_0c57(__p, __args);
    }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn construct_4988(
        p1: allocator_pair_string_JsonValue,
        __p: *mut pair_string_JsonValue,
        __args: *mut pair_string_JsonValue,
    ) {
        __construct_at_a181(__p, __args);
    }
}

impl allocator_traits_182f {
    #[inline]
    pub unsafe fn construct_a5df(
        p1: allocator_pair_GenericCallable_ptr_string,
        __p: *mut pair_GenericCallable_ptr_string,
        __args: *const pair_GenericCallable_ptr_string,
    ) {
        __construct_at_bdde(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_98b0(
        p1: allocator_pair_GenericCallable_ptr_string,
        __p: *mut pair_GenericCallable_ptr_string,
        __args: *mut pair_GenericCallable_ptr_string,
    ) {
        __construct_at_62f6(__p, __args);
    }
}

impl allocator_traits_2940 {
    #[inline]
    pub unsafe fn construct_6350(
        p1: allocator_6962,
        __p: *mut pair_SourcePosition_SourcePosition,
        __args: *mut SourcePosition,
        __args_4: *mut SourcePosition,
    ) {
        __construct_at_8621(__p, __args, __args_4);
    }
}

impl allocator_traits_ac68 {
    #[inline]
    pub unsafe fn construct_7fa9(
        p1: allocator_pair_TorqueMacro_ptr_SourceId,
        __p: *mut pair_TorqueMacro_ptr_SourceId,
        __args: pair_TorqueMacro_ptr_SourceId,
    ) {
        __construct_at_4405(__p, __args);
    }
}

impl allocator_traits_allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_construct_string_ptr_string_ptr_ref_0_allocator_string_ptr_ref_string_ptr_ptr_string__5f902(
        p1: allocator_string_ptr,
        __p: *mut *mut string,
        __args: *mut string,
    ) {
        __construct_at_string_ptr_4f97(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_ptr_string_ptr_0_allocator_string_ptr_ref_string_ptr_ptr_string__422ef(
        p1: allocator_string_ptr,
        __p: *mut *mut string,
        __args: *mut string,
    ) {
        __construct_at_string_ptr_1ea8(__p, __args);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_construct_string_0_allocator_string_ref_string_ptr_361_6e5af(
        p1: allocator_string,
        __p: *mut string,
    ) {
        __construct_at_string_string_ptr(__p);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_f786d(
        p1: allocator_string,
        __p: *mut string,
        __args: *const string,
    ) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_4d227(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_8bd7b(
        p1: allocator_string,
        __p: *mut string,
        __args: *mut string,
    ) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_d2ad1(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_0_allocator_string_ref_string_ptr_string_ref_361_fa6d3(
        p1: allocator_string,
        __p: *mut string,
        __args: *mut string,
    ) {
        __construct_at_string_string_string_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_view_0_allocator_string_ref_string_ptr_string_view_ref_e1184(
        p1: allocator_string,
        __p: *mut string,
        __args: string_view,
    ) {
        __construct_at_string_string_view_string_ptr(__p, __args);
    }
}

impl allocator_traits_faab {
    #[inline]
    pub unsafe fn construct_a640(
        p1: allocator_unique_ptr_InstanceTypeTree,
        __p: *mut unique_ptr_InstanceTypeTree,
        __args: *mut unique_ptr_InstanceTypeTree,
    ) {
        __construct_at_fa16(__p, __args);
    }
}

impl allocator_traits_1fc9 {
    #[inline]
    pub unsafe fn construct_eed5(
        p1: allocator_unique_ptr_AggregateType,
        __p: *mut unique_ptr_AggregateType,
        __args: *mut unique_ptr_AggregateType,
    ) {
        __construct_at_916c(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_AstNode {
    #[inline]
    pub unsafe fn construct_4335(
        p1: allocator_unique_ptr_AstNode,
        __p: *mut unique_ptr_AstNode,
        __args: *mut unique_ptr_AstNode,
    ) {
        __construct_at_0ad9(__p, __args);
    }
}

impl allocator_traits_65ad {
    #[inline]
    pub unsafe fn construct_24b4(
        p1: allocator_unique_ptr_Binding_LocalLabel,
        __p: *mut unique_ptr_Binding_LocalLabel,
        __args: *mut unique_ptr_Binding_LocalLabel,
    ) {
        __construct_at_b05e(__p, __args);
    }
}

impl allocator_traits_7751 {
    #[inline]
    pub unsafe fn construct_e24f(
        p1: allocator_unique_ptr_Binding_LocalValue,
        __p: *mut unique_ptr_Binding_LocalValue,
        __args: *mut unique_ptr_Binding_LocalValue,
    ) {
        __construct_at_e8aa(__p, __args);
    }
}

impl allocator_traits_3b30 {
    #[inline]
    pub unsafe fn construct_ad11(
        p1: allocator_unique_ptr_BitFieldStructType,
        __p: *mut unique_ptr_BitFieldStructType,
        __args: *mut unique_ptr_BitFieldStructType,
    ) {
        __construct_at_8d06(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Declarable {
    #[inline]
    pub unsafe fn construct_df08(
        p1: allocator_unique_ptr_Declarable,
        __p: *mut unique_ptr_Declarable,
        __args: *mut unique_ptr_Declarable,
    ) {
        __construct_at_ee76(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Namespace {
    #[inline]
    pub unsafe fn construct_a16f(
        p1: allocator_unique_ptr_Namespace,
        __p: *mut unique_ptr_Namespace,
        __args: *mut unique_ptr_Namespace,
    ) {
        __construct_at_e697(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Rule {
    #[inline]
    pub unsafe fn construct_unique_ptr_Rule_c4e0(
        p1: allocator_unique_ptr_Rule,
        __p: *mut unique_ptr_Rule,
        __args: *mut unique_ptr_Rule,
    ) {
        __construct_at_unique_ptr_Rule_2688(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Symbol {
    #[inline]
    pub unsafe fn construct_5761(
        p1: allocator_unique_ptr_Symbol,
        __p: *mut unique_ptr_Symbol,
        __args: *mut unique_ptr_Symbol,
    ) {
        __construct_at_6113(__p, __args);
    }
}

impl allocator_traits_allocator_unique_ptr_Type {
    #[inline]
    pub unsafe fn construct_unique_ptr_Type_59b0(
        p1: allocator_unique_ptr_Type,
        __p: *mut unique_ptr_Type,
        __args: *mut unique_ptr_Type,
    ) {
        __construct_at_unique_ptr_Type_acef(__p, __args);
    }
}

impl allocator_traits_allocator_vector_string {
    #[inline]
    pub unsafe fn construct_vector_string_vector_string_0(
        p1: allocator_vector_string,
        __p: *mut vector_string,
        __args: *mut vector_string,
    ) {
        __construct_at_vector_string_02df(__p, __args);
    }
}

impl allocator_traits_allocator_vector_Declaration_ptr {
    #[inline]
    pub unsafe fn construct_07e8(
        p1: allocator_vector_Declaration_ptr,
        __p: *mut vector_Declaration_ptr,
        __args: *mut vector_Declaration_ptr,
    ) {
        __construct_at_75c5(__p, __args);
    }
}

impl allocator_traits_allocator_usize {
    #[inline]
    pub unsafe fn __Cr_construct_usize_usize_ref_0_allocator_usize_ref_usize_ptr_usize_ref_361_6f6eb(
        p1: allocator_usize,
        __p: *mut usize,
        __args: usize,
    ) {
        __construct_at_usize_usize_ref_usize_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_Annotation {
    #[inline]
    pub unsafe fn construct_Annotation_Annotation_0(
        p1: allocator_Annotation,
        __p: *mut Annotation,
        __args: *mut Annotation,
    ) {
        __construct_at_Annotation_4369(__p, __args);
    }
}

impl allocator_traits_allocator_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn construct_9399(
        p1: allocator_Binding_LocalLabel_ptr,
        __p: *mut *mut Binding_LocalLabel,
        __args: *mut Binding_LocalLabel,
    ) {
        __construct_at_51c8(__p, __args);
    }
}

impl allocator_traits_allocator_BitField {
    #[inline]
    pub unsafe fn construct_BitField_BitField_0(p1: allocator_BitField, __p: *mut BitField, __args: *mut BitField) {
        __construct_at_BitField_BitField_BitField_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_BitFieldDeclaration {
    #[inline]
    pub unsafe fn construct_6f6f(
        p1: allocator_BitFieldDeclaration,
        __p: *mut BitFieldDeclaration,
        __args: *mut BitFieldDeclaration,
    ) {
        __construct_at_bce7(__p, __args);
    }
}

impl allocator_traits_allocator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn construct_Block_ptr_ptr_fbd0(
        p1: allocator_Block_ptr_ptr,
        __p: *mut *mut *mut Block,
        __args: *mut *mut Block,
    ) {
        __construct_at_Block_ptr_ptr_3810(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Block_ptr_ptr_Block_ptr_ptr_0(
        p1: allocator_Block_ptr_ptr,
        __p: *mut *mut *mut Block,
        __args: *mut *mut Block,
    ) {
        __construct_at_Block_ptr_ptr_35cd(__p, __args);
    }
}

impl allocator_traits_allocator_Block_ptr {
    #[inline]
    pub unsafe fn construct_Block_ptr_Block_ptr_0(p1: allocator_Block_ptr, __p: *mut *mut Block, __args: *mut Block) {
        __construct_at_Block_ptr_0589(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Block_ptr_Block_ptr_ref_0(
        p1: allocator_Block_ptr,
        __p: *mut *mut Block,
        __args: *mut Block,
    ) {
        __construct_at_Block_ptr_d560(__p, __args);
    }
}

impl allocator_traits_allocator_Builtin_ptr {
    #[inline]
    pub unsafe fn construct_Builtin_ptr_Builtin_ptr_ref_0(
        p1: allocator_Builtin_ptr,
        __p: *mut *mut Builtin,
        __args: *mut Builtin,
    ) {
        __construct_at_Builtin_ptr_fb14(__p, __args);
    }
}

impl allocator_traits_allocator_ClassFieldExpression {
    #[inline]
    pub unsafe fn construct_9e27(
        p1: allocator_ClassFieldExpression,
        __p: *mut ClassFieldExpression,
        __args: *const ClassFieldExpression,
    ) {
        __construct_at_9440(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_cf45(
        p1: allocator_ClassFieldExpression,
        __p: *mut ClassFieldExpression,
        __args: *mut ClassFieldExpression,
    ) {
        __construct_at_0866(__p, __args);
    }
}

impl allocator_traits_allocator_ConditionalAnnotation {
    #[inline]
    pub unsafe fn construct_021b(
        p1: allocator_ConditionalAnnotation,
        __p: *mut ConditionalAnnotation,
        __args: *const ConditionalAnnotation,
    ) {
        __construct_at_0097(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c359(
        p1: allocator_ConditionalAnnotation,
        __p: *mut ConditionalAnnotation,
        __args: *mut ConditionalAnnotation,
    ) {
        __construct_at_28a4(__p, __args);
    }
}

impl allocator_traits_allocator_Declarable_ptr {
    #[inline]
    pub unsafe fn construct_Declarable_ptr_Declarable_ptr_0(
        p1: allocator_Declarable_ptr,
        __p: *mut *mut Declarable,
        __args: *mut Declarable,
    ) {
        __construct_at_Declarable_ptr_6e9d(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Declarable_ptr_b16b(
        p1: allocator_Declarable_ptr,
        __p: *mut *mut Declarable,
        __args: *mut Declarable,
    ) {
        __construct_at_Declarable_ptr_18f2(__p, __args);
    }
}

impl allocator_traits_allocator_Declaration_ptr {
    #[inline]
    pub unsafe fn construct_Declaration_ptr_2353(
        p1: allocator_Declaration_ptr,
        __p: *mut *mut Declaration,
        __args: *mut Declaration,
    ) {
        __construct_at_Declaration_ptr_0614(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Declaration_ptr_811c(
        p1: allocator_Declaration_ptr,
        __p: *mut *mut Declaration,
        __args: *mut Declaration,
    ) {
        __construct_at_Declaration_ptr_3edd(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Declaration_ptr_0381(
        p1: allocator_Declaration_ptr,
        __p: *mut *mut Declaration,
        __args: *mut Declaration,
    ) {
        __construct_at_Declaration_ptr_5693(__p, __args);
    }
}

impl allocator_traits_allocator_DefinitionLocation {
    #[inline]
    pub unsafe fn construct_DefinitionLocation_0(p1: allocator_DefinitionLocation, __p: *mut DefinitionLocation) {
        __construct_at_26b7(__p);
    }

    #[inline]
    pub unsafe fn construct_f6f0(
        p1: allocator_DefinitionLocation,
        __p: *mut DefinitionLocation,
        __args: *mut DefinitionLocation,
    ) {
        __construct_at_a049(__p, __args);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn construct_Entry_string_string_ref_0(
        p1: allocator_Entry,
        __p: *mut EnumDescription_Entry,
        __args: *mut string,
        __args_4: *mut string,
    ) {
        __construct_at_Entry_string_f6a9(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn construct_Entry_Entry_0(
        p1: allocator_Entry,
        __p: *mut EnumDescription_Entry,
        __args: *mut EnumDescription_Entry,
    ) {
        __construct_at_Entry_Entry_Entry_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_EnumDescription {
    #[inline]
    pub unsafe fn construct_EnumDescription_94f3(
        p1: allocator_EnumDescription,
        __p: *mut EnumDescription,
        __args: *mut EnumDescription,
    ) {
        __construct_at_EnumDescription_be31(__p, __args);
    }
}

impl allocator_traits_allocator_EnumEntry {
    #[inline]
    pub unsafe fn construct_EnumEntry_EnumEntry_0(
        p1: allocator_EnumEntry,
        __p: *mut EnumEntry,
        __args: *mut EnumEntry,
    ) {
        __construct_at_EnumEntry_8b4f(__p, __args);
    }
}

impl allocator_traits_allocator_Expression_ptr {
    #[inline]
    pub unsafe fn construct_Expression_ptr_Expression_ptr_0(
        p1: allocator_Expression_ptr,
        __p: *mut *mut Expression,
        __args: *mut Expression,
    ) {
        __construct_at_Expression_ptr_690c(__p, __args);
    }
}

impl allocator_traits_allocator_Field {
    #[inline]
    pub unsafe fn construct_Field_Field_ref_0(p1: allocator_Field, __p: *mut Field, __args: *const Field) {
        __construct_at_Field_Field_ref_Field_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Field_Field_0(p1: allocator_Field, __p: *mut Field, __args: *mut Field) {
        __construct_at_Field_Field_Field_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_GenericCallable_ptr {
    #[inline]
    pub unsafe fn construct_5697(
        p1: allocator_GenericCallable_ptr,
        __p: *mut *mut GenericCallable,
        __args: *mut GenericCallable,
    ) {
        __construct_at_7411(__p, __args);
    }
}

impl allocator_traits_allocator_GenericParameter {
    #[inline]
    pub unsafe fn construct_GenericParameter_be47(
        p1: allocator_GenericParameter,
        __p: *mut GenericParameter,
        __args: *mut GenericParameter,
    ) {
        __construct_at_GenericParameter_b858(__p, __args);
    }
}

impl allocator_traits_allocator_GenericType_ptr {
    #[inline]
    pub unsafe fn construct_GenericType_ptr_977c(
        p1: allocator_GenericType_ptr,
        __p: *mut *mut GenericType,
        __args: *mut GenericType,
    ) {
        __construct_at_GenericType_ptr_b2b4(__p, __args);
    }
}

impl allocator_traits_allocator_KytheInlineMetadata {
    #[inline]
    pub unsafe fn construct_a497(
        p1: allocator_KytheInlineMetadata,
        __p: *mut GlobalContext_KytheInlineMetadata,
        __args: *mut GlobalContext_KytheInlineMetadata,
    ) {
        __construct_at_ac5c(__p, __args);
    }
}

impl allocator_traits_allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn construct_Identifier_ptr_Identifier_ptr_0(
        p1: allocator_Identifier_ptr,
        __p: *mut *mut Identifier,
        __args: *mut Identifier,
    ) {
        __construct_at_Identifier_ptr_1c7e(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Identifier_ptr_cedb(
        p1: allocator_Identifier_ptr,
        __p: *mut *mut Identifier,
        __args: *mut Identifier,
    ) {
        __construct_at_Identifier_ptr_5f6d(__p, __args);
    }
}

impl allocator_traits_allocator_Instruction {
    #[inline]
    pub unsafe fn construct_Instruction_Instruction_ref_0(
        p1: allocator_Instruction,
        __p: *mut Instruction,
        __args: *mut Instruction,
    ) {
        __construct_at_Instruction_a2c9(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Instruction_Instruction_0(
        p1: allocator_Instruction,
        __p: *mut Instruction,
        __args: *mut Instruction,
    ) {
        __construct_at_Instruction_981e(__p, __args);
    }
}

impl allocator_traits_allocator_Item {
    #[inline]
    pub unsafe fn construct_Item_const_Item_0(p1: allocator_Item, __p: *mut Item, __args: *const Item) {
        __construct_at_Item_const_Item_Item_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Item_Item_0(p1: allocator_Item, __p: *mut Item, __args: *mut Item) {
        __construct_at_Item_Item_Item_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_LabelAndTypes {
    #[inline]
    pub unsafe fn construct_LabelAndTypes_LabelAndTypes_0(
        p1: allocator_LabelAndTypes,
        __p: *mut LabelAndTypes,
        __args: *mut LabelAndTypes,
    ) {
        __construct_at_LabelAndTypes_3b49(__p, __args);
    }
}

impl allocator_traits_allocator_LabelDeclaration {
    #[inline]
    pub unsafe fn construct_LabelDeclaration_109a(
        p1: allocator_LabelDeclaration,
        __p: *mut LabelDeclaration,
        __args: *const LabelDeclaration,
    ) {
        __construct_at_LabelDeclaration_8264(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_LabelDeclaration_9a45(
        p1: allocator_LabelDeclaration,
        __p: *mut LabelDeclaration,
        __args: *mut LabelDeclaration,
    ) {
        __construct_at_LabelDeclaration_0eec(__p, __args);
    }
}

impl allocator_traits_allocator_LocationReference {
    #[inline]
    pub unsafe fn construct_7a63(
        p1: allocator_LocationReference,
        __p: *mut LocationReference,
        __args: *const LocationReference,
    ) {
        __construct_at_7758(__p, __args);
    }
}

impl allocator_traits_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn construct_Macro_ptr_Macro_ptr_ref_0(
        p1: allocator_Macro_ptr,
        __p: *mut *mut Macro,
        __args: *mut Macro,
    ) {
        __construct_at_Macro_ptr_edfc(__p, __args);
    }
}

impl allocator_traits_allocator_MatchedInput {
    #[inline]
    pub unsafe fn construct_MatchedInput_MatchedInput_0(
        p1: allocator_MatchedInput,
        __p: *mut MatchedInput,
        __args: *mut MatchedInput,
    ) {
        __construct_at_MatchedInput_14c2(__p, __args);
    }
}

impl allocator_traits_allocator_Method_ptr {
    #[inline]
    pub unsafe fn construct_Method_ptr_Method_ptr_ref_0(
        p1: allocator_Method_ptr,
        __p: *mut *mut Method,
        __args: *mut Method,
    ) {
        __construct_at_Method_ptr_b970(__p, __args);
    }
}

impl allocator_traits_allocator_NameAndExpression {
    #[inline]
    pub unsafe fn construct_c260(
        p1: allocator_NameAndExpression,
        __p: *mut NameAndExpression,
        __args: NameAndExpression,
    ) {
        __construct_at_2079(__p, __args);
    }
}

impl allocator_traits_allocator_NameAndTypeExpression {
    #[inline]
    pub unsafe fn construct_e3b2(
        p1: allocator_NameAndTypeExpression,
        __p: *mut NameAndTypeExpression,
        __args: NameAndTypeExpression,
    ) {
        __construct_at_9f79(__p, __args);
    }
}

impl allocator_traits_allocator_Namespace_ptr {
    #[inline]
    pub unsafe fn construct_Namespace_ptr_2003(
        p1: allocator_Namespace_ptr,
        __p: *mut *mut Namespace,
        __args: *mut Namespace,
    ) {
        __construct_at_Namespace_ptr_3229(__p, __args);
    }
}

impl allocator_traits_allocator_ObjectSlotKind {
    #[inline]
    pub unsafe fn construct_ObjectSlotKind_ObjectSlotKind_0(
        p1: allocator_ObjectSlotKind,
        __p: *mut ObjectSlotKind,
        __args: ObjectSlotKind,
    ) {
        __construct_at_ObjectSlotKind_7839(__p, __args);
    }
}

impl allocator_traits_allocator_ParseResult {
    #[inline]
    pub unsafe fn construct_ParseResult_ParseResult_0(
        p1: allocator_ParseResult,
        __p: *mut ParseResult,
        __args: *mut ParseResult,
    ) {
        __construct_at_ParseResult_8387(__p, __args);
    }
}

impl allocator_traits_allocator_RuntimeFunction_ptr {
    #[inline]
    pub unsafe fn construct_b58f(
        p1: allocator_RuntimeFunction_ptr,
        __p: *mut *mut RuntimeFunction,
        __args: *mut RuntimeFunction,
    ) {
        __construct_at_485d(__p, __args);
    }
}

impl allocator_traits_allocator_Signature {
    #[inline]
    pub unsafe fn construct_Signature_Signature_ref_0(
        p1: allocator_Signature,
        __p: *mut Signature,
        __args: *const Signature,
    ) {
        __construct_at_Signature_4a74(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Signature_Signature_0(
        p1: allocator_Signature,
        __p: *mut Signature,
        __args: *mut Signature,
    ) {
        __construct_at_Signature_2997(__p, __args);
    }
}

impl allocator_traits_allocator_SourceId {
    #[inline]
    pub unsafe fn construct_SourceId_SourceId_ref_0(p1: allocator_SourceId, __p: *mut SourceId, __args: SourceId) {
        __construct_at_SourceId_a370(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_SourceId_SourceId_0(p1: allocator_SourceId, __p: *mut SourceId, __args: SourceId) {
        __construct_at_SourceId_SourceId_SourceId_ptr(__p, __args);
    }
}

impl allocator_traits_allocator_SourcePosition {
    #[inline]
    pub unsafe fn construct_SourcePosition_3380(
        p1: allocator_SourcePosition,
        __p: *mut SourcePosition,
        __args: *const SourcePosition,
    ) {
        __construct_at_SourcePosition_6aa6(__p, __args);
    }
}

impl allocator_traits_allocator_Statement_ptr {
    #[inline]
    pub unsafe fn construct_Statement_ptr_Statement_ptr_0(
        p1: allocator_Statement_ptr,
        __p: *mut *mut Statement,
        __args: *mut Statement,
    ) {
        __construct_at_Statement_ptr_32b4(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Statement_ptr_e204(
        p1: allocator_Statement_ptr,
        __p: *mut *mut Statement,
        __args: *mut Statement,
    ) {
        __construct_at_Statement_ptr_3d01(__p, __args);
    }
}

impl allocator_traits_allocator_StructFieldExpression {
    #[inline]
    pub unsafe fn construct_a774(
        p1: allocator_StructFieldExpression,
        __p: *mut StructFieldExpression,
        __args: *mut StructFieldExpression,
    ) {
        __construct_at_6dbb(__p, __args);
    }
}

impl allocator_traits_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn construct_Symbol_ptr_Symbol_ptr_ref_0(
        p1: allocator_Symbol_ptr,
        __p: *mut *mut Symbol,
        __args: *mut Symbol,
    ) {
        __construct_at_Symbol_ptr_fa7a(__p, __args);
    }
}

impl allocator_traits_allocator_TorqueMessage {
    #[inline]
    pub unsafe fn construct_TorqueMessage_0814(
        p1: allocator_TorqueMessage,
        __p: *mut TorqueMessage,
        __args: *const TorqueMessage,
    ) {
        __construct_at_TorqueMessage_46c2(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TorqueMessage_TorqueMessage_0(
        p1: allocator_TorqueMessage,
        __p: *mut TorqueMessage,
        __args: *mut TorqueMessage,
    ) {
        __construct_at_TorqueMessage_5c49(__p, __args);
    }
}

impl allocator_traits_allocator_TryHandler_ptr {
    #[inline]
    pub unsafe fn construct_TryHandler_ptr_TryHandler_ptr_0(
        p1: allocator_TryHandler_ptr,
        __p: *mut *mut TryHandler,
        __args: *mut TryHandler,
    ) {
        __construct_at_TryHandler_ptr_a2a7(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TryHandler_ptr_dc7d(
        p1: allocator_TryHandler_ptr,
        __p: *mut *mut TryHandler,
        __args: *mut TryHandler,
    ) {
        __construct_at_TryHandler_ptr_54a9(__p, __args);
    }
}

impl allocator_traits_allocator_TypeAlias_ptr {
    #[inline]
    pub unsafe fn construct_TypeAlias_ptr_9019(
        p1: allocator_TypeAlias_ptr,
        __p: *mut *mut TypeAlias,
        __args: *mut TypeAlias,
    ) {
        __construct_at_TypeAlias_ptr_ac8a(__p, __args);
    }
}

impl allocator_traits_allocator_TypeChecker {
    #[inline]
    pub unsafe fn __Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_4281d(
        p1: allocator_TypeChecker,
        __p: *mut TypeChecker,
        __args: *const TypeChecker,
    ) {
        __construct_at_TypeChecker_9181(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_e0b3b(
        p1: allocator_TypeChecker,
        __p: *mut TypeChecker,
        __args: *mut TypeChecker,
    ) {
        __construct_at_TypeChecker_f195(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TypeChecker_TypeChecker_0(
        p1: allocator_TypeChecker,
        __p: *mut TypeChecker,
        __args: *mut TypeChecker,
    ) {
        __construct_at_TypeChecker_d955(__p, __args);
    }
}

impl allocator_traits_allocator_TypeConstraint {
    #[inline]
    pub unsafe fn construct_TypeConstraint_TypeConstraint_0(
        p1: allocator_TypeConstraint,
        __p: *mut TypeConstraint,
        __args: TypeConstraint,
    ) {
        __construct_at_TypeConstraint_a54b(__p, __args);
    }
}

impl allocator_traits_allocator_TypeExpression_ptr {
    #[inline]
    pub unsafe fn construct_58b3(
        p1: allocator_TypeExpression_ptr,
        __p: *mut *mut TypeExpression,
        __args: *mut TypeExpression,
    ) {
        __construct_at_e607(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_ae38(
        p1: allocator_TypeExpression_ptr,
        __p: *mut *mut TypeExpression,
        __args: *mut TypeExpression,
    ) {
        __construct_at_551d(__p, __args);
    }
}

impl allocator_traits_allocator_TypeswitchCase {
    #[inline]
    pub unsafe fn construct_TypeswitchCase_TypeswitchCase_0(
        p1: allocator_TypeswitchCase,
        __p: *mut TypeswitchCase,
        __args: *mut TypeswitchCase,
    ) {
        __construct_at_TypeswitchCase_bbed(__p, __args);
    }
}

impl allocator_traits_allocator_Value_ptr {
    #[inline]
    pub unsafe fn construct_Value_ptr_Value_ptr_ref_0(
        p1: allocator_Value_ptr,
        __p: *mut *mut Value,
        __args: *mut Value,
    ) {
        __construct_at_Value_ptr_0759(__p, __args);
    }
}

impl allocator_traits_allocator_VisitResult {
    #[inline]
    pub unsafe fn __Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_afe9c(
        p1: allocator_VisitResult,
        __p: *mut VisitResult,
        __args: *const VisitResult,
    ) {
        __construct_at_VisitResult_d843(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_0fe2a(
        p1: allocator_VisitResult,
        __p: *mut VisitResult,
        __args: *mut VisitResult,
    ) {
        __construct_at_VisitResult_9ae1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_VisitResult_VisitResult_0(
        p1: allocator_VisitResult,
        __p: *mut VisitResult,
        __args: *mut VisitResult,
    ) {
        __construct_at_VisitResult_12c1(__p, __args);
    }
}

impl allocator_traits_allocator_Parameter {
    #[inline]
    pub unsafe fn construct_Parameter_string_string_string_0(
        p1: allocator_Parameter,
        __p: *mut Function_Parameter,
        __args: *mut string,
        __args_4: *mut string,
        __args_5: *mut string,
    ) {
        __construct_at_Parameter_string_c65b(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_Parameter_Parameter_0(
        p1: allocator_Parameter,
        __p: *mut Function_Parameter,
        __args: *mut Function_Parameter,
    ) {
        __construct_at_Parameter_bf25(__p, __args);
    }
}

impl allocator_traits_allocator_TemplateParameter {
    #[inline]
    pub unsafe fn construct_c2bd(
        p1: allocator_TemplateParameter,
        __p: *mut TemplateParameter,
        __args: *const TemplateParameter,
    ) {
        __construct_at_858e(__p, __args);
    }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn construct_JsonValue_JsonValue_0(
        p1: allocator_JsonValue,
        __p: *mut JsonValue,
        __args: *mut JsonValue,
    ) {
        __construct_at_JsonValue_9e37(__p, __args);
    }
}

impl allocator_traits_c09b {
    #[inline]
    pub unsafe fn destroy_0449(p1: allocator_8ea8, __p: *mut pair_const_Field_ptr_2a5b) { __destroy_at_55ee(__p); }
}

impl allocator_traits_342b {
    #[inline]
    pub unsafe fn destroy_pair_const_string_bool_0(p1: allocator_a10f, __p: *mut pair_const_string_bool) {
        __destroy_at_pair_const_string_bool(__p);
    }
}

impl allocator_traits_06d9 {
    #[inline]
    pub unsafe fn destroy_693e(p1: allocator_617b, __p: *mut pair_const_string_5287) { __destroy_at_809d(__p); }
}

impl allocator_traits_3401 {
    #[inline]
    pub unsafe fn destroy_ce09(p1: allocator_e4eb, __p: *mut pair_const_string_0af9) { __destroy_at_d5dd(__p); }
}

impl allocator_traits_cdeb {
    #[inline]
    pub unsafe fn destroy_bb72(p1: allocator_d05e, __p: *mut pair_const_string_b4f6) { __destroy_at_db97(__p); }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn __Cr_destroy_pair_const_string_usize_0_allocator_9476_ref_pair_const_string_usize_ptr__9cd46(
        p1: allocator_9476,
        __p: *mut pair_const_string_usize,
    ) {
        __destroy_at_pair_const_string_usize(__p);
    }
}

impl allocator_traits_c460 {
    #[inline]
    pub unsafe fn destroy_a6c3(p1: allocator_cab2, __p: *mut pair_b889) { __destroy_at_528b(__p); }
}

impl allocator_traits_941a {
    #[inline]
    pub unsafe fn destroy_eb64(p1: allocator_4602, __p: *mut pair_f69b) { __destroy_at_6ddc(__p); }
}

impl allocator_traits_cd13 {
    #[inline]
    pub unsafe fn destroy_BuiltinPointerType_0(p1: allocator_9202, __p: *mut BuiltinPointerType) {
        __destroy_at_BuiltinPointerType(__p);
    }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn destroy_UnionType_0(p1: allocator___hash_node_UnionType_void_ptr, __p: *mut UnionType) {
        __destroy_at_UnionType(__p);
    }
}

impl allocator_traits_6e03 {
    #[inline]
    pub unsafe fn destroy_Block_0(p1: allocator___list_node_Block_void_ptr, __p: *mut Block) {
        __destroy_at_Block(__p);
    }
}

impl allocator_traits_940a {
    #[inline]
    pub unsafe fn destroy_pair_const_fn_Symbol_0(p1: allocator_574c, __p: *mut pair_const_fn_Symbol) {
        __destroy_at_pair_const_fn_Symbol(__p);
    }
}

impl allocator_traits_4906 {
    #[inline]
    pub unsafe fn destroy_b40b(p1: allocator_143e, __p: *mut pair_const_ExternMacro_ptr_string) {
        __destroy_at_26fb(__p);
    }
}

impl allocator_traits_1b31 {
    #[inline]
    pub unsafe fn destroy_dccf(p1: allocator_59ae, __p: *mut pair_const_i32_0c2c) { __destroy_at_feee(__p); }
}

impl allocator_traits_be25 {
    #[inline]
    pub unsafe fn destroy_731b(p1: allocator_4721, __p: *mut pair_const_string_8989) { __destroy_at_b0a3(__p); }
}

impl allocator_traits_fe48 {
    #[inline]
    pub unsafe fn destroy_448d(p1: allocator_c36b, __p: *mut pair_const_string_61c3) { __destroy_at_231c(__p); }
}

impl allocator_traits_3df7 {
    #[inline]
    pub unsafe fn destroy_17ea(p1: allocator_9528, __p: *mut pair_const_string_const_ClassType_ptr) {
        __destroy_at_a069(__p);
    }
}

impl allocator_traits_3413 {
    #[inline]
    pub unsafe fn destroy_0bad(p1: allocator_200e, __p: *mut pair_const_string_2a2a) { __destroy_at_08d9(__p); }
}

impl allocator_traits_428d {
    #[inline]
    pub unsafe fn destroy_94e0(p1: allocator_9929, __p: *mut pair_const_string_ab2a) { __destroy_at_ec1d(__p); }
}

impl allocator_traits_09ec {
    #[inline]
    pub unsafe fn destroy_ed14(p1: allocator_8968, __p: *mut pair_const_string_7ce9) { __destroy_at_07fb(__p); }
}

impl allocator_traits_0a89 {
    #[inline]
    pub unsafe fn destroy_9a88(p1: allocator_eb67, __p: *mut pair_const_string_3e97) { __destroy_at_1993(__p); }
}

impl allocator_traits_53d4 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_LocalValue_0(p1: allocator_f9d7, __p: *mut pair_const_string_LocalValue) {
        __destroy_at_pair_const_string_LocalValue(__p);
    }
}

impl allocator_traits_e922 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_SourceId_0(p1: allocator_3112, __p: *mut pair_const_string_SourceId) {
        __destroy_at_pair_const_string_SourceId(__p);
    }
}

impl allocator_traits_6a5a {
    #[inline]
    pub unsafe fn destroy_e454(p1: allocator_4b7e, __p: *mut pair_const_string_SourcePosition) {
        __destroy_at_pair_const_string_SourcePosition(__p);
    }
}

impl allocator_traits_ae01 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_Symbol_0(p1: allocator_e28e, __p: *mut pair_const_string_Symbol) {
        __destroy_at_pair_const_string_Symbol(__p);
    }
}

impl allocator_traits_ec0f {
    #[inline]
    pub unsafe fn destroy_pair_const_string_VisitResult_0(p1: allocator_b8d9, __p: *mut pair_const_string_VisitResult) {
        __destroy_at_pair_const_string_VisitResult(__p);
    }
}

impl allocator_traits_04c6 {
    #[inline]
    pub unsafe fn destroy_pair_const_string_JsonValue_0(p1: allocator_4e6e, __p: *mut pair_const_string_JsonValue) {
        __destroy_at_pair_const_string_JsonValue(__p);
    }
}

impl allocator_traits_6daf {
    #[inline]
    pub unsafe fn destroy_8c21(p1: allocator_fda3, __p: *mut pair_4759) { __destroy_at_f5ba(__p); }
}

impl allocator_traits_f049 {
    #[inline]
    pub unsafe fn destroy_5012(p1: allocator_cbf4, __p: *mut pair_const_DefinitionLocation_string) {
        __destroy_at_06f6(__p);
    }
}

impl allocator_traits_c1c6 {
    #[inline]
    pub unsafe fn destroy_e6cf(p1: allocator_293a, __p: *mut pair_const_SourceId_set_SourceId) {
        __destroy_at_pair_const_SourceId_set_SourceId(__p);
    }
}

impl allocator_traits_e3e8 {
    #[inline]
    pub unsafe fn destroy_c25d(p1: allocator_5e07, __p: *mut pair_const_SourceId_10c5) { __destroy_at_5510(__p); }
}

impl allocator_traits_2c9e {
    #[inline]
    pub unsafe fn destroy_b61e(p1: allocator_d43d, __p: *mut pair_const_SourceId_0463) { __destroy_at_d81f(__p); }
}

impl allocator_traits_359d {
    #[inline]
    pub unsafe fn destroy_0166(p1: allocator_4da8, __p: *mut pair_const_SourceId_PerFileStreams) {
        __destroy_at_76f6(__p);
    }
}

impl allocator_traits_7c07 {
    #[inline]
    pub unsafe fn destroy_fe94(p1: allocator_3a15, __p: *mut pair_const_SourceId_4ea1) { __destroy_at_6e03(__p); }
}

impl allocator_traits_14c6 {
    #[inline]
    pub unsafe fn destroy_CppInclude_0(p1: allocator___tree_node_CppInclude_void_ptr, __p: *mut CppInclude) {
        __destroy_at_CppInclude(__p);
    }
}

impl allocator_traits_d7e2 {
    #[inline]
    pub unsafe fn destroy_162c(p1: allocator_e390, __p: *mut pair_61bd) { __destroy_at_d5ca(__p); }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn destroy_pair_string_JsonValue_0(
        p1: allocator_pair_string_JsonValue,
        __p: *mut pair_string_JsonValue,
    ) {
        __destroy_at_pair_string_JsonValue(__p);
    }
}

impl allocator_traits_182f {
    #[inline]
    pub unsafe fn destroy_b410(
        p1: allocator_pair_GenericCallable_ptr_string,
        __p: *mut pair_GenericCallable_ptr_string,
    ) {
        __destroy_at_pair_GenericCallable_ptr_string(__p);
    }
}

impl allocator_traits_faab {
    #[inline]
    pub unsafe fn destroy_unique_ptr_InstanceTypeTree_0(
        p1: allocator_unique_ptr_InstanceTypeTree,
        __p: *mut unique_ptr_InstanceTypeTree,
    ) {
        __destroy_at_unique_ptr_InstanceTypeTree(__p);
    }
}

impl allocator_traits_1fc9 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_AggregateType_0(
        p1: allocator_unique_ptr_AggregateType,
        __p: *mut unique_ptr_AggregateType,
    ) {
        __destroy_at_unique_ptr_AggregateType(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_AstNode {
    #[inline]
    pub unsafe fn destroy_unique_ptr_AstNode_0(p1: allocator_unique_ptr_AstNode, __p: *mut unique_ptr_AstNode) {
        __destroy_at_unique_ptr_AstNode(__p);
    }
}

impl allocator_traits_65ad {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Binding_LocalLabel_0(
        p1: allocator_unique_ptr_Binding_LocalLabel,
        __p: *mut unique_ptr_Binding_LocalLabel,
    ) {
        __destroy_at_unique_ptr_Binding_LocalLabel(__p);
    }
}

impl allocator_traits_7751 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Binding_LocalValue_0(
        p1: allocator_unique_ptr_Binding_LocalValue,
        __p: *mut unique_ptr_Binding_LocalValue,
    ) {
        __destroy_at_unique_ptr_Binding_LocalValue(__p);
    }
}

impl allocator_traits_3b30 {
    #[inline]
    pub unsafe fn destroy_unique_ptr_BitFieldStructType_0(
        p1: allocator_unique_ptr_BitFieldStructType,
        __p: *mut unique_ptr_BitFieldStructType,
    ) {
        __destroy_at_unique_ptr_BitFieldStructType(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Declarable {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Declarable_0(
        p1: allocator_unique_ptr_Declarable,
        __p: *mut unique_ptr_Declarable,
    ) {
        __destroy_at_unique_ptr_Declarable(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Namespace {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Namespace_0(p1: allocator_unique_ptr_Namespace, __p: *mut unique_ptr_Namespace) {
        __destroy_at_unique_ptr_Namespace(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Rule {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Rule_0(p1: allocator_unique_ptr_Rule, __p: *mut unique_ptr_Rule) {
        __destroy_at_unique_ptr_Rule(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Symbol {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Symbol_0(p1: allocator_unique_ptr_Symbol, __p: *mut unique_ptr_Symbol) {
        __destroy_at_unique_ptr_Symbol(__p);
    }
}

impl allocator_traits_allocator_unique_ptr_Type {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Type_0(p1: allocator_unique_ptr_Type, __p: *mut unique_ptr_Type) {
        __destroy_at_unique_ptr_Type(__p);
    }
}

impl allocator_traits_allocator_vector_string {
    #[inline]
    pub unsafe fn destroy_vector_string_0(p1: allocator_vector_string, __p: *mut vector_string) {
        __destroy_at_vector_string(__p);
    }
}

impl allocator_traits_allocator_vector_Declaration_ptr {
    #[inline]
    pub unsafe fn destroy_vector_Declaration_ptr_0(
        p1: allocator_vector_Declaration_ptr,
        __p: *mut vector_Declaration_ptr,
    ) {
        __destroy_at_vector_Declaration_ptr(__p);
    }
}

impl allocator_traits_allocator_Annotation {
    #[inline]
    pub unsafe fn destroy_Annotation_0(p1: allocator_Annotation, __p: *mut Annotation) { __destroy_at_Annotation(__p); }
}

impl allocator_traits_allocator_BitField {
    #[inline]
    pub unsafe fn destroy_BitField_0(p1: allocator_BitField, __p: *mut BitField) { __destroy_at_BitField(__p); }
}

impl allocator_traits_allocator_ClassFieldExpression {
    #[inline]
    pub unsafe fn destroy_ClassFieldExpression_0(p1: allocator_ClassFieldExpression, __p: *mut ClassFieldExpression) {
        __destroy_at_ClassFieldExpression(__p);
    }
}

impl allocator_traits_allocator_ConditionalAnnotation {
    #[inline]
    pub unsafe fn destroy_ConditionalAnnotation_0(
        p1: allocator_ConditionalAnnotation,
        __p: *mut ConditionalAnnotation,
    ) {
        __destroy_at_ConditionalAnnotation(__p);
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn destroy_Entry_0(p1: allocator_Entry, __p: *mut EnumDescription_Entry) { __destroy_at_Entry(__p); }
}

impl allocator_traits_allocator_EnumDescription {
    #[inline]
    pub unsafe fn destroy_EnumDescription_0(p1: allocator_EnumDescription, __p: *mut EnumDescription) {
        __destroy_at_EnumDescription(__p);
    }
}

impl allocator_traits_allocator_EnumEntry {
    #[inline]
    pub unsafe fn destroy_EnumEntry_0(p1: allocator_EnumEntry, __p: *mut EnumEntry) { __destroy_at_EnumEntry(__p); }
}

impl allocator_traits_allocator_Field {
    #[inline]
    pub unsafe fn destroy_Field_0(p1: allocator_Field, __p: *mut Field) { __destroy_at_Field(__p); }
}

impl allocator_traits_allocator_KytheInlineMetadata {
    #[inline]
    pub unsafe fn destroy_KytheInlineMetadata_0(
        p1: allocator_KytheInlineMetadata,
        __p: *mut GlobalContext_KytheInlineMetadata,
    ) {
        __destroy_at_KytheInlineMetadata(__p);
    }
}

impl allocator_traits_allocator_Instruction {
    #[inline]
    pub unsafe fn destroy_Instruction_0(p1: allocator_Instruction, __p: *mut Instruction) {
        __destroy_at_Instruction(__p);
    }
}

impl allocator_traits_allocator_LabelAndTypes {
    #[inline]
    pub unsafe fn destroy_LabelAndTypes_0(p1: allocator_LabelAndTypes, __p: *mut LabelAndTypes) {
        __destroy_at_LabelAndTypes(__p);
    }
}

impl allocator_traits_allocator_LabelDeclaration {
    #[inline]
    pub unsafe fn destroy_LabelDeclaration_0(p1: allocator_LabelDeclaration, __p: *mut LabelDeclaration) {
        __destroy_at_LabelDeclaration(__p);
    }
}

impl allocator_traits_allocator_LocationReference {
    #[inline]
    pub unsafe fn destroy_LocationReference_0(p1: allocator_LocationReference, __p: *mut LocationReference) {
        __destroy_at_LocationReference(__p);
    }
}

impl allocator_traits_allocator_ParseResult {
    #[inline]
    pub unsafe fn destroy_ParseResult_0(p1: allocator_ParseResult, __p: *mut ParseResult) {
        __destroy_at_ParseResult(__p);
    }
}

impl allocator_traits_allocator_Signature {
    #[inline]
    pub unsafe fn destroy_Signature_0(p1: allocator_Signature, __p: *mut Signature) { __destroy_at_Signature(__p); }
}

impl allocator_traits_allocator_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_destroy_TorqueMessage_0_allocator_TorqueMessage_ref_TorqueMessage_ptr_3_a48e4(
        p1: allocator_TorqueMessage,
        __p: *mut TorqueMessage,
    ) {
        __destroy_at_TorqueMessage(__p);
    }
}

impl allocator_traits_allocator_TypeChecker {
    #[inline]
    pub unsafe fn destroy_TypeChecker_0(p1: allocator_TypeChecker, __p: *mut TypeChecker) {
        __destroy_at_TypeChecker(__p);
    }
}

impl allocator_traits_allocator_VisitResult {
    #[inline]
    pub unsafe fn destroy_VisitResult_0(p1: allocator_VisitResult, __p: *mut VisitResult) {
        __destroy_at_VisitResult(__p);
    }
}

impl allocator_traits_allocator_Parameter {
    #[inline]
    pub unsafe fn destroy_Parameter_0(p1: allocator_Parameter, __p: *mut Function_Parameter) {
        __destroy_at_Parameter(__p);
    }
}

impl allocator_traits_allocator_TemplateParameter {
    #[inline]
    pub unsafe fn destroy_TemplateParameter_0(p1: allocator_TemplateParameter, __p: *mut TemplateParameter) {
        __destroy_at_TemplateParameter(__p);
    }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn destroy_JsonValue_0(p1: allocator_JsonValue, __p: *mut JsonValue) { __destroy_at_JsonValue(__p); }
}

impl allocator_traits_allocator_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_JsonObject_ptr_0(p1: allocator_const_JsonObject_ptr) -> usize {
        usize::MAX / size_of::<*const JsonObject>()
    }
}

impl allocator_traits_3088 {
    #[inline]
    pub unsafe fn max_size_c13b(p1: allocator_const_AggregateType_ptr) -> usize {
        usize::MAX / size_of::<*const AggregateType>()
    }
}

impl allocator_traits_d086 {
    #[inline]
    pub unsafe fn max_size_89b1(p1: allocator_const_BuiltinPointerType_ptr) -> usize {
        usize::MAX / size_of::<*const BuiltinPointerType>()
    }
}

impl allocator_traits_allocator_const_ClassType_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_ClassType_ptr_0(p1: allocator_const_ClassType_ptr) -> usize {
        usize::MAX / size_of::<*const ClassType>()
    }
}

impl allocator_traits_allocator_const_ExternMacro_ptr {
    #[inline]
    pub unsafe fn max_size_9b70(p1: allocator_const_ExternMacro_ptr) -> usize {
        usize::MAX / size_of::<*const ExternMacro>()
    }
}

impl allocator_traits_allocator_const_Item_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_Item_ptr_0(p1: allocator_const_Item_ptr) -> usize {
        usize::MAX / size_of::<*const Item>()
    }
}

impl allocator_traits_allocator_const_Type_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_const_Type_ptr_0(p1: allocator_const_Type_ptr) -> usize {
        usize::MAX / size_of::<*const Type>()
    }
}

impl allocator_traits_46d2 {
    #[inline]
    pub unsafe fn max_size_30cc(p1: allocator_5322) -> usize {
        usize::MAX / size_of::<__hash_node_const_ClassType_ptr_void_ptr>()
    }
}

impl allocator_traits_e50a {
    #[inline]
    pub unsafe fn max_size_b3a8(p1: allocator_aeae) -> usize {
        usize::MAX / size_of::<__hash_node_const_Macro_ptr_void_ptr>()
    }
}

impl allocator_traits_fcf9 {
    #[inline]
    pub unsafe fn max_size_c767(p1: allocator_fa56) -> usize { usize::MAX / size_of::<__hash_node_2dd3>() }
}

impl allocator_traits_4491 {
    #[inline]
    pub unsafe fn max_size_2121(p1: allocator_9ae8) -> usize { usize::MAX / size_of::<__hash_node_3120>() }
}

impl allocator_traits_73ed {
    #[inline]
    pub unsafe fn max_size_9cda(p1: allocator_5d46) -> usize { usize::MAX / size_of::<__hash_node_f7c6>() }
}

impl allocator_traits_f8bd {
    #[inline]
    pub unsafe fn max_size_1480(p1: allocator_4e65) -> usize { usize::MAX / size_of::<__hash_node_0053>() }
}

impl allocator_traits_1cd9 {
    #[inline]
    pub unsafe fn max_size_5558(p1: allocator_a5f0) -> usize { usize::MAX / size_of::<__hash_node_0f90>() }
}

impl allocator_traits_342b {
    #[inline]
    pub unsafe fn max_size_265f(p1: allocator_a10f) -> usize { usize::MAX / size_of::<__hash_node_0dda>() }
}

impl allocator_traits_06d9 {
    #[inline]
    pub unsafe fn max_size_aea8(p1: allocator_617b) -> usize { usize::MAX / size_of::<__hash_node_8859>() }
}

impl allocator_traits_3401 {
    #[inline]
    pub unsafe fn max_size_616c(p1: allocator_e4eb) -> usize { usize::MAX / size_of::<__hash_node_8139>() }
}

impl allocator_traits_b7ad {
    #[inline]
    pub unsafe fn max_size_ec77(p1: allocator_0e5e) -> usize { usize::MAX / size_of::<__hash_node_459f>() }
}

impl allocator_traits_cdeb {
    #[inline]
    pub unsafe fn max_size_bd13(p1: allocator_d05e) -> usize { usize::MAX / size_of::<__hash_node_d4ca>() }
}

impl allocator_traits_77e5 {
    #[inline]
    pub unsafe fn max_size_ce63(p1: allocator_9476) -> usize { usize::MAX / size_of::<__hash_node_5ff8>() }
}

impl allocator_traits_c460 {
    #[inline]
    pub unsafe fn max_size_6fb7(p1: allocator_cab2) -> usize { usize::MAX / size_of::<__hash_node_57fd>() }
}

impl allocator_traits_941a {
    #[inline]
    pub unsafe fn max_size_49ea(p1: allocator_4602) -> usize { usize::MAX / size_of::<__hash_node_0906>() }
}

impl allocator_traits_70da {
    #[inline]
    pub unsafe fn max_size_67ba(p1: allocator_13de) -> usize { usize::MAX / size_of::<__hash_node_9506>() }
}

impl allocator_traits_ceed {
    #[inline]
    pub unsafe fn max_size_bc92(p1: allocator_9344) -> usize { usize::MAX / size_of::<__hash_node_30c1>() }
}

impl allocator_traits_5957 {
    #[inline]
    pub unsafe fn max_size_4c4a(p1: allocator___hash_node_string_void_ptr) -> usize {
        usize::MAX / size_of::<__hash_node_string_void_ptr>()
    }
}

impl allocator_traits_8ed2 {
    #[inline]
    pub unsafe fn max_size_fb45(p1: allocator___hash_node_Block_ptr_void_ptr) -> usize {
        usize::MAX / size_of::<__hash_node_Block_ptr_void_ptr>()
    }
}

impl allocator_traits_cd13 {
    #[inline]
    pub unsafe fn max_size_9063(p1: allocator_9202) -> usize {
        usize::MAX / size_of::<__hash_node_BuiltinPointerType_void_ptr>()
    }
}

impl allocator_traits_3276 {
    #[inline]
    pub unsafe fn max_size_716d(p1: allocator___hash_node_UnionType_void_ptr) -> usize {
        usize::MAX / size_of::<__hash_node_UnionType_void_ptr>()
    }
}

impl allocator_traits_c849 {
    #[inline]
    pub unsafe fn max_size_a586(p1: allocator_c9cb) -> usize { usize::MAX / size_of::<*mut __hash_node_base_e817>() }
}

impl allocator_traits_9458 {
    #[inline]
    pub unsafe fn max_size_b539(p1: allocator_ca71) -> usize { usize::MAX / size_of::<*mut __hash_node_base_6e6e>() }
}

impl allocator_traits_4d1f {
    #[inline]
    pub unsafe fn max_size_e8da(p1: allocator_a2f3) -> usize { usize::MAX / size_of::<*mut __hash_node_base_deba>() }
}

impl allocator_traits_cc9e {
    #[inline]
    pub unsafe fn max_size_8ddd(p1: allocator_f322) -> usize { usize::MAX / size_of::<*mut __hash_node_base_afdb>() }
}

impl allocator_traits_e17f {
    #[inline]
    pub unsafe fn max_size_aa42(p1: allocator_fc92) -> usize { usize::MAX / size_of::<*mut __hash_node_base_3f9f>() }
}

impl allocator_traits_dfb6 {
    #[inline]
    pub unsafe fn max_size_d991(p1: allocator_6849) -> usize { usize::MAX / size_of::<*mut __hash_node_base_92e5>() }
}

impl allocator_traits_3bac {
    #[inline]
    pub unsafe fn max_size_78be(p1: allocator_f0b0) -> usize { usize::MAX / size_of::<*mut __hash_node_base_8b6f>() }
}

impl allocator_traits_c916 {
    #[inline]
    pub unsafe fn max_size_506a(p1: allocator_aecf) -> usize { usize::MAX / size_of::<*mut __hash_node_base_5ed9>() }
}

impl allocator_traits_3448 {
    #[inline]
    pub unsafe fn max_size_f26e(p1: allocator_e981) -> usize { usize::MAX / size_of::<*mut __hash_node_base_0385>() }
}

impl allocator_traits_3326 {
    #[inline]
    pub unsafe fn max_size_c249(p1: allocator_1d30) -> usize { usize::MAX / size_of::<*mut __hash_node_base_57c6>() }
}

impl allocator_traits_30de {
    #[inline]
    pub unsafe fn max_size_fce1(p1: allocator_2c4f) -> usize { usize::MAX / size_of::<*mut __hash_node_base_db03>() }
}

impl allocator_traits_09db {
    #[inline]
    pub unsafe fn max_size_e3ae(p1: allocator_ed76) -> usize { usize::MAX / size_of::<*mut __hash_node_base_1db0>() }
}

impl allocator_traits_7034 {
    #[inline]
    pub unsafe fn max_size_a6c6(p1: allocator_adf1) -> usize { usize::MAX / size_of::<*mut __hash_node_base_5e66>() }
}

impl allocator_traits_e229 {
    #[inline]
    pub unsafe fn max_size_6bdf(p1: allocator_fe2a) -> usize { usize::MAX / size_of::<*mut __hash_node_base_b6af>() }
}

impl allocator_traits_446c {
    #[inline]
    pub unsafe fn max_size_9310(p1: allocator_42b7) -> usize { usize::MAX / size_of::<*mut __hash_node_base_c57a>() }
}

impl allocator_traits_a8ed {
    #[inline]
    pub unsafe fn max_size_7209(p1: allocator_a829) -> usize { usize::MAX / size_of::<*mut __hash_node_base_9383>() }
}

impl allocator_traits_caf8 {
    #[inline]
    pub unsafe fn max_size_44df(p1: allocator_05f1) -> usize { usize::MAX / size_of::<*mut __hash_node_base_f157>() }
}

impl allocator_traits_3d58 {
    #[inline]
    pub unsafe fn max_size_a686(p1: allocator_3095) -> usize {
        usize::MAX / size_of::<*mut __hash_node_base___hash_node_string_void_ptr_ptr>()
    }
}

impl allocator_traits_a1c7 {
    #[inline]
    pub unsafe fn max_size_fe7e(p1: allocator_b5c4) -> usize { usize::MAX / size_of::<*mut __hash_node_base_9947>() }
}

impl allocator_traits_214a {
    #[inline]
    pub unsafe fn max_size_ce36(p1: allocator_2df5) -> usize { usize::MAX / size_of::<*mut __hash_node_base_889a>() }
}

impl allocator_traits_ff93 {
    #[inline]
    pub unsafe fn max_size_0da3(p1: allocator_16e1) -> usize { usize::MAX / size_of::<*mut __hash_node_base_d60a>() }
}

impl allocator_traits_6e03 {
    #[inline]
    pub unsafe fn max_size_ea16(p1: allocator___list_node_Block_void_ptr) -> usize {
        usize::MAX / size_of::<__list_node_Block_void_ptr>()
    }
}

impl allocator_traits_133e {
    #[inline]
    pub unsafe fn max_size_65ec(p1: allocator_de51) -> usize { usize::MAX / size_of::<__shared_ptr_emplace_ca6a>() }
}

impl allocator_traits_22f4 {
    #[inline]
    pub unsafe fn max_size_bdad(p1: allocator_299f) -> usize {
        usize::MAX / size_of::<__tree_node_const_Item_ptr_void_ptr>()
    }
}

impl allocator_traits_9095 {
    #[inline]
    pub unsafe fn max_size_b441(p1: allocator_cbad) -> usize {
        usize::MAX / size_of::<__tree_node_const_Type_ptr_void_ptr>()
    }
}

impl allocator_traits_940a {
    #[inline]
    pub unsafe fn max_size_8716(p1: allocator_574c) -> usize {
        usize::MAX / size_of::<__tree_node___value_type_fn_Symbol_void_ptr>()
    }
}

impl allocator_traits_4906 {
    #[inline]
    pub unsafe fn max_size_bab8(p1: allocator_143e) -> usize { usize::MAX / size_of::<__tree_node_626b>() }
}

impl allocator_traits_1b31 {
    #[inline]
    pub unsafe fn max_size_6129(p1: allocator_59ae) -> usize { usize::MAX / size_of::<__tree_node_f607>() }
}

impl allocator_traits_be25 {
    #[inline]
    pub unsafe fn max_size_1b86(p1: allocator_4721) -> usize { usize::MAX / size_of::<__tree_node_dac4>() }
}

impl allocator_traits_fe48 {
    #[inline]
    pub unsafe fn max_size_4802(p1: allocator_c36b) -> usize { usize::MAX / size_of::<__tree_node_e233>() }
}

impl allocator_traits_3df7 {
    #[inline]
    pub unsafe fn max_size_80f8(p1: allocator_9528) -> usize { usize::MAX / size_of::<__tree_node_9539>() }
}

impl allocator_traits_3413 {
    #[inline]
    pub unsafe fn max_size_f354(p1: allocator_200e) -> usize { usize::MAX / size_of::<__tree_node_e12c>() }
}

impl allocator_traits_428d {
    #[inline]
    pub unsafe fn max_size_aae9(p1: allocator_9929) -> usize { usize::MAX / size_of::<__tree_node_ef39>() }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn max_size_d5a4(p1: allocator_3c13) -> usize { usize::MAX / size_of::<__tree_node_7f6d>() }
}

impl allocator_traits_09ec {
    #[inline]
    pub unsafe fn max_size_5593(p1: allocator_8968) -> usize { usize::MAX / size_of::<__tree_node_0a9b>() }
}

impl allocator_traits_a5a6 {
    #[inline]
    pub unsafe fn max_size_435b(p1: allocator_28b7) -> usize { usize::MAX / size_of::<__tree_node_2ade>() }
}

impl allocator_traits_0a89 {
    #[inline]
    pub unsafe fn max_size_4188(p1: allocator_eb67) -> usize { usize::MAX / size_of::<__tree_node_5506>() }
}

impl allocator_traits_53d4 {
    #[inline]
    pub unsafe fn max_size_1ff4(p1: allocator_f9d7) -> usize { usize::MAX / size_of::<__tree_node_c194>() }
}

impl allocator_traits_e922 {
    #[inline]
    pub unsafe fn max_size_6690(p1: allocator_3112) -> usize { usize::MAX / size_of::<__tree_node_0463>() }
}

impl allocator_traits_6a5a {
    #[inline]
    pub unsafe fn max_size_7d05(p1: allocator_4b7e) -> usize { usize::MAX / size_of::<__tree_node_6fc0>() }
}

impl allocator_traits_ae01 {
    #[inline]
    pub unsafe fn max_size_c4bf(p1: allocator_e28e) -> usize { usize::MAX / size_of::<__tree_node_a8af>() }
}

impl allocator_traits_ec0f {
    #[inline]
    pub unsafe fn max_size_535c(p1: allocator_b8d9) -> usize { usize::MAX / size_of::<__tree_node_d861>() }
}

impl allocator_traits_04c6 {
    #[inline]
    pub unsafe fn max_size_bdbb(p1: allocator_4e6e) -> usize { usize::MAX / size_of::<__tree_node_c7d7>() }
}

impl allocator_traits_6daf {
    #[inline]
    pub unsafe fn max_size_1647(p1: allocator_fda3) -> usize { usize::MAX / size_of::<__tree_node_087f>() }
}

impl allocator_traits_f049 {
    #[inline]
    pub unsafe fn max_size_1057(p1: allocator_cbf4) -> usize { usize::MAX / size_of::<__tree_node_154f>() }
}

impl allocator_traits_c1c6 {
    #[inline]
    pub unsafe fn max_size_406a(p1: allocator_293a) -> usize { usize::MAX / size_of::<__tree_node_ebfa>() }
}

impl allocator_traits_e3e8 {
    #[inline]
    pub unsafe fn max_size_f353(p1: allocator_5e07) -> usize { usize::MAX / size_of::<__tree_node_db3d>() }
}

impl allocator_traits_2c9e {
    #[inline]
    pub unsafe fn max_size_e595(p1: allocator_d43d) -> usize { usize::MAX / size_of::<__tree_node_81d5>() }
}

impl allocator_traits_359d {
    #[inline]
    pub unsafe fn max_size_8c72(p1: allocator_4da8) -> usize { usize::MAX / size_of::<__tree_node_327a>() }
}

impl allocator_traits_7c07 {
    #[inline]
    pub unsafe fn max_size_0c42(p1: allocator_3a15) -> usize { usize::MAX / size_of::<__tree_node_4225>() }
}

impl allocator_traits_c9ca {
    #[inline]
    pub unsafe fn max_size_8a4d(p1: allocator_6006) -> usize { usize::MAX / size_of::<__tree_node_c5c5>() }
}

impl allocator_traits_5304 {
    #[inline]
    pub unsafe fn max_size_f317(p1: allocator___tree_node_string_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_string_void_ptr>()
    }
}

impl allocator_traits_14c6 {
    #[inline]
    pub unsafe fn max_size_bfe0(p1: allocator___tree_node_CppInclude_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_CppInclude_void_ptr>()
    }
}

impl allocator_traits_b079 {
    #[inline]
    pub unsafe fn max_size_d2fe(p1: allocator___tree_node_SourceId_void_ptr) -> usize {
        usize::MAX / size_of::<__tree_node_SourceId_void_ptr>()
    }
}

impl allocator_traits_d24b {
    #[inline]
    pub unsafe fn max_size_b7cb(p1: allocator_optional_const_Type_ptr) -> usize {
        usize::MAX / size_of::<optional_const_Type_ptr>()
    }
}

impl allocator_traits_d7e2 {
    #[inline]
    pub unsafe fn max_size_10ee(p1: allocator_e390) -> usize { usize::MAX / size_of::<pair_61bd>() }
}

impl allocator_traits_allocator_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_pair_string_string_0_allocator_pair_string_string_ref_385_0d5a1(
        p1: allocator_pair_string_string,
    ) -> usize {
        usize::MAX / size_of::<pair_string_string>()
    }
}

impl allocator_traits_allocator_pair_string_JsonValue {
    #[inline]
    pub unsafe fn max_size_51ec(p1: allocator_pair_string_JsonValue) -> usize {
        usize::MAX / size_of::<pair_string_JsonValue>()
    }
}

impl allocator_traits_182f {
    #[inline]
    pub unsafe fn max_size_f71b(p1: allocator_pair_GenericCallable_ptr_string) -> usize {
        usize::MAX / size_of::<pair_GenericCallable_ptr_string>()
    }
}

impl allocator_traits_2940 {
    #[inline]
    pub unsafe fn max_size_edc7(p1: allocator_6962) -> usize {
        usize::MAX / size_of::<pair_SourcePosition_SourcePosition>()
    }
}

impl allocator_traits_ac68 {
    #[inline]
    pub unsafe fn max_size_8af1(p1: allocator_pair_TorqueMacro_ptr_SourceId) -> usize {
        usize::MAX / size_of::<pair_TorqueMacro_ptr_SourceId>()
    }
}

impl allocator_traits_allocator_string_ptr {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_string_ptr_0_allocator_string_ptr_ref_385_84120(
        p1: allocator_string_ptr,
    ) -> usize {
        usize::MAX / size_of::<*mut string>()
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_string_0_allocator_string_ref_385_e6949(p1: allocator_string) -> usize {
        usize::MAX / size_of::<string>()
    }
}

impl allocator_traits_faab {
    #[inline]
    pub unsafe fn max_size_efe9(p1: allocator_unique_ptr_InstanceTypeTree) -> usize {
        usize::MAX / size_of::<unique_ptr_InstanceTypeTree>()
    }
}

impl allocator_traits_1fc9 {
    #[inline]
    pub unsafe fn max_size_5abc(p1: allocator_unique_ptr_AggregateType) -> usize {
        usize::MAX / size_of::<unique_ptr_AggregateType>()
    }
}

impl allocator_traits_allocator_unique_ptr_AstNode {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_AstNode_0(p1: allocator_unique_ptr_AstNode) -> usize {
        usize::MAX / size_of::<unique_ptr_AstNode>()
    }
}

impl allocator_traits_65ad {
    #[inline]
    pub unsafe fn max_size_8612(p1: allocator_unique_ptr_Binding_LocalLabel) -> usize {
        usize::MAX / size_of::<unique_ptr_Binding_LocalLabel>()
    }
}

impl allocator_traits_7751 {
    #[inline]
    pub unsafe fn max_size_3442(p1: allocator_unique_ptr_Binding_LocalValue) -> usize {
        usize::MAX / size_of::<unique_ptr_Binding_LocalValue>()
    }
}

impl allocator_traits_3b30 {
    #[inline]
    pub unsafe fn max_size_d377(p1: allocator_unique_ptr_BitFieldStructType) -> usize {
        usize::MAX / size_of::<unique_ptr_BitFieldStructType>()
    }
}

impl allocator_traits_allocator_unique_ptr_Declarable {
    #[inline]
    pub unsafe fn max_size_d913(p1: allocator_unique_ptr_Declarable) -> usize {
        usize::MAX / size_of::<unique_ptr_Declarable>()
    }
}

impl allocator_traits_allocator_unique_ptr_Namespace {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Namespace_0(p1: allocator_unique_ptr_Namespace) -> usize {
        usize::MAX / size_of::<unique_ptr_Namespace>()
    }
}

impl allocator_traits_allocator_unique_ptr_Rule {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Rule_0(p1: allocator_unique_ptr_Rule) -> usize {
        usize::MAX / size_of::<unique_ptr_Rule>()
    }
}

impl allocator_traits_allocator_unique_ptr_Symbol {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Symbol_0(p1: allocator_unique_ptr_Symbol) -> usize {
        usize::MAX / size_of::<unique_ptr_Symbol>()
    }
}

impl allocator_traits_allocator_unique_ptr_Type {
    #[inline]
    pub unsafe fn max_size_allocator_unique_ptr_Type_0(p1: allocator_unique_ptr_Type) -> usize {
        usize::MAX / size_of::<unique_ptr_Type>()
    }
}

impl allocator_traits_allocator_vector_string {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_vector_string_0_allocator_vector_string_ref_385_5a64d(
        p1: allocator_vector_string,
    ) -> usize {
        usize::MAX / size_of::<vector_string>()
    }
}

impl allocator_traits_allocator_vector_Declaration_ptr {
    #[inline]
    pub unsafe fn max_size_f1ad(p1: allocator_vector_Declaration_ptr) -> usize {
        usize::MAX / size_of::<vector_Declaration_ptr>()
    }
}

impl allocator_traits_allocator_usize {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_usize_0_allocator_usize_ref_385_c6e6c(p1: allocator_usize) -> usize {
        usize::MAX / size_of::<usize>()
    }
}

impl allocator_traits_allocator_Annotation {
    #[inline]
    pub unsafe fn max_size_allocator_Annotation_0(p1: allocator_Annotation) -> usize {
        usize::MAX / size_of::<Annotation>()
    }
}

impl allocator_traits_allocator_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn max_size_f31e(p1: allocator_Binding_LocalLabel_ptr) -> usize {
        usize::MAX / size_of::<*mut Binding_LocalLabel>()
    }
}

impl allocator_traits_allocator_BitField {
    #[inline]
    pub unsafe fn max_size_allocator_BitField_0(p1: allocator_BitField) -> usize { usize::MAX / size_of::<BitField>() }
}

impl allocator_traits_allocator_BitFieldDeclaration {
    #[inline]
    pub unsafe fn max_size_allocator_BitFieldDeclaration_0(p1: allocator_BitFieldDeclaration) -> usize {
        usize::MAX / size_of::<BitFieldDeclaration>()
    }
}

impl allocator_traits_allocator_Block_ptr_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Block_ptr_ptr_0(p1: allocator_Block_ptr_ptr) -> usize {
        usize::MAX / size_of::<*mut *mut Block>()
    }
}

impl allocator_traits_allocator_Block_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Block_ptr_0(p1: allocator_Block_ptr) -> usize {
        usize::MAX / size_of::<*mut Block>()
    }
}

impl allocator_traits_allocator_Builtin_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Builtin_ptr_0(p1: allocator_Builtin_ptr) -> usize {
        usize::MAX / size_of::<*mut Builtin>()
    }
}

impl allocator_traits_allocator_ClassFieldExpression {
    #[inline]
    pub unsafe fn max_size_allocator_ClassFieldExpression_0(p1: allocator_ClassFieldExpression) -> usize {
        usize::MAX / size_of::<ClassFieldExpression>()
    }
}

impl allocator_traits_allocator_ConditionalAnnotation {
    #[inline]
    pub unsafe fn max_size_7bf7(p1: allocator_ConditionalAnnotation) -> usize {
        usize::MAX / size_of::<ConditionalAnnotation>()
    }
}

impl allocator_traits_allocator_Declarable_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Declarable_ptr_0(p1: allocator_Declarable_ptr) -> usize {
        usize::MAX / size_of::<*mut Declarable>()
    }
}

impl allocator_traits_allocator_Declaration_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Declaration_ptr_0(p1: allocator_Declaration_ptr) -> usize {
        usize::MAX / size_of::<*mut Declaration>()
    }
}

impl allocator_traits_allocator_DefinitionLocation {
    #[inline]
    pub unsafe fn max_size_allocator_DefinitionLocation_0(p1: allocator_DefinitionLocation) -> usize {
        usize::MAX / size_of::<DefinitionLocation>()
    }
}

impl allocator_traits_allocator_Entry {
    #[inline]
    pub unsafe fn max_size_allocator_Entry_0(p1: allocator_Entry) -> usize {
        usize::MAX / size_of::<EnumDescription_Entry>()
    }
}

impl allocator_traits_allocator_EnumDescription {
    #[inline]
    pub unsafe fn max_size_allocator_EnumDescription_0(p1: allocator_EnumDescription) -> usize {
        usize::MAX / size_of::<EnumDescription>()
    }
}

impl allocator_traits_allocator_EnumEntry {
    #[inline]
    pub unsafe fn max_size_allocator_EnumEntry_0(p1: allocator_EnumEntry) -> usize {
        usize::MAX / size_of::<EnumEntry>()
    }
}

impl allocator_traits_allocator_Expression_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Expression_ptr_0(p1: allocator_Expression_ptr) -> usize {
        usize::MAX / size_of::<*mut Expression>()
    }
}

impl allocator_traits_allocator_Field {
    #[inline]
    pub unsafe fn max_size_allocator_Field_0(p1: allocator_Field) -> usize { usize::MAX / size_of::<Field>() }
}

impl allocator_traits_allocator_GenericCallable_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_GenericCallable_ptr_0(p1: allocator_GenericCallable_ptr) -> usize {
        usize::MAX / size_of::<*mut GenericCallable>()
    }
}

impl allocator_traits_allocator_GenericParameter {
    #[inline]
    pub unsafe fn max_size_allocator_GenericParameter_0(p1: allocator_GenericParameter) -> usize {
        usize::MAX / size_of::<GenericParameter>()
    }
}

impl allocator_traits_allocator_GenericType_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_GenericType_ptr_0(p1: allocator_GenericType_ptr) -> usize {
        usize::MAX / size_of::<*mut GenericType>()
    }
}

impl allocator_traits_allocator_KytheInlineMetadata {
    #[inline]
    pub unsafe fn max_size_allocator_KytheInlineMetadata_0(p1: allocator_KytheInlineMetadata) -> usize {
        usize::MAX / size_of::<GlobalContext_KytheInlineMetadata>()
    }
}

impl allocator_traits_allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Identifier_ptr_0(p1: allocator_Identifier_ptr) -> usize {
        usize::MAX / size_of::<*mut Identifier>()
    }
}

impl allocator_traits_allocator_Instruction {
    #[inline]
    pub unsafe fn max_size_allocator_Instruction_0(p1: allocator_Instruction) -> usize {
        usize::MAX / size_of::<Instruction>()
    }
}

impl allocator_traits_allocator_Item {
    #[inline]
    pub unsafe fn max_size_allocator_Item_0(p1: allocator_Item) -> usize { usize::MAX / size_of::<Item>() }
}

impl allocator_traits_allocator_LabelAndTypes {
    #[inline]
    pub unsafe fn max_size_allocator_LabelAndTypes_0(p1: allocator_LabelAndTypes) -> usize {
        usize::MAX / size_of::<LabelAndTypes>()
    }
}

impl allocator_traits_allocator_LabelDeclaration {
    #[inline]
    pub unsafe fn max_size_allocator_LabelDeclaration_0(p1: allocator_LabelDeclaration) -> usize {
        usize::MAX / size_of::<LabelDeclaration>()
    }
}

impl allocator_traits_allocator_Macro_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Macro_ptr_0(p1: allocator_Macro_ptr) -> usize {
        usize::MAX / size_of::<*mut Macro>()
    }
}

impl allocator_traits_allocator_MatchedInput {
    #[inline]
    pub unsafe fn max_size_allocator_MatchedInput_0(p1: allocator_MatchedInput) -> usize {
        usize::MAX / size_of::<MatchedInput>()
    }
}

impl allocator_traits_allocator_Method_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Method_ptr_0(p1: allocator_Method_ptr) -> usize {
        usize::MAX / size_of::<*mut Method>()
    }
}

impl allocator_traits_allocator_NameAndExpression {
    #[inline]
    pub unsafe fn max_size_allocator_NameAndExpression_0(p1: allocator_NameAndExpression) -> usize {
        usize::MAX / size_of::<NameAndExpression>()
    }
}

impl allocator_traits_allocator_NameAndTypeExpression {
    #[inline]
    pub unsafe fn max_size_9707(p1: allocator_NameAndTypeExpression) -> usize {
        usize::MAX / size_of::<NameAndTypeExpression>()
    }
}

impl allocator_traits_allocator_Namespace_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Namespace_ptr_0(p1: allocator_Namespace_ptr) -> usize {
        usize::MAX / size_of::<*mut Namespace>()
    }
}

impl allocator_traits_allocator_ObjectSlotKind {
    #[inline]
    pub unsafe fn max_size_allocator_ObjectSlotKind_0(p1: allocator_ObjectSlotKind) -> usize {
        usize::MAX / size_of::<ObjectSlotKind>()
    }
}

impl allocator_traits_allocator_ParseResult {
    #[inline]
    pub unsafe fn max_size_allocator_ParseResult_0(p1: allocator_ParseResult) -> usize {
        usize::MAX / size_of::<ParseResult>()
    }
}

impl allocator_traits_allocator_RuntimeFunction_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_RuntimeFunction_ptr_0(p1: allocator_RuntimeFunction_ptr) -> usize {
        usize::MAX / size_of::<*mut RuntimeFunction>()
    }
}

impl allocator_traits_allocator_Signature {
    #[inline]
    pub unsafe fn max_size_allocator_Signature_0(p1: allocator_Signature) -> usize {
        usize::MAX / size_of::<Signature>()
    }
}

impl allocator_traits_allocator_SourceId {
    #[inline]
    pub unsafe fn max_size_allocator_SourceId_0(p1: allocator_SourceId) -> usize { usize::MAX / size_of::<SourceId>() }
}

impl allocator_traits_allocator_SourcePosition {
    #[inline]
    pub unsafe fn max_size_allocator_SourcePosition_0(p1: allocator_SourcePosition) -> usize {
        usize::MAX / size_of::<SourcePosition>()
    }
}

impl allocator_traits_allocator_Statement_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Statement_ptr_0(p1: allocator_Statement_ptr) -> usize {
        usize::MAX / size_of::<*mut Statement>()
    }
}

impl allocator_traits_allocator_StructFieldExpression {
    #[inline]
    pub unsafe fn max_size_45a4(p1: allocator_StructFieldExpression) -> usize {
        usize::MAX / size_of::<StructFieldExpression>()
    }
}

impl allocator_traits_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn __Cr_max_size_allocator_Symbol_ptr_0_allocator_Symbol_ptr_ref_385_9ca34(
        p1: allocator_Symbol_ptr,
    ) -> usize {
        usize::MAX / size_of::<*mut Symbol>()
    }
}

impl allocator_traits_allocator_TorqueMessage {
    #[inline]
    pub unsafe fn max_size_allocator_TorqueMessage_0(p1: allocator_TorqueMessage) -> usize {
        usize::MAX / size_of::<TorqueMessage>()
    }
}

impl allocator_traits_allocator_TryHandler_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_TryHandler_ptr_0(p1: allocator_TryHandler_ptr) -> usize {
        usize::MAX / size_of::<*mut TryHandler>()
    }
}

impl allocator_traits_allocator_TypeAlias_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_TypeAlias_ptr_0(p1: allocator_TypeAlias_ptr) -> usize {
        usize::MAX / size_of::<*mut TypeAlias>()
    }
}

impl allocator_traits_allocator_TypeChecker {
    #[inline]
    pub unsafe fn max_size_allocator_TypeChecker_0(p1: allocator_TypeChecker) -> usize {
        usize::MAX / size_of::<TypeChecker>()
    }
}

impl allocator_traits_allocator_TypeConstraint {
    #[inline]
    pub unsafe fn max_size_allocator_TypeConstraint_0(p1: allocator_TypeConstraint) -> usize {
        usize::MAX / size_of::<TypeConstraint>()
    }
}

impl allocator_traits_allocator_TypeExpression_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_TypeExpression_ptr_0(p1: allocator_TypeExpression_ptr) -> usize {
        usize::MAX / size_of::<*mut TypeExpression>()
    }
}

impl allocator_traits_allocator_TypeswitchCase {
    #[inline]
    pub unsafe fn max_size_allocator_TypeswitchCase_0(p1: allocator_TypeswitchCase) -> usize {
        usize::MAX / size_of::<TypeswitchCase>()
    }
}

impl allocator_traits_allocator_Value_ptr {
    #[inline]
    pub unsafe fn max_size_allocator_Value_ptr_0(p1: allocator_Value_ptr) -> usize {
        usize::MAX / size_of::<*mut Value>()
    }
}

impl allocator_traits_allocator_VisitResult {
    #[inline]
    pub unsafe fn max_size_allocator_VisitResult_0(p1: allocator_VisitResult) -> usize {
        usize::MAX / size_of::<VisitResult>()
    }
}

impl allocator_traits_allocator_Parameter {
    #[inline]
    pub unsafe fn max_size_allocator_Parameter_0(p1: allocator_Parameter) -> usize {
        usize::MAX / size_of::<Function_Parameter>()
    }
}

impl allocator_traits_allocator_TemplateParameter {
    #[inline]
    pub unsafe fn max_size_allocator_TemplateParameter_0(p1: allocator_TemplateParameter) -> usize {
        usize::MAX / size_of::<TemplateParameter>()
    }
}

impl allocator_traits_allocator_JsonValue {
    #[inline]
    pub unsafe fn max_size_allocator_JsonValue_0(p1: allocator_JsonValue) -> usize {
        usize::MAX / size_of::<JsonValue>()
    }
}

impl allocator_traits_allocator_const_Type_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_const_Type_ptr_0(
        __a: allocator_const_Type_ptr,
    ) -> allocator_const_Type_ptr {
        __a
    }
}

impl allocator_traits_9095 {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_dc46(__a: allocator_cbad) -> allocator_cbad { __a }
}

impl allocator_traits_eb5f {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_b4e3(__a: allocator_3c13) -> allocator_3c13 { __a }
}

impl allocator_traits_182f {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_a40e(
        __a: allocator_pair_GenericCallable_ptr_string,
    ) -> allocator_pair_GenericCallable_ptr_string {
        __a
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_select_on_container_copy_construction_allocator_string_0_allocator_string_ref_396_a21a2(
        __a: allocator_string,
    ) -> allocator_string {
        __a
    }
}

impl allocator_traits_allocator_Binding_LocalLabel_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_c363(
        __a: allocator_Binding_LocalLabel_ptr,
    ) -> allocator_Binding_LocalLabel_ptr {
        __a
    }
}

impl allocator_traits_allocator_Block_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Block_ptr_0(
        __a: allocator_Block_ptr,
    ) -> allocator_Block_ptr {
        __a
    }
}

impl allocator_traits_allocator_ConditionalAnnotation {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_7669(
        __a: allocator_ConditionalAnnotation,
    ) -> allocator_ConditionalAnnotation {
        __a
    }
}

impl allocator_traits_allocator_Declarable_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Declarable_ptr_0(
        __a: allocator_Declarable_ptr,
    ) -> allocator_Declarable_ptr {
        __a
    }
}

impl allocator_traits_allocator_DefinitionLocation {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_DefinitionLocation_0(
        __a: allocator_DefinitionLocation,
    ) -> allocator_DefinitionLocation {
        __a
    }
}

impl allocator_traits_allocator_Expression_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Expression_ptr_0(
        __a: allocator_Expression_ptr,
    ) -> allocator_Expression_ptr {
        __a
    }
}

impl allocator_traits_allocator_GenericParameter {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_GenericParameter_0(
        __a: allocator_GenericParameter,
    ) -> allocator_GenericParameter {
        __a
    }
}

impl allocator_traits_allocator_Identifier_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Identifier_ptr_0(
        __a: allocator_Identifier_ptr,
    ) -> allocator_Identifier_ptr {
        __a
    }
}

impl allocator_traits_allocator_LabelDeclaration {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_LabelDeclaration_0(
        __a: allocator_LabelDeclaration,
    ) -> allocator_LabelDeclaration {
        __a
    }
}

impl allocator_traits_allocator_Symbol_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_Symbol_ptr_0(
        __a: allocator_Symbol_ptr,
    ) -> allocator_Symbol_ptr {
        __a
    }
}

impl allocator_traits_allocator_TypeExpression_ptr {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_TypeExpression_ptr_0(
        __a: allocator_TypeExpression_ptr,
    ) -> allocator_TypeExpression_ptr {
        __a
    }
}

impl allocator_traits_allocator_VisitResult {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_VisitResult_0(
        __a: allocator_VisitResult,
    ) -> allocator_VisitResult {
        __a
    }
}

impl allocator_traits_allocator_TemplateParameter {
    #[inline]
    pub unsafe fn select_on_container_copy_construction_allocator_TemplateParameter_0(
        __a: allocator_TemplateParameter,
    ) -> allocator_TemplateParameter {
        __a
    }
}
