// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::lib::__hash_table::{__hash_node_459f, __hash_node_5ff8, __hash_node_9506, __hash_node_string_void_ptr};
use crate::lib::__memory::allocator::{
    allocator_0e5e, allocator_13de, allocator_28b7, allocator_3c13, allocator_9476,
    allocator___hash_node_string_void_ptr, allocator___tree_node_string_void_ptr, allocator_i8,
};
use crate::lib::__tree::{__tree_node_2ade, __tree_node_7f6d, __tree_node_string_void_ptr};
use crate::lib::__utility::pair::{
    pair_const_string_string, pair_const_string_usize, pair_const_usize_usize, pair_i32_i32, pair_string_string,
    pair_usize_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple};
use crate::src::torque::ast::{
    Annotation, AnnotationParameter, BitFieldDeclaration, BitFieldStructDeclaration, ClassFieldExpression,
    ClassFieldIndexInfo, ConditionalAnnotation, ConditionalExpression, Declaration, EnumDescription,
    EnumDescription_Entry, Expression, ExpressionStatement, GenericParameter, Identifier, ImplicitParameters,
    LabelAndTypes, NameAndExpression, NameAndTypeExpression, Statement, StructFieldExpression, TryHandler,
    TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::{Block, CfgAssembler, ControlFlowGraph};
use crate::src::torque::copies::lib::__functional::function::__Cr_function_fn_c4f1c;
use crate::src::torque::copies::lib::__hash_table::{
    __hash_node_0053, __hash_node_0906, __hash_node_0dda, __hash_node_0f90, __hash_node_2dd3, __hash_node_30c1,
    __hash_node_3120, __hash_node_57fd, __hash_node_8139, __hash_node_8859, __hash_node_Block_ptr_void_ptr,
    __hash_node_BuiltinPointerType_void_ptr, __hash_node_UnionType_void_ptr, __hash_node_const_ClassType_ptr_void_ptr,
    __hash_node_const_Macro_ptr_void_ptr, __hash_node_d4ca, __hash_node_ed6e, __hash_node_f7c6,
};
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_143e, allocator_200e, allocator_293a, allocator_299f, allocator_3112, allocator_3a15, allocator_4602,
    allocator_4721, allocator_4b7e, allocator_4da8, allocator_4e65, allocator_4e6e, allocator_5322, allocator_574c,
    allocator_59ae, allocator_5d46, allocator_5e07, allocator_6006, allocator_617b, allocator_8968, allocator_9202,
    allocator_9344, allocator_9528, allocator_9929, allocator_9ae8, allocator___hash_node_Block_ptr_void_ptr,
    allocator___hash_node_UnionType_void_ptr, allocator___tree_node_CppInclude_void_ptr,
    allocator___tree_node_SourceId_void_ptr, allocator_a10f, allocator_a5f0, allocator_aeae, allocator_b8d9,
    allocator_c36b, allocator_cab2, allocator_cbad, allocator_cbf4, allocator_d05e, allocator_d43d, allocator_e28e,
    allocator_e4eb, allocator_eb67, allocator_f9d7, allocator_fa56, allocator_fda3,
};
use crate::src::torque::copies::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::src::torque::copies::lib::__optional::optional::{optional_Stack_const_Type_ptr, optional_const_Type_ptr};
use crate::src::torque::copies::lib::__tree::{
    __tree_node_0463, __tree_node_087f, __tree_node_0a9b, __tree_node_154f, __tree_node_327a, __tree_node_4225,
    __tree_node_5506, __tree_node_626b, __tree_node_6fc0, __tree_node_81d5, __tree_node_9539,
    __tree_node_CppInclude_void_ptr, __tree_node_SourceId_void_ptr, __tree_node___value_type_fn_Symbol_void_ptr,
    __tree_node_a8af, __tree_node_c194, __tree_node_c5c5, __tree_node_c7d7, __tree_node_const_Item_ptr_void_ptr,
    __tree_node_const_Type_ptr_void_ptr, __tree_node_d861, __tree_node_dac4, __tree_node_db3d, __tree_node_e12c,
    __tree_node_e233, __tree_node_ebfa, __tree_node_ef39, __tree_node_f607,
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
use crate::src::torque::copies::lib::__vector::vector::{
    vector_Declaration_ptr, vector_TypeConstraint, vector_TypeExpression_ptr, vector_const_Type_ptr,
};
use crate::src::torque::copies::lib::list::{__list_node_Block_void_ptr, __list_node_base_Block_void_ptr};
use crate::src::torque::copies::lib::map::JsonObject;
use crate::src::torque::copies::lib::tuple::{
    __Cr_tuple_Expression_ptr_ref_1ab56, __Cr_tuple_Expression_ptr_ref_be346, tuple_ClassType_ptr_ref,
    tuple_ExternMacro_ptr_ref, tuple_SourceId_ref, tuple_fn_ref, tuple_pair_usize_Symbol_ptr_ref,
    tuple_vector_const_Type_ptr_ref,
};
use crate::src::torque::cpp_builder::{File, Function_Parameter, IncludeGuardScope, TemplateParameter};
use crate::src::torque::declarable::{
    Builtin, Callable, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace,
    RuntimeFunction, TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
use crate::src::torque::global_context::{CppInclude, GlobalContext_KytheInlineMetadata};
use crate::src::torque::implementation_visitor::{
    Binding_LocalLabel, Binding_LocalValue, BindingsManager_LocalLabel, LocalLabel, LocationReference,
};
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature,
    SpecializationKey_GenericType, Type, TypeChecker, UnionType, VisitResult,
};
use crate::src::torque::utils::{Stack_DefinitionLocation, Stack_const_Type_ptr, Stack_string, TorqueMessage};

#[inline]
pub unsafe fn construct_at_c717(
    __location: *mut *const JsonObject,
    __args: *const JsonObject,
) -> *mut *const JsonObject {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_a31a(
    __location: *mut *const JsonObject,
    __args: *const JsonObject,
) -> *mut *const JsonObject {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_0e89(
    __location: *mut *const AggregateType,
    __args: *const AggregateType,
) -> *mut *const AggregateType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9b90(
    __location: *mut *const BuiltinPointerType,
    __args: *const BuiltinPointerType,
) -> *mut *const BuiltinPointerType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_7f62(__location: *mut *const Callable, __args: *mut Callable) -> *mut *const Callable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_f912(__location: *mut *const ClassType, __args: *const ClassType) -> *mut *const ClassType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_c07c(__location: *mut *const ClassType, __args: *const ClassType) -> *mut *const ClassType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_2ce2(
    __location: *mut *const ExternMacro,
    __args: *const ExternMacro,
) -> *mut *const ExternMacro {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_97ac(
    __location: *mut *const ExternMacro,
    __args: *const ExternMacro,
) -> *mut *const ExternMacro {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_const_Item_ptr_4267(__location: *mut *const Item, __args: *const Item) -> *mut *const Item {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_const_Item_ptr_fa53(__location: *mut *const Item, __args: *const Item) -> *mut *const Item {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_const_Macro_ptr_bd66(
    __location: *mut *const Macro,
    __args: *const Macro,
) -> *mut *const Macro {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_const_Type_ptr_Type_ptr_ptr(__location: *mut *const Type) -> *mut *const Type {
    rt::new_at(__location, std::ptr::null::<Type>())
}

#[inline]
pub unsafe fn construct_at_const_Type_ptr_71e9(__location: *mut *const Type, __args: *const Type) -> *mut *const Type {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_const_Type_ptr_2d47(__location: *mut *const Type, __args: *const Type) -> *mut *const Type {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9920(
    __location: *mut __hash_node_const_ClassType_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_5322,
    __args_4: *const ClassType,
) -> *mut __hash_node_const_ClassType_ptr_void_ptr {
    __hash_node_const_ClassType_ptr_void_ptr::ctor_414d(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_1df3(
    __location: *mut __hash_node_const_Macro_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_aeae,
    __args_4: *const Macro,
) -> *mut __hash_node_const_Macro_ptr_void_ptr {
    __hash_node_const_Macro_ptr_void_ptr::ctor_446d(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_7e18(
    __location: *mut __hash_node_2dd3,
    __args: usize,
    __args_3: allocator_fa56,
    __args_4: piecewise_construct_t,
    __args_5: tuple_ClassType_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_2dd3 {
    __hash_node_2dd3::ctor_f636(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_d88e(
    __location: *mut __hash_node_3120,
    __args: usize,
    __args_3: allocator_9ae8,
    __args_4: __Cr_pair_const_Declarable_ptr_usize_df493,
) -> *mut __hash_node_3120 {
    __hash_node_3120::ctor_faae(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_926d(
    __location: *mut __hash_node_f7c6,
    __args: usize,
    __args_3: allocator_5d46,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_Expression_ptr_ref_1ab56,
    __args_6: tuple,
) -> *mut __hash_node_f7c6 {
    __hash_node_f7c6::ctor_ad50(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_d308(
    __location: *mut __hash_node_f7c6,
    __args: usize,
    __args_3: allocator_5d46,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_Expression_ptr_ref_be346,
    __args_6: tuple,
) -> *mut __hash_node_f7c6 {
    __hash_node_f7c6::ctor_a2f2(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_e46f(
    __location: *mut __hash_node_0053,
    __args: usize,
    __args_3: allocator_4e65,
    __args_4: __Cr_pair_const_Field_ptr_usize_5a304,
) -> *mut __hash_node_0053 {
    __hash_node_0053::ctor_e852(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_9905(
    __location: *mut __hash_node_0f90,
    __args: usize,
    __args_3: allocator_a5f0,
    __args_4: __Cr_pair_const_Value_ptr_usize_4884e,
) -> *mut __hash_node_0f90 {
    __hash_node_0f90::ctor_5364(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_3ab2(
    __location: *mut __hash_node_0dda,
    __args: usize,
    __args_3: allocator_a10f,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_7c4f5,
    __args_6: tuple,
) -> *mut __hash_node_0dda {
    __hash_node_0dda::ctor_dfaa(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_c7ee(
    __location: *mut __hash_node_8859,
    __args: usize,
    __args_3: allocator_617b,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_8859 {
    __hash_node_8859::ctor_1119(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_d979(
    __location: *mut __hash_node_8139,
    __args: usize,
    __args_3: allocator_e4eb,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_8139 {
    __hash_node_8139::ctor_ec95(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_f5ee(
    __location: *mut __hash_node_459f,
    __args: usize,
    __args_3: allocator_0e5e,
    __args_4: *const pair_const_string_string,
) -> *mut __hash_node_459f {
    __hash_node_459f::ctor_2b40(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_3fad(
    __location: *mut __hash_node_d4ca,
    __args: usize,
    __args_3: allocator_d05e,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_d4ca {
    __hash_node_d4ca::ctor_e0a7(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_f3d8(
    __location: *mut __hash_node_5ff8,
    __args: usize,
    __args_3: allocator_9476,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_5ff8 {
    __hash_node_5ff8::ctor_45ff(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_804c(
    __location: *mut __hash_node_57fd,
    __args: usize,
    __args_3: allocator_cab2,
    __args_4: piecewise_construct_t,
    __args_5: tuple_vector_const_Type_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_57fd {
    __hash_node_57fd::ctor_cfd2(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_d588(
    __location: *mut __hash_node_0906,
    __args: usize,
    __args_3: allocator_4602,
    __args_4: piecewise_construct_t,
    __args_5: tuple_vector_const_Type_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_0906 {
    __hash_node_0906::ctor_cfb4(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_df7b(
    __location: *mut __hash_node_9506,
    __args: usize,
    __args_3: allocator_13de,
    __args_4: pair_usize_usize,
) -> *mut __hash_node_9506 {
    __hash_node_9506::ctor_8801(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_7130(
    __location: *mut __hash_node_30c1,
    __args: usize,
    __args_3: allocator_9344,
    __args_4: pair_Callable_ptr_usize,
) -> *mut __hash_node_30c1 {
    __hash_node_30c1::ctor_ffc9(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_10df(
    __location: *mut __hash_node_string_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_string_void_ptr,
    __args_4: *const string,
) -> *mut __hash_node_string_void_ptr {
    __hash_node_string_void_ptr::ctor_3b70(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_e6ee(
    __location: *mut __hash_node_Block_ptr_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_Block_ptr_void_ptr,
    __args_4: *mut Block,
) -> *mut __hash_node_Block_ptr_void_ptr {
    __hash_node_Block_ptr_void_ptr::ctor_f1ea(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_8c64(
    __location: *mut __hash_node_BuiltinPointerType_void_ptr,
    __args: usize,
    __args_3: allocator_9202,
    __args_4: *mut BuiltinPointerType,
) -> *mut __hash_node_BuiltinPointerType_void_ptr {
    __hash_node_BuiltinPointerType_void_ptr::ctor_1585(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_d3a5(
    __location: *mut __hash_node_UnionType_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_UnionType_void_ptr,
    __args_4: *mut UnionType,
) -> *mut __hash_node_UnionType_void_ptr {
    __hash_node_UnionType_void_ptr::ctor_3945(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b5bf(
    __location: *mut __list_node_Block_void_ptr,
    __args: *mut __list_node_base_Block_void_ptr,
    __args_3: *mut __list_node_base_Block_void_ptr,
) -> *mut __list_node_Block_void_ptr {
    rt::new_at(__location, __list_node_Block_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_bad8(
    __location: *mut __tree_node_const_Item_ptr_void_ptr,
    __args: allocator_299f,
    __args_3: *const Item,
) -> *mut __tree_node_const_Item_ptr_void_ptr {
    __tree_node_const_Item_ptr_void_ptr::ctor_19ef(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2f9d(
    __location: *mut __tree_node_const_Type_ptr_void_ptr,
    __args: allocator_cbad,
    __args_3: *const Type,
) -> *mut __tree_node_const_Type_ptr_void_ptr {
    __tree_node_const_Type_ptr_void_ptr::ctor_093e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_4eef(
    __location: *mut __tree_node_const_Type_ptr_void_ptr,
    __args: allocator_cbad,
    __args_3: *const Type,
) -> *mut __tree_node_const_Type_ptr_void_ptr {
    __tree_node_const_Type_ptr_void_ptr::ctor_9236(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8776(
    __location: *mut __tree_node___value_type_fn_Symbol_void_ptr,
    __args: allocator_574c,
    __args_3: piecewise_construct_t,
    __args_4: tuple_fn_ref,
    __args_5: tuple,
) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
    __tree_node___value_type_fn_Symbol_void_ptr::ctor_8f42(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_1a58(
    __location: *mut __tree_node_626b,
    __args: allocator_143e,
    __args_3: piecewise_construct_t,
    __args_4: tuple_ExternMacro_ptr_ref,
    __args_5: tuple,
) -> *mut __tree_node_626b {
    __tree_node_626b::ctor_ddf5(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_4fb2(
    __location: *mut __tree_node_f607,
    __args: allocator_59ae,
    __args_3: *mut pair_i32_unique_ptr_InstanceTypeTree,
) -> *mut __tree_node_f607 {
    __tree_node_f607::ctor_8656(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f409(
    __location: *mut __tree_node_dac4,
    __args: allocator_4721,
    __args_3: *const string,
    __args_4: *mut *const JsonObject,
) -> *mut __tree_node_dac4 {
    __tree_node_dac4::ctor_7e27(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_9775(
    __location: *mut __tree_node_dac4,
    __args: allocator_4721,
    __args_3: *mut string,
    __args_4: *mut *const JsonObject,
) -> *mut __tree_node_dac4 {
    __tree_node_dac4::ctor_ff4c(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_d804(
    __location: *mut __tree_node_e233,
    __args: allocator_c36b,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_e233 {
    __tree_node_e233::ctor_adbe(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_2a37(
    __location: *mut __tree_node_9539,
    __args: allocator_9528,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_9539 {
    __tree_node_9539::ctor_85e1(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_92aa(
    __location: *mut __tree_node_e12c,
    __args: allocator_200e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_e12c {
    __tree_node_e12c::ctor_1c48(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_abc9(
    __location: *mut __tree_node_ef39,
    __args: allocator_9929,
    __args_3: *mut pair_const_string_ab2a,
) -> *mut __tree_node_ef39 {
    __tree_node_ef39::ctor_c565(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f7a9(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *const pair_const_string_string,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_f8c0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f25a(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_c5d9(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_9454(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_d4f9(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_cd1b(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *mut pair_const_string_string,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_61af(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_1855(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *mut string,
    __args_4: *const string,
) -> *mut __tree_node_7f6d {
    __tree_node_7f6d::ctor_96d4(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_6f19(
    __location: *mut __tree_node_0a9b,
    __args: allocator_8968,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_0a9b {
    __tree_node_0a9b::ctor_1272(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_8d8a(
    __location: *mut __tree_node_2ade,
    __args: allocator_28b7,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_2ade {
    __tree_node_2ade::ctor_d490(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_f7fa(
    __location: *mut __tree_node_5506,
    __args: allocator_eb67,
    __args_3: *const string,
    __args_4: *mut *mut BitFieldStructDeclaration,
) -> *mut __tree_node_5506 {
    __tree_node_5506::ctor_ba4c(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_569d(
    __location: *mut __tree_node_5506,
    __args: allocator_eb67,
    __args_3: *mut string,
    __args_4: *mut *mut BitFieldStructDeclaration,
) -> *mut __tree_node_5506 {
    __tree_node_5506::ctor_72cc(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_999d(
    __location: *mut __tree_node_c194,
    __args: allocator_f9d7,
    __args_3: *mut pair_const_string_LocalValue,
) -> *mut __tree_node_c194 {
    __tree_node_c194::ctor_10d7(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_145e(
    __location: *mut __tree_node_0463,
    __args: allocator_3112,
    __args_3: *mut string,
    __args_4: *mut SourceId,
) -> *mut __tree_node_0463 {
    __tree_node_0463::ctor_1e86(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_f22d(
    __location: *mut __tree_node_6fc0,
    __args: allocator_4b7e,
    __args_3: *const string,
    __args_4: *mut SourcePosition,
) -> *mut __tree_node_6fc0 {
    __tree_node_6fc0::ctor_f8ae(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_ac38(
    __location: *mut __tree_node_a8af,
    __args: allocator_e28e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_a8af {
    __tree_node_a8af::ctor_b97d(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_cb05(
    __location: *mut __tree_node_d861,
    __args: allocator_b8d9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_d861 {
    __tree_node_d861::ctor_d66f(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_1312(
    __location: *mut __tree_node_c7d7,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_c7d7 {
    __tree_node_c7d7::ctor_b171(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_55a4(
    __location: *mut __tree_node_c7d7,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_c7d7 {
    __tree_node_c7d7::ctor_99c3(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_d43c(
    __location: *mut __tree_node_c7d7,
    __args: allocator_4e6e,
    __args_3: *mut pair_string_JsonValue,
) -> *mut __tree_node_c7d7 {
    __tree_node_c7d7::ctor_2c56(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_110e(
    __location: *mut __tree_node_087f,
    __args: allocator_fda3,
    __args_3: *mut pair_e64d,
) -> *mut __tree_node_087f {
    __tree_node_087f::ctor_71d1(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f6e7(
    __location: *mut __tree_node_154f,
    __args: allocator_cbf4,
    __args_3: *mut pair_DefinitionLocation_string,
) -> *mut __tree_node_154f {
    __tree_node_154f::ctor_399b(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_9fa7(
    __location: *mut __tree_node_ebfa,
    __args: allocator_293a,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_ebfa {
    __tree_node_ebfa::ctor_71ef(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_b574(
    __location: *mut __tree_node_db3d,
    __args: allocator_5e07,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_db3d {
    __tree_node_db3d::ctor_b59b(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_ac43(
    __location: *mut __tree_node_81d5,
    __args: allocator_d43d,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_81d5 {
    __tree_node_81d5::ctor_bb03(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_6416(
    __location: *mut __tree_node_327a,
    __args: allocator_4da8,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_327a {
    __tree_node_327a::ctor_200f(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_077a(
    __location: *mut __tree_node_4225,
    __args: allocator_3a15,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_4225 {
    __tree_node_4225::ctor_599e(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_ee21(
    __location: *mut __tree_node_c5c5,
    __args: allocator_6006,
    __args_3: pair_TorqueMacro_ptr_SourceId,
) -> *mut __tree_node_c5c5 {
    __tree_node_c5c5::ctor_97aa(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3db5(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator___tree_node_string_void_ptr,
    __args_3: *const string,
) -> *mut __tree_node_string_void_ptr {
    __tree_node_string_void_ptr::ctor_e0a2(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_841a(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator___tree_node_string_void_ptr,
    __args_3: *mut string,
) -> *mut __tree_node_string_void_ptr {
    __tree_node_string_void_ptr::ctor_76ab(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_bb0f(
    __location: *mut __tree_node_CppInclude_void_ptr,
    __args: allocator___tree_node_CppInclude_void_ptr,
    __args_3: *mut CppInclude,
) -> *mut __tree_node_CppInclude_void_ptr {
    __tree_node_CppInclude_void_ptr::ctor_f385(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_2bc0(
    __location: *mut __tree_node_SourceId_void_ptr,
    __args: allocator___tree_node_SourceId_void_ptr,
    __args_3: SourceId,
) -> *mut __tree_node_SourceId_void_ptr {
    __tree_node_SourceId_void_ptr::ctor_577e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_39a3(
    __location: *mut __tree_node_SourceId_void_ptr,
    __args: allocator___tree_node_SourceId_void_ptr,
    __args_3: SourceId,
) -> *mut __tree_node_SourceId_void_ptr {
    __tree_node_SourceId_void_ptr::ctor_9c54(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_function_fn_c4c5(
    __location: *mut __Cr_function_fn_c4f1c,
    __args: *const __Cr_function_fn_c4f1c,
) -> *mut __Cr_function_fn_c4f1c {
    rt::new_at(__location, __Cr_function_fn_c4f1c::__Cr_new_function_fn_ref_842cc(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_ec36(
    __location: *mut __Cr_function_fn_c4f1c,
    __args: *mut __Cr_function_fn_c4f1c,
) -> *mut __Cr_function_fn_c4f1c {
    rt::new_at(__location, __Cr_function_fn_c4f1c::__Cr_new_function_fn_ref_dcadf(__args))
}

#[inline]
pub unsafe fn construct_at_bd31(__location: *mut optional_const_Type_ptr) -> *mut optional_const_Type_ptr {
    rt::new_at(__location, optional_const_Type_ptr::new())
}

#[inline]
pub unsafe fn construct_at_7af3(
    __location: *mut optional_const_Type_ptr,
    __args: optional_const_Type_ptr,
) -> *mut optional_const_Type_ptr {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9810(
    __location: *mut pair_const_fn_Symbol,
    __args: piecewise_construct_t,
    __args_3: tuple_fn_ref,
    __args_4: tuple,
) -> *mut pair_const_fn_Symbol {
    rt::new_at(__location, pair_const_fn_Symbol::new_fn_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_6881(
    __location: *mut pair_const_i32_0c2c,
    __args: *mut pair_i32_unique_ptr_InstanceTypeTree,
) -> *mut pair_const_i32_0c2c {
    rt::new_at(__location, pair_const_i32_0c2c::new_i32_5174(__args))
}

#[inline]
pub unsafe fn construct_at_047c(
    __location: *mut pair_61bd,
    __args: piecewise_construct_t,
    __args_3: tuple_pair_usize_Symbol_ptr_ref,
    __args_4: tuple,
) -> *mut pair_61bd {
    pair_61bd::ctor_pair_usize_Symbol_ptr_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_7474(
    __location: *mut pair_const_string_bool,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_bool {
    pair_const_string_bool::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_6e5f(
    __location: *mut pair_const_string_8989,
    __args: *const string,
    __args_3: *mut *const JsonObject,
) -> *mut pair_const_string_8989 {
    pair_const_string_8989::ctor_string_ref_30fd(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_31ef(
    __location: *mut pair_const_string_8989,
    __args: *mut string,
    __args_3: *mut *const JsonObject,
) -> *mut pair_const_string_8989 {
    pair_const_string_8989::ctor_string_ref_73af(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_7bcf(
    __location: *mut pair_const_string_61c3,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_61c3 {
    pair_const_string_61c3::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_c3be(
    __location: *mut pair_const_string_const_ClassType_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_const_ClassType_ptr {
    pair_const_string_const_ClassType_ptr::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_51ad(
    __location: *mut pair_const_string_2a2a,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_2a2a {
    pair_const_string_2a2a::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_e6e2(
    __location: *mut pair_const_string_5287,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_5287 {
    pair_const_string_5287::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_772f(
    __location: *mut pair_const_string_0af9,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_0af9 {
    pair_const_string_0af9::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_a715(
    __location: *mut pair_const_string_ab2a,
    __args: *mut pair_const_string_ab2a,
) -> *mut pair_const_string_ab2a {
    pair_const_string_ab2a::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b85f(
    __location: *mut pair_const_string_string,
    __args: *const pair_const_string_string,
) -> *mut pair_const_string_string {
    pair_const_string_string::__Cr_ctor_pair_const_string_string_ref_1e429(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b8ad(
    __location: *mut pair_const_string_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_string {
    pair_const_string_string::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_83de5(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f5b4(
    __location: *mut pair_const_string_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_string {
    pair_const_string_string::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_90e46(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_e0c6(
    __location: *mut pair_const_string_string,
    __args: *mut pair_const_string_string,
) -> *mut pair_const_string_string {
    pair_const_string_string::__Cr_ctor_pair_const_string_string_ref_4f9d5(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_8709(
    __location: *mut pair_const_string_string,
    __args: *mut string,
    __args_3: *const string,
) -> *mut pair_const_string_string {
    pair_const_string_string::__Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_7bc95(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8fc8(
    __location: *mut pair_const_string_7ce9,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_7ce9 {
    pair_const_string_7ce9::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_e630(
    __location: *mut pair_const_string_b4f6,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_b4f6 {
    pair_const_string_b4f6::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_6ecb(
    __location: *mut pair_const_string_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_usize {
    pair_const_string_usize::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_f95f8(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_d18d(
    __location: *mut pair_const_string_3e97,
    __args: *const string,
    __args_3: *mut *mut BitFieldStructDeclaration,
) -> *mut pair_const_string_3e97 {
    pair_const_string_3e97::ctor_string_ref_251e(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_53b4(
    __location: *mut pair_const_string_3e97,
    __args: *mut string,
    __args_3: *mut *mut BitFieldStructDeclaration,
) -> *mut pair_const_string_3e97 {
    pair_const_string_3e97::ctor_string_ref_df46(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_8bb7(
    __location: *mut pair_const_string_LocalValue,
    __args: *mut pair_const_string_LocalValue,
) -> *mut pair_const_string_LocalValue {
    pair_const_string_LocalValue::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_954f(
    __location: *mut pair_const_string_SourceId,
    __args: *mut string,
    __args_3: *mut SourceId,
) -> *mut pair_const_string_SourceId {
    pair_const_string_SourceId::ctor_string_ref_SourceId_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_975a(
    __location: *mut pair_const_string_SourcePosition,
    __args: *const string,
    __args_3: *mut SourcePosition,
) -> *mut pair_const_string_SourcePosition {
    pair_const_string_SourcePosition::ctor_string_ref_SourcePosition_0(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f666(
    __location: *mut pair_const_string_Symbol,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_Symbol {
    pair_const_string_Symbol::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_0bf8(
    __location: *mut pair_const_string_VisitResult,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_VisitResult {
    pair_const_string_VisitResult::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_7c55(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_JsonValue {
    pair_const_string_JsonValue::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_be8e2(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_918e(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_JsonValue {
    pair_const_string_JsonValue::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_7b13a(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_eb48(
    __location: *mut pair_const_string_JsonValue,
    __args: *mut pair_string_JsonValue,
) -> *mut pair_const_string_JsonValue {
    pair_const_string_JsonValue::ctor_string_JsonValue_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a1f5(
    __location: *mut pair_b889,
    __args: piecewise_construct_t,
    __args_3: tuple_vector_const_Type_ptr_ref,
    __args_4: tuple,
) -> *mut pair_b889 {
    pair_b889::ctor_vector_const_Type_ptr_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_1deb(
    __location: *mut pair_f69b,
    __args: piecewise_construct_t,
    __args_3: tuple_vector_const_Type_ptr_ref,
    __args_4: tuple,
) -> *mut pair_f69b {
    pair_f69b::ctor_vector_const_Type_ptr_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_7146(
    __location: *mut pair_const_usize_usize,
    __args: pair_usize_usize,
) -> *mut pair_const_usize_usize {
    rt::new_at(__location, pair_const_usize_usize::new_usize_usize_0(__args))
}

#[inline]
pub unsafe fn construct_at_61a0(
    __location: *mut pair_0c4a,
    __args: piecewise_construct_t,
    __args_3: tuple_ClassType_ptr_ref,
    __args_4: tuple,
) -> *mut pair_0c4a {
    rt::new_at(__location, pair_0c4a::new_ClassType_ptr_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_1a89(
    __location: *mut __Cr_pair_const_Declarable_ptr_usize_3b261,
    __args: __Cr_pair_const_Declarable_ptr_usize_df493,
) -> *mut __Cr_pair_const_Declarable_ptr_usize_3b261 {
    rt::new_at(__location, __Cr_pair_const_Declarable_ptr_usize_3b261::new_const_Declarable_ptr_usize_0(__args))
}

#[inline]
pub unsafe fn construct_at_f787(
    __location: *mut pair_const_DefinitionLocation_string,
    __args: *mut pair_DefinitionLocation_string,
) -> *mut pair_const_DefinitionLocation_string {
    pair_const_DefinitionLocation_string::ctor_DefinitionLocation_string_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_87c3(
    __location: *mut pair_a1ab,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_Expression_ptr_ref_1ab56,
    __args_4: tuple,
) -> *mut pair_a1ab {
    rt::new_at(
        __location,
        pair_a1ab::__Cr_new_Expression_ptr_ref_piecewise_construct_t_tuple_Expression_ptr_ref__baf5f(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_6e5b(
    __location: *mut pair_a1ab,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_Expression_ptr_ref_be346,
    __args_4: tuple,
) -> *mut pair_a1ab {
    rt::new_at(
        __location,
        pair_a1ab::__Cr_new_Expression_ptr_ref_piecewise_construct_t_tuple_Expression_ptr_ref__c62d1(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_9e67(
    __location: *mut pair_const_ExternMacro_ptr_string,
    __args: piecewise_construct_t,
    __args_3: tuple_ExternMacro_ptr_ref,
    __args_4: tuple,
) -> *mut pair_const_ExternMacro_ptr_string {
    pair_const_ExternMacro_ptr_string::ctor_ExternMacro_ptr_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_8455(
    __location: *mut __Cr_pair_const_Field_ptr_usize_6cb85,
    __args: __Cr_pair_const_Field_ptr_usize_5a304,
) -> *mut __Cr_pair_const_Field_ptr_usize_6cb85 {
    rt::new_at(__location, __Cr_pair_const_Field_ptr_usize_6cb85::new_const_Field_ptr_usize_0(__args))
}

#[inline]
pub unsafe fn construct_at_9591(
    __location: *mut pair_const_SourceId_set_SourceId,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_set_SourceId {
    pair_const_SourceId_set_SourceId::ctor_SourceId_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_c870(
    __location: *mut pair_const_SourceId_10c5,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_10c5 {
    rt::new_at(__location, pair_const_SourceId_10c5::new_SourceId_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_28aa(
    __location: *mut pair_const_SourceId_0463,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_0463 {
    rt::new_at(__location, pair_const_SourceId_0463::new_SourceId_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_8d8b(
    __location: *mut pair_const_SourceId_PerFileStreams,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_PerFileStreams {
    pair_const_SourceId_PerFileStreams::ctor_SourceId_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b27e(
    __location: *mut pair_const_SourceId_4ea1,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_4ea1 {
    pair_const_SourceId_4ea1::ctor_SourceId_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_1292(
    __location: *mut __Cr_pair_const_Value_ptr_usize_c6b82,
    __args: __Cr_pair_const_Value_ptr_usize_4884e,
) -> *mut __Cr_pair_const_Value_ptr_usize_c6b82 {
    rt::new_at(__location, __Cr_pair_const_Value_ptr_usize_c6b82::new_const_Value_ptr_usize_0(__args))
}

#[inline]
pub unsafe fn construct_at_pair_i32_i32_c351(__location: *mut pair_i32_i32, __args: pair_i32_i32) -> *mut pair_i32_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_dca6(
    __location: *mut pair_string_string,
    __args: *const pair_string_string,
) -> *mut pair_string_string {
    pair_string_string::__Cr_ctor_pair_string_string_ref_9bff2(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_070e(
    __location: *mut pair_string_string,
    __args: *mut pair_string_string,
) -> *mut pair_string_string {
    pair_string_string::__Cr_ctor_pair_string_string_ref_10cf6(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_71e7(
    __location: *mut pair_string_JsonValue,
    __args: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    pair_string_JsonValue::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_25bc(__location: *mut pair_4759, __args: *mut pair_e64d) -> *mut pair_4759 {
    rt::new_at(__location, pair_4759::new_7c9f(__args))
}

#[inline]
pub unsafe fn construct_at_c5f3(
    __location: *mut pair_const_Callable_ptr_usize,
    __args: pair_Callable_ptr_usize,
) -> *mut pair_const_Callable_ptr_usize {
    rt::new_at(__location, pair_const_Callable_ptr_usize::new_Callable_ptr_usize_0(__args))
}

#[inline]
pub unsafe fn construct_at_e0f1(
    __location: *mut pair_GenericCallable_ptr_string,
    __args: *const pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    pair_GenericCallable_ptr_string::__Cr_ctor_pair_GenericCallable_ptr_string_ref_582c0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b876(
    __location: *mut pair_GenericCallable_ptr_string,
    __args: *mut pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    pair_GenericCallable_ptr_string::__Cr_ctor_pair_GenericCallable_ptr_string_ref_11a3e(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_16d7(
    __location: *mut pair_SourcePosition_SourcePosition,
    __args: *mut SourcePosition,
    __args_3: *mut SourcePosition,
) -> *mut pair_SourcePosition_SourcePosition {
    rt::new_at(__location, pair_SourcePosition_SourcePosition::new_f021(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_7ffb(
    __location: *mut pair_TorqueMacro_ptr_SourceId,
    __args: pair_TorqueMacro_ptr_SourceId,
) -> *mut pair_TorqueMacro_ptr_SourceId {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_string_ptr_8319(__location: *mut *mut string, __args: *mut string) -> *mut *mut string {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_string_ptr_529f(__location: *mut *mut string, __args: *mut string) -> *mut *mut string {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn __Cr_construct_at_string_string_ref_string_ptr_string_ptr_string_ref_35_d53eb(
    __location: *mut string,
    __args: *const string,
) -> *mut string {
    string::__Cr_ctor_string_ref_366d5(__location, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_string_string_ref_string_ptr_string_ptr_string_ref_35_802d5(
    __location: *mut string,
    __args: *mut string,
) -> *mut string {
    string::__Cr_ctor_string_ref_366d5(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_ptr(__location: *mut string) -> *mut string {
    string::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_string_ptr(__location: *mut string, __args: *mut string) -> *mut string {
    string::__Cr_ctor_string_ref_c350e(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_view_string_ptr(__location: *mut string, __args: string_view) -> *mut string {
    string::ctor_string_view_0(__location, __args, rt::zeroed!(allocator_i8));
    __location
}

#[inline]
pub unsafe fn construct_at_f426(
    __location: *mut unique_ptr_InstanceTypeTree,
    __args: *mut unique_ptr_InstanceTypeTree,
) -> *mut unique_ptr_InstanceTypeTree {
    rt::new_at(__location, unique_ptr_InstanceTypeTree::new(__args))
}

#[inline]
pub unsafe fn construct_at_65bc(
    __location: *mut unique_ptr_AggregateType,
    __args: *mut unique_ptr_AggregateType,
) -> *mut unique_ptr_AggregateType {
    rt::new_at(__location, unique_ptr_AggregateType::new(__args))
}

#[inline]
pub unsafe fn construct_at_ce6b(
    __location: *mut unique_ptr_AstNode,
    __args: *mut unique_ptr_AstNode,
) -> *mut unique_ptr_AstNode {
    rt::new_at(__location, unique_ptr_AstNode::new(__args))
}

#[inline]
pub unsafe fn construct_at_dca2(
    __location: *mut unique_ptr_Binding_LocalLabel,
    __args: *mut unique_ptr_Binding_LocalLabel,
) -> *mut unique_ptr_Binding_LocalLabel {
    rt::new_at(__location, unique_ptr_Binding_LocalLabel::new(__args))
}

#[inline]
pub unsafe fn construct_at_7d13(
    __location: *mut unique_ptr_Binding_LocalValue,
    __args: *mut unique_ptr_Binding_LocalValue,
) -> *mut unique_ptr_Binding_LocalValue {
    rt::new_at(__location, unique_ptr_Binding_LocalValue::new(__args))
}

#[inline]
pub unsafe fn construct_at_84b1(
    __location: *mut unique_ptr_BitFieldStructType,
    __args: *mut unique_ptr_BitFieldStructType,
) -> *mut unique_ptr_BitFieldStructType {
    rt::new_at(__location, unique_ptr_BitFieldStructType::new(__args))
}

#[inline]
pub unsafe fn construct_at_acbe(
    __location: *mut unique_ptr_Declarable,
    __args: *mut unique_ptr_Declarable,
) -> *mut unique_ptr_Declarable {
    rt::new_at(__location, unique_ptr_Declarable::new(__args))
}

#[inline]
pub unsafe fn construct_at_3197(
    __location: *mut unique_ptr_Namespace,
    __args: *mut unique_ptr_Namespace,
) -> *mut unique_ptr_Namespace {
    rt::new_at(__location, unique_ptr_Namespace::new(__args))
}

#[inline]
pub unsafe fn construct_at_unique_ptr_Rule_d59f(
    __location: *mut unique_ptr_Rule,
    __args: *mut unique_ptr_Rule,
) -> *mut unique_ptr_Rule {
    rt::new_at(__location, unique_ptr_Rule::new(__args))
}

#[inline]
pub unsafe fn construct_at_943f(
    __location: *mut unique_ptr_Symbol,
    __args: *mut unique_ptr_Symbol,
) -> *mut unique_ptr_Symbol {
    rt::new_at(__location, unique_ptr_Symbol::new(__args))
}

#[inline]
pub unsafe fn construct_at_unique_ptr_Type_734f(
    __location: *mut unique_ptr_Type,
    __args: *mut unique_ptr_Type,
) -> *mut unique_ptr_Type {
    rt::new_at(__location, unique_ptr_Type::new(__args))
}

#[inline]
pub unsafe fn construct_at_8899(
    __location: *mut vector_const_Type_ptr,
    __args: *mut vector_const_Type_ptr,
) -> *mut vector_const_Type_ptr {
    vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2cfb(
    __location: *mut vector_const_Type_ptr,
    __args: *mut vector_const_Type_ptr,
) -> *mut vector_const_Type_ptr {
    rt::new_at(__location, vector_const_Type_ptr::new_vector_const_Type_ptr_ref(__args))
}

#[inline]
pub unsafe fn construct_at_vector_string_9c99(
    __location: *mut vector_string,
    __args: *mut vector_string,
) -> *mut vector_string {
    rt::new_at(__location, vector_string::__Cr_new_vector_string_ref_06d32(__args))
}

#[inline]
pub unsafe fn construct_at_4eda(
    __location: *mut vector_Declaration_ptr,
    __args: *mut vector_Declaration_ptr,
) -> *mut vector_Declaration_ptr {
    rt::new_at(__location, vector_Declaration_ptr::new_vector_Declaration_ptr_ref(__args))
}

#[inline]
pub unsafe fn construct_at_b06c(
    __location: *mut vector_TypeConstraint,
    __args: *mut vector_TypeConstraint,
) -> *mut vector_TypeConstraint {
    rt::new_at(__location, vector_TypeConstraint::new_vector_TypeConstraint_ref(__args))
}

#[inline]
pub unsafe fn construct_at_e957(
    __location: *mut vector_TypeExpression_ptr,
    __args: *mut vector_TypeExpression_ptr,
) -> *mut vector_TypeExpression_ptr {
    rt::new_at(__location, vector_TypeExpression_ptr::new_vector_TypeExpression_ptr_ref(__args))
}

#[inline]
pub unsafe fn construct_at_usize_usize_ref_usize_ptr(__location: *mut usize, __args: usize) -> *mut usize {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Annotation_8e9d(__location: *mut Annotation, __args: *mut Annotation) -> *mut Annotation {
    Annotation::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_0b68(
    __location: *mut AnnotationParameter,
    __args: *mut AnnotationParameter,
) -> *mut AnnotationParameter {
    AnnotationParameter::torque_ctor_AnnotationParameter_ref_89cdd(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_4bfc(
    __location: *mut *mut Binding_LocalLabel,
    __args: *mut Binding_LocalLabel,
) -> *mut *mut Binding_LocalLabel {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_d4a7(
    __location: *mut *mut Binding_LocalLabel,
    __args: *mut Binding_LocalLabel,
) -> *mut *mut Binding_LocalLabel {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_6e3c(
    __location: *mut Binding_LocalLabel,
    __args: *mut BindingsManager_LocalLabel,
    __args_3: *const i8,
    __args_4: *mut LocalLabel,
) -> *mut Binding_LocalLabel {
    rt::temp!(t_2, string);
    Binding_LocalLabel::ctor_LocalLabel(
        __location,
        __args,
        {
            string::ctor_0(t_2.p(), __args_3, rt::zeroed!(allocator_i8));
            t_2.live()
        },
        __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_e2a5(
    __location: *mut *mut Binding_LocalValue,
    __args: *mut Binding_LocalValue,
) -> *mut *mut Binding_LocalValue {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_BitField_de89(__location: *mut BitField, __args: *const BitField) -> *mut BitField {
    BitField::torque_ctor_BitField_ref_107a4(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_BitField_BitField_BitField_ptr(
    __location: *mut BitField,
    __args: *mut BitField,
) -> *mut BitField {
    BitField::torque_ctor_BitField_ref_aa5a1(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_bbac(
    __location: *mut BitFieldDeclaration,
    __args: *mut BitFieldDeclaration,
) -> *mut BitFieldDeclaration {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Block_ptr_ptr_808e(
    __location: *mut *mut *mut Block,
    __args: *mut *mut Block,
) -> *mut *mut *mut Block {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Block_ptr_ptr_a337(
    __location: *mut *mut *mut Block,
    __args: *mut *mut Block,
) -> *mut *mut *mut Block {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Block_ptr_2463(__location: *mut *mut Block, __args: *mut Block) -> *mut *mut Block {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Block_ptr_f8c4(__location: *mut *mut Block, __args: *mut Block) -> *mut *mut Block {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Block_9cb1(
    __location: *mut Block,
    __args: *mut ControlFlowGraph,
    __args_3: usize,
    __args_4: *mut optional_Stack_const_Type_ptr,
    __args_5: *mut bool,
) -> *mut Block {
    rt::temp!(t_2, optional_Stack_const_Type_ptr);
    Block::ctor(
        __location,
        __args,
        __args_3,
        {
            optional_Stack_const_Type_ptr::ctor(t_2.p(), __args_4);
            t_2.live()
        },
        *__args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_Builtin_ptr_9d5c(__location: *mut *mut Builtin, __args: *mut Builtin) -> *mut *mut Builtin {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_4cc1(
    __location: *mut BuiltinPointerType,
    __args: *mut BuiltinPointerType,
) -> *mut BuiltinPointerType {
    BuiltinPointerType::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_CfgAssembler_cacf(
    __location: *mut CfgAssembler,
    __args: *mut CfgAssembler,
) -> *mut CfgAssembler {
    CfgAssembler::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_dbc1(
    __location: *mut ClassFieldExpression,
    __args: *const ClassFieldExpression,
) -> *mut ClassFieldExpression {
    ClassFieldExpression::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_69cc(
    __location: *mut ClassFieldExpression,
    __args: *mut ClassFieldExpression,
) -> *mut ClassFieldExpression {
    rt::new_at(__location, ClassFieldExpression::new(__args))
}

#[inline]
pub unsafe fn construct_at_8ac9(
    __location: *mut ClassFieldIndexInfo,
    __args: ClassFieldIndexInfo,
) -> *mut ClassFieldIndexInfo {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_b8d4(
    __location: *mut ConditionalAnnotation,
    __args: *const ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    ConditionalAnnotation::torque_ctor_ConditionalAnnotation_ref_8a171(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_7ebc(
    __location: *mut ConditionalAnnotation,
    __args: *mut ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    ConditionalAnnotation::torque_ctor_ConditionalAnnotation_ref_7c107(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_CppInclude_1b49(__location: *mut CppInclude, __args: *mut CppInclude) -> *mut CppInclude {
    CppInclude::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Declarable_ptr_06bd(
    __location: *mut *mut Declarable,
    __args: *mut Declarable,
) -> *mut *mut Declarable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Declarable_ptr_a3b5(
    __location: *mut *mut Declarable,
    __args: *mut Declarable,
) -> *mut *mut Declarable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Declaration_ptr_9f88(
    __location: *mut *mut Declaration,
    __args: *mut Declaration,
) -> *mut *mut Declaration {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Declaration_ptr_a403(
    __location: *mut *mut Declaration,
    __args: *mut Declaration,
) -> *mut *mut Declaration {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Declaration_ptr_ab93(
    __location: *mut *mut Declaration,
    __args: *mut Declaration,
) -> *mut *mut Declaration {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_6fbf(__location: *mut DefinitionLocation) -> *mut DefinitionLocation {
    rt::new_at(__location, DefinitionLocation::new())
}

#[inline]
pub unsafe fn construct_at_87e8(
    __location: *mut DefinitionLocation,
    __args: *mut DefinitionLocation,
) -> *mut DefinitionLocation {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_EnumDescription_11f4(
    __location: *mut EnumDescription,
    __args: *mut EnumDescription,
) -> *mut EnumDescription {
    EnumDescription::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Entry_string_a40c(
    __location: *mut EnumDescription_Entry,
    __args: *mut string,
    __args_3: *mut string,
) -> *mut EnumDescription_Entry {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    EnumDescription_Entry::ctor_string(
        __location,
        {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
            t_2.live()
        },
        {
            string::__Cr_ctor_string_ref_366d5(t_3.p(), __args_3);
            t_3.live()
        },
    );
    __location
}

#[inline]
pub unsafe fn construct_at_Entry_Entry_Entry_ptr(
    __location: *mut EnumDescription_Entry,
    __args: *mut EnumDescription_Entry,
) -> *mut EnumDescription_Entry {
    EnumDescription_Entry::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_EnumEntry_c3d3(__location: *mut EnumEntry, __args: *mut EnumEntry) -> *mut EnumEntry {
    EnumEntry::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Expression_ptr_13d1(
    __location: *mut *mut Expression,
    __args: *mut ConditionalExpression,
) -> *mut *mut Expression {
    rt::new_at(__location, __args as *mut Expression)
}

#[inline]
pub unsafe fn construct_at_Expression_ptr_97e2(
    __location: *mut *mut Expression,
    __args: *mut Expression,
) -> *mut *mut Expression {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Field_Field_ref_Field_ptr(__location: *mut Field, __args: *const Field) -> *mut Field {
    Field::torque_ctor_Field_ref_d44ae(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Field_Field_Field_ptr(__location: *mut Field, __args: *mut Field) -> *mut Field {
    Field::torque_ctor_Field_ref_95370(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e488(
    __location: *mut *mut GenericCallable,
    __args: *mut GenericCallable,
) -> *mut *mut GenericCallable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_GenericParameter_0b41(
    __location: *mut GenericParameter,
    __args: *mut GenericParameter,
) -> *mut GenericParameter {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_GenericType_ptr_4b1c(
    __location: *mut *mut GenericType,
    __args: *mut GenericType,
) -> *mut *mut GenericType {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_3d7b(
    __location: *mut GlobalContext_KytheInlineMetadata,
    __args: *mut GlobalContext_KytheInlineMetadata,
) -> *mut GlobalContext_KytheInlineMetadata {
    GlobalContext_KytheInlineMetadata::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Identifier_ptr_4e7b(
    __location: *mut *mut Identifier,
    __args: *mut Identifier,
) -> *mut *mut Identifier {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Identifier_ptr_31d2(
    __location: *mut *mut Identifier,
    __args: *mut Identifier,
) -> *mut *mut Identifier {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_a7c1(
    __location: *mut ImplicitParameters,
    __args: *mut ImplicitParameters,
) -> *mut ImplicitParameters {
    rt::new_at(__location, ImplicitParameters::new(__args))
}

#[inline]
pub unsafe fn construct_at_Instruction_334f(
    __location: *mut Instruction,
    __args: *mut Instruction,
) -> *mut Instruction {
    rt::new_at(__location, Instruction::new(__args))
}

#[inline]
pub unsafe fn construct_at_Instruction_3ea4(
    __location: *mut Instruction,
    __args: *mut Instruction,
) -> *mut Instruction {
    rt::new_at(__location, Instruction::new(__args))
}

#[inline]
pub unsafe fn construct_at_Item_const_Item_Item_ptr(__location: *mut Item, __args: *const Item) -> *mut Item {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Item_Item_Item_ptr(__location: *mut Item, __args: *mut Item) -> *mut Item {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_LabelAndTypes_1285(
    __location: *mut LabelAndTypes,
    __args: *mut LabelAndTypes,
) -> *mut LabelAndTypes {
    rt::new_at(__location, LabelAndTypes::new(__args))
}

#[inline]
pub unsafe fn construct_at_LabelDeclaration_2388(
    __location: *mut LabelDeclaration,
    __args: *const LabelDeclaration,
) -> *mut LabelDeclaration {
    LabelDeclaration::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_LabelDeclaration_d364(
    __location: *mut LabelDeclaration,
    __args: *mut LabelDeclaration,
) -> *mut LabelDeclaration {
    rt::new_at(__location, LabelDeclaration::new(__args))
}

#[inline]
pub unsafe fn construct_at_ee18(
    __location: *mut LocationReference,
    __args: *const LocationReference,
) -> *mut LocationReference {
    LocationReference::torque_ctor_LocationReference_ref_27d21(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1301(
    __location: *mut LocationReference,
    __args: *mut LocationReference,
) -> *mut LocationReference {
    LocationReference::torque_ctor_LocationReference_ref_5a2c3(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Macro_ptr_fa30(__location: *mut *mut Macro, __args: *mut Macro) -> *mut *mut Macro {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_MatchedInput_559b(
    __location: *mut MatchedInput,
    __args: *mut MatchedInput,
) -> *mut MatchedInput {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Method_ptr_a245(__location: *mut *mut Method, __args: *mut Method) -> *mut *mut Method {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_99c2(
    __location: *mut NameAndExpression,
    __args: NameAndExpression,
) -> *mut NameAndExpression {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_cb9b(
    __location: *mut NameAndTypeExpression,
    __args: NameAndTypeExpression,
) -> *mut NameAndTypeExpression {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Namespace_ptr_f268(
    __location: *mut *mut Namespace,
    __args: *mut Namespace,
) -> *mut *mut Namespace {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ObjectSlotKind_c474(
    __location: *mut ObjectSlotKind,
    __args: ObjectSlotKind,
) -> *mut ObjectSlotKind {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_ParseResult_cd3f(
    __location: *mut ParseResult,
    __args: *mut ParseResult,
) -> *mut ParseResult {
    rt::new_at(__location, ParseResult::new(__args))
}

#[inline]
pub unsafe fn construct_at_889b(
    __location: *mut *mut RuntimeFunction,
    __args: *mut RuntimeFunction,
) -> *mut *mut RuntimeFunction {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Signature_ac55(__location: *mut Signature, __args: *const Signature) -> *mut Signature {
    Signature::torque_ctor_Signature_ref_a3ed6(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Signature_4c98(__location: *mut Signature, __args: *mut Signature) -> *mut Signature {
    Signature::torque_ctor_Signature_ref_a6f5d(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_SourceFileMap_efc2(
    __location: *mut SourceFileMap,
    __args: *mut SourceFileMap,
) -> *mut SourceFileMap {
    SourceFileMap::torque_ctor_SourceFileMap_ref_aadbc(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_SourceFileMap_5cba(
    __location: *mut SourceFileMap,
    __args: *mut SourceFileMap,
) -> *mut SourceFileMap {
    SourceFileMap::torque_ctor_SourceFileMap_ref_92e56(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_SourceId_06cf(__location: *mut SourceId, __args: SourceId) -> *mut SourceId {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SourceId_SourceId_SourceId_ptr(
    __location: *mut SourceId,
    __args: SourceId,
) -> *mut SourceId {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_SourcePosition_3163(
    __location: *mut SourcePosition,
    __args: *const SourcePosition,
) -> *mut SourcePosition {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_SourcePosition_5b38(
    __location: *mut SourcePosition,
    __args: *mut SourcePosition,
) -> *mut SourcePosition {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_f4e5(
    __location: *mut SpecializationKey_GenericType,
    __args: *const SpecializationKey_GenericType,
) -> *mut SpecializationKey_GenericType {
    SpecializationKey_GenericType::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_dad4(
    __location: *mut Stack_const_Type_ptr,
    __args: *const Stack_const_Type_ptr,
) -> *mut Stack_const_Type_ptr {
    Stack_const_Type_ptr::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_c616(
    __location: *mut Stack_const_Type_ptr,
    __args: *mut Stack_const_Type_ptr,
) -> *mut Stack_const_Type_ptr {
    Stack_const_Type_ptr::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_1afa(
    __location: *mut Stack_const_Type_ptr,
    __args: *mut Stack_const_Type_ptr,
) -> *mut Stack_const_Type_ptr {
    rt::new_at(__location, Stack_const_Type_ptr::new_Stack_const_Type_ptr_ref(__args))
}

#[inline]
pub unsafe fn construct_at_Stack_string_9bdc(
    __location: *mut Stack_string,
    __args: *mut Stack_string,
) -> *mut Stack_string {
    rt::new_at(__location, Stack_string::new_Stack_string_ref(__args))
}

#[inline]
pub unsafe fn construct_at_f680(
    __location: *mut Stack_DefinitionLocation,
    __args: *const Stack_DefinitionLocation,
) -> *mut Stack_DefinitionLocation {
    Stack_DefinitionLocation::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Statement_ptr_3019(
    __location: *mut *mut Statement,
    __args: *mut ExpressionStatement,
) -> *mut *mut Statement {
    rt::new_at(__location, __args as *mut Statement)
}

#[inline]
pub unsafe fn construct_at_Statement_ptr_340b(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_Statement_ptr_d9b7(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_9c21(
    __location: *mut StructFieldExpression,
    __args: *mut StructFieldExpression,
) -> *mut StructFieldExpression {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_Symbol_ptr_9fbf(__location: *mut *mut Symbol, __args: *mut Symbol) -> *mut *mut Symbol {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TorqueMessage_64a4(
    __location: *mut TorqueMessage,
    __args: *const TorqueMessage,
) -> *mut TorqueMessage {
    TorqueMessage::torque_ctor_TorqueMessage_ref_1fdcd(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TorqueMessage_4b4e(
    __location: *mut TorqueMessage,
    __args: *mut TorqueMessage,
) -> *mut TorqueMessage {
    TorqueMessage::torque_ctor_TorqueMessage_ref_1fdcd(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TorqueMessage_1356(
    __location: *mut TorqueMessage,
    __args: *mut TorqueMessage,
) -> *mut TorqueMessage {
    TorqueMessage::torque_ctor_TorqueMessage_ref_49033(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TryHandler_ptr_df89(
    __location: *mut *mut TryHandler,
    __args: *mut TryHandler,
) -> *mut *mut TryHandler {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TryHandler_ptr_d4c7(
    __location: *mut *mut TryHandler,
    __args: *mut TryHandler,
) -> *mut *mut TryHandler {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TypeAlias_ptr_4a7c(
    __location: *mut *mut TypeAlias,
    __args: *mut TypeAlias,
) -> *mut *mut TypeAlias {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TypeChecker_ad7c(
    __location: *mut TypeChecker,
    __args: *const TypeChecker,
) -> *mut TypeChecker {
    TypeChecker::torque_ctor_TypeChecker_ref_2256c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TypeChecker_f48f(
    __location: *mut TypeChecker,
    __args: *mut TypeChecker,
) -> *mut TypeChecker {
    TypeChecker::torque_ctor_TypeChecker_ref_2256c(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TypeChecker_66ea(
    __location: *mut TypeChecker,
    __args: *mut TypeChecker,
) -> *mut TypeChecker {
    TypeChecker::torque_ctor_TypeChecker_ref_e8a4b(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_TypeConstraint_ddae(
    __location: *mut TypeConstraint,
    __args: TypeConstraint,
) -> *mut TypeConstraint {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_fdd9(
    __location: *mut *mut TypeExpression,
    __args: *mut TypeExpression,
) -> *mut *mut TypeExpression {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_5bc4(
    __location: *mut *mut TypeExpression,
    __args: *mut TypeExpression,
) -> *mut *mut TypeExpression {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TypeswitchCase_167e(
    __location: *mut TypeswitchCase,
    __args: *mut TypeswitchCase,
) -> *mut TypeswitchCase {
    rt::new_at(__location, *__args)
}

#[inline]
pub unsafe fn construct_at_UnionType_7eaa(__location: *mut UnionType, __args: *mut UnionType) -> *mut UnionType {
    UnionType::torque_ctor_UnionType_ref_f2be1(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Value_ptr_5ebc(__location: *mut *mut Value, __args: *mut Value) -> *mut *mut Value {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_VisitResult_2530(
    __location: *mut VisitResult,
    __args: *const VisitResult,
) -> *mut VisitResult {
    VisitResult::torque_ctor_VisitResult_ref_dcf38(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_VisitResult_b1d0(
    __location: *mut VisitResult,
    __args: *mut VisitResult,
) -> *mut VisitResult {
    VisitResult::torque_ctor_VisitResult_ref_dcf38(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_VisitResult_f08f(
    __location: *mut VisitResult,
    __args: *mut VisitResult,
) -> *mut VisitResult {
    VisitResult::torque_ctor_VisitResult_ref_8bba7(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_Parameter_string_e7cf(
    __location: *mut Function_Parameter,
    __args: *mut string,
    __args_3: *mut string,
    __args_4: *mut string,
) -> *mut Function_Parameter {
    rt::temp!(t_2, string);
    rt::temp!(t_3, string);
    rt::temp!(t_4, string);
    Function_Parameter::ctor_string(
        __location,
        {
            string::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
            t_2.live()
        },
        {
            string::__Cr_ctor_string_ref_c350e(t_3.p(), __args_3);
            t_3.live()
        },
        {
            string::__Cr_ctor_string_ref_c350e(t_4.p(), __args_4);
            t_4.live()
        },
    );
    __location
}

#[inline]
pub unsafe fn construct_at_Parameter_73a4(
    __location: *mut Function_Parameter,
    __args: *mut Function_Parameter,
) -> *mut Function_Parameter {
    Function_Parameter::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_2b2b(
    __location: *mut IncludeGuardScope,
    __args: *mut File,
    __args_3: *mut string,
) -> *mut IncludeGuardScope {
    rt::temp!(t_2, string);
    IncludeGuardScope::ctor(__location, __args, {
        string::__Cr_ctor_string_ref_c350e(t_2.p(), __args_3);
        t_2.live()
    });
    __location
}

#[inline]
pub unsafe fn construct_at_7cec(
    __location: *mut TemplateParameter,
    __args: *const TemplateParameter,
) -> *mut TemplateParameter {
    TemplateParameter::ctor_TemplateParameter_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_JsonValue_a92f(__location: *mut JsonValue, __args: *mut JsonValue) -> *mut JsonValue {
    JsonValue::ctor_JsonValue_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn __construct_at_53eb(
    __location: *mut *const JsonObject,
    __args: *const JsonObject,
) -> *mut *const JsonObject {
    construct_at_c717(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_3f86(
    __location: *mut *const JsonObject,
    __args: *const JsonObject,
) -> *mut *const JsonObject {
    construct_at_a31a(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7b19(
    __location: *mut *const AggregateType,
    __args: *const AggregateType,
) -> *mut *const AggregateType {
    construct_at_0e89(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1b29(
    __location: *mut *const BuiltinPointerType,
    __args: *const BuiltinPointerType,
) -> *mut *const BuiltinPointerType {
    construct_at_9b90(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9287(__location: *mut *const Callable, __args: *mut Callable) -> *mut *const Callable {
    construct_at_7f62(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4917(
    __location: *mut *const ClassType,
    __args: *const ClassType,
) -> *mut *const ClassType {
    construct_at_f912(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f03c(
    __location: *mut *const ClassType,
    __args: *const ClassType,
) -> *mut *const ClassType {
    construct_at_c07c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_586d(
    __location: *mut *const ExternMacro,
    __args: *const ExternMacro,
) -> *mut *const ExternMacro {
    construct_at_2ce2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c196(
    __location: *mut *const ExternMacro,
    __args: *const ExternMacro,
) -> *mut *const ExternMacro {
    construct_at_97ac(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_Item_ptr_9cec(
    __location: *mut *const Item,
    __args: *const Item,
) -> *mut *const Item {
    construct_at_const_Item_ptr_4267(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_Item_ptr_aa3b(
    __location: *mut *const Item,
    __args: *const Item,
) -> *mut *const Item {
    construct_at_const_Item_ptr_fa53(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_Macro_ptr_6c7c(
    __location: *mut *const Macro,
    __args: *const Macro,
) -> *mut *const Macro {
    construct_at_const_Macro_ptr_bd66(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_Type_ptr_Type_ptr_ptr(__location: *mut *const Type) -> *mut *const Type {
    construct_at_const_Type_ptr_Type_ptr_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_const_Type_ptr_9236(
    __location: *mut *const Type,
    __args: *const Type,
) -> *mut *const Type {
    construct_at_const_Type_ptr_71e9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_Type_ptr_0926(
    __location: *mut *const Type,
    __args: *const Type,
) -> *mut *const Type {
    construct_at_const_Type_ptr_2d47(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_305c(
    __location: *mut __hash_node_const_ClassType_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_5322,
    __args_4: *const ClassType,
) -> *mut __hash_node_const_ClassType_ptr_void_ptr {
    construct_at_9920(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_99a8(
    __location: *mut __hash_node_const_Macro_ptr_void_ptr,
    __args: usize,
    __args_3: allocator_aeae,
    __args_4: *const Macro,
) -> *mut __hash_node_const_Macro_ptr_void_ptr {
    construct_at_1df3(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a23b(
    __location: *mut __hash_node_2dd3,
    __args: usize,
    __args_3: allocator_fa56,
    __args_4: piecewise_construct_t,
    __args_5: tuple_ClassType_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_2dd3 {
    construct_at_7e18(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1e5e(
    __location: *mut __hash_node_3120,
    __args: usize,
    __args_3: allocator_9ae8,
    __args_4: __Cr_pair_const_Declarable_ptr_usize_df493,
) -> *mut __hash_node_3120 {
    construct_at_d88e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_10e0(
    __location: *mut __hash_node_f7c6,
    __args: usize,
    __args_3: allocator_5d46,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_Expression_ptr_ref_1ab56,
    __args_6: tuple,
) -> *mut __hash_node_f7c6 {
    construct_at_926d(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_ed4a(
    __location: *mut __hash_node_f7c6,
    __args: usize,
    __args_3: allocator_5d46,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_Expression_ptr_ref_be346,
    __args_6: tuple,
) -> *mut __hash_node_f7c6 {
    construct_at_d308(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_80b8(
    __location: *mut __hash_node_0053,
    __args: usize,
    __args_3: allocator_4e65,
    __args_4: __Cr_pair_const_Field_ptr_usize_5a304,
) -> *mut __hash_node_0053 {
    construct_at_e46f(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b9cb(
    __location: *mut __hash_node_0f90,
    __args: usize,
    __args_3: allocator_a5f0,
    __args_4: __Cr_pair_const_Value_ptr_usize_4884e,
) -> *mut __hash_node_0f90 {
    construct_at_9905(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a2c0(
    __location: *mut __hash_node_0dda,
    __args: usize,
    __args_3: allocator_a10f,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_7c4f5,
    __args_6: tuple,
) -> *mut __hash_node_0dda {
    construct_at_3ab2(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_3507(
    __location: *mut __hash_node_8859,
    __args: usize,
    __args_3: allocator_617b,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_8859 {
    construct_at_c7ee(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_d757(
    __location: *mut __hash_node_8139,
    __args: usize,
    __args_3: allocator_e4eb,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_8139 {
    construct_at_d979(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_72a6(
    __location: *mut __hash_node_459f,
    __args: usize,
    __args_3: allocator_0e5e,
    __args_4: *const pair_const_string_string,
) -> *mut __hash_node_459f {
    construct_at_f5ee(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_e317(
    __location: *mut __hash_node_d4ca,
    __args: usize,
    __args_3: allocator_d05e,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_d4ca {
    construct_at_3fad(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_8e43(
    __location: *mut __hash_node_5ff8,
    __args: usize,
    __args_3: allocator_9476,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_5ff8 {
    construct_at_f3d8(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1754(
    __location: *mut __hash_node_57fd,
    __args: usize,
    __args_3: allocator_cab2,
    __args_4: piecewise_construct_t,
    __args_5: tuple_vector_const_Type_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_57fd {
    construct_at_804c(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_d9c1(
    __location: *mut __hash_node_0906,
    __args: usize,
    __args_3: allocator_4602,
    __args_4: piecewise_construct_t,
    __args_5: tuple_vector_const_Type_ptr_ref,
    __args_6: tuple,
) -> *mut __hash_node_0906 {
    construct_at_d588(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_ae3b(
    __location: *mut __hash_node_9506,
    __args: usize,
    __args_3: allocator_13de,
    __args_4: pair_usize_usize,
) -> *mut __hash_node_9506 {
    construct_at_df7b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_58c0(
    __location: *mut __hash_node_30c1,
    __args: usize,
    __args_3: allocator_9344,
    __args_4: pair_Callable_ptr_usize,
) -> *mut __hash_node_30c1 {
    construct_at_7130(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_096d(
    __location: *mut __hash_node_string_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_string_void_ptr,
    __args_4: *const string,
) -> *mut __hash_node_string_void_ptr {
    construct_at_10df(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_fe62(
    __location: *mut __hash_node_Block_ptr_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_Block_ptr_void_ptr,
    __args_4: *mut Block,
) -> *mut __hash_node_Block_ptr_void_ptr {
    construct_at_e6ee(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b1c7(
    __location: *mut __hash_node_BuiltinPointerType_void_ptr,
    __args: usize,
    __args_3: allocator_9202,
    __args_4: *mut BuiltinPointerType,
) -> *mut __hash_node_BuiltinPointerType_void_ptr {
    construct_at_8c64(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f0d1(
    __location: *mut __hash_node_UnionType_void_ptr,
    __args: usize,
    __args_3: allocator___hash_node_UnionType_void_ptr,
    __args_4: *mut UnionType,
) -> *mut __hash_node_UnionType_void_ptr {
    construct_at_d3a5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b30b(
    __location: *mut __list_node_Block_void_ptr,
    __args: *mut __list_node_base_Block_void_ptr,
    __args_3: *mut __list_node_base_Block_void_ptr,
) -> *mut __list_node_Block_void_ptr {
    construct_at_b5bf(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_da98(
    __location: *mut __tree_node_const_Item_ptr_void_ptr,
    __args: allocator_299f,
    __args_3: *const Item,
) -> *mut __tree_node_const_Item_ptr_void_ptr {
    construct_at_bad8(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9482(
    __location: *mut __tree_node_const_Type_ptr_void_ptr,
    __args: allocator_cbad,
    __args_3: *const Type,
) -> *mut __tree_node_const_Type_ptr_void_ptr {
    construct_at_2f9d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4d93(
    __location: *mut __tree_node_const_Type_ptr_void_ptr,
    __args: allocator_cbad,
    __args_3: *const Type,
) -> *mut __tree_node_const_Type_ptr_void_ptr {
    construct_at_4eef(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7dfd(
    __location: *mut __tree_node___value_type_fn_Symbol_void_ptr,
    __args: allocator_574c,
    __args_3: piecewise_construct_t,
    __args_4: tuple_fn_ref,
    __args_5: tuple,
) -> *mut __tree_node___value_type_fn_Symbol_void_ptr {
    construct_at_8776(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c798(
    __location: *mut __tree_node_626b,
    __args: allocator_143e,
    __args_3: piecewise_construct_t,
    __args_4: tuple_ExternMacro_ptr_ref,
    __args_5: tuple,
) -> *mut __tree_node_626b {
    construct_at_1a58(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_93be(
    __location: *mut __tree_node_f607,
    __args: allocator_59ae,
    __args_3: *mut pair_i32_unique_ptr_InstanceTypeTree,
) -> *mut __tree_node_f607 {
    construct_at_4fb2(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_33e3(
    __location: *mut __tree_node_dac4,
    __args: allocator_4721,
    __args_3: *const string,
    __args_4: *mut *const JsonObject,
) -> *mut __tree_node_dac4 {
    construct_at_f409(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_3729(
    __location: *mut __tree_node_dac4,
    __args: allocator_4721,
    __args_3: *mut string,
    __args_4: *mut *const JsonObject,
) -> *mut __tree_node_dac4 {
    construct_at_9775(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_121e(
    __location: *mut __tree_node_e233,
    __args: allocator_c36b,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_e233 {
    construct_at_d804(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_be97(
    __location: *mut __tree_node_9539,
    __args: allocator_9528,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_9539 {
    construct_at_2a37(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c9df(
    __location: *mut __tree_node_e12c,
    __args: allocator_200e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_e12c {
    construct_at_92aa(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_9101(
    __location: *mut __tree_node_ef39,
    __args: allocator_9929,
    __args_3: *mut pair_const_string_ab2a,
) -> *mut __tree_node_ef39 {
    construct_at_abc9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e0cf(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *const pair_const_string_string,
) -> *mut __tree_node_7f6d {
    construct_at_f7a9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9d58(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_7f6d {
    construct_at_f25a(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c2a4(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_7f6d {
    construct_at_9454(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_acb3(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *mut pair_const_string_string,
) -> *mut __tree_node_7f6d {
    construct_at_cd1b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_621c(
    __location: *mut __tree_node_7f6d,
    __args: allocator_3c13,
    __args_3: *mut string,
    __args_4: *const string,
) -> *mut __tree_node_7f6d {
    construct_at_1855(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1fd5(
    __location: *mut __tree_node_0a9b,
    __args: allocator_8968,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_0a9b {
    construct_at_6f19(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_95d3(
    __location: *mut __tree_node_2ade,
    __args: allocator_28b7,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_2ade {
    construct_at_8d8a(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_328c(
    __location: *mut __tree_node_5506,
    __args: allocator_eb67,
    __args_3: *const string,
    __args_4: *mut *mut BitFieldStructDeclaration,
) -> *mut __tree_node_5506 {
    construct_at_f7fa(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_8aaf(
    __location: *mut __tree_node_5506,
    __args: allocator_eb67,
    __args_3: *mut string,
    __args_4: *mut *mut BitFieldStructDeclaration,
) -> *mut __tree_node_5506 {
    construct_at_569d(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0001(
    __location: *mut __tree_node_c194,
    __args: allocator_f9d7,
    __args_3: *mut pair_const_string_LocalValue,
) -> *mut __tree_node_c194 {
    construct_at_999d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_79e3(
    __location: *mut __tree_node_0463,
    __args: allocator_3112,
    __args_3: *mut string,
    __args_4: *mut SourceId,
) -> *mut __tree_node_0463 {
    construct_at_145e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_43b0(
    __location: *mut __tree_node_6fc0,
    __args: allocator_4b7e,
    __args_3: *const string,
    __args_4: *mut SourcePosition,
) -> *mut __tree_node_6fc0 {
    construct_at_f22d(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_38cf(
    __location: *mut __tree_node_a8af,
    __args: allocator_e28e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_a8af {
    construct_at_ac38(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_cbb0(
    __location: *mut __tree_node_d861,
    __args: allocator_b8d9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_d861 {
    construct_at_cb05(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_f716(
    __location: *mut __tree_node_c7d7,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_3e9f0,
    __args_5: tuple,
) -> *mut __tree_node_c7d7 {
    construct_at_1312(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_9b74(
    __location: *mut __tree_node_c7d7,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_c7d7 {
    construct_at_55a4(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6829(
    __location: *mut __tree_node_c7d7,
    __args: allocator_4e6e,
    __args_3: *mut pair_string_JsonValue,
) -> *mut __tree_node_c7d7 {
    construct_at_d43c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_23f0(
    __location: *mut __tree_node_087f,
    __args: allocator_fda3,
    __args_3: *mut pair_e64d,
) -> *mut __tree_node_087f {
    construct_at_110e(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2452(
    __location: *mut __tree_node_154f,
    __args: allocator_cbf4,
    __args_3: *mut pair_DefinitionLocation_string,
) -> *mut __tree_node_154f {
    construct_at_f6e7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_af26(
    __location: *mut __tree_node_ebfa,
    __args: allocator_293a,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_ebfa {
    construct_at_9fa7(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_5c0c(
    __location: *mut __tree_node_db3d,
    __args: allocator_5e07,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_db3d {
    construct_at_b574(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_f72b(
    __location: *mut __tree_node_81d5,
    __args: allocator_d43d,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_81d5 {
    construct_at_ac43(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_fc38(
    __location: *mut __tree_node_327a,
    __args: allocator_4da8,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_327a {
    construct_at_6416(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2f8b(
    __location: *mut __tree_node_4225,
    __args: allocator_3a15,
    __args_3: piecewise_construct_t,
    __args_4: tuple_SourceId_ref,
    __args_5: tuple,
) -> *mut __tree_node_4225 {
    construct_at_077a(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_5715(
    __location: *mut __tree_node_c5c5,
    __args: allocator_6006,
    __args_3: pair_TorqueMacro_ptr_SourceId,
) -> *mut __tree_node_c5c5 {
    construct_at_ee21(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_536e(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator___tree_node_string_void_ptr,
    __args_3: *const string,
) -> *mut __tree_node_string_void_ptr {
    construct_at_3db5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_dcb5(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator___tree_node_string_void_ptr,
    __args_3: *mut string,
) -> *mut __tree_node_string_void_ptr {
    construct_at_841a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ce24(
    __location: *mut __tree_node_CppInclude_void_ptr,
    __args: allocator___tree_node_CppInclude_void_ptr,
    __args_3: *mut CppInclude,
) -> *mut __tree_node_CppInclude_void_ptr {
    construct_at_bb0f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9096(
    __location: *mut __tree_node_SourceId_void_ptr,
    __args: allocator___tree_node_SourceId_void_ptr,
    __args_3: SourceId,
) -> *mut __tree_node_SourceId_void_ptr {
    construct_at_2bc0(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_a37e(
    __location: *mut __tree_node_SourceId_void_ptr,
    __args: allocator___tree_node_SourceId_void_ptr,
    __args_3: SourceId,
) -> *mut __tree_node_SourceId_void_ptr {
    construct_at_39a3(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_function_fn_127a(
    __location: *mut __Cr_function_fn_c4f1c,
    __args: *const __Cr_function_fn_c4f1c,
) -> *mut __Cr_function_fn_c4f1c {
    construct_at_function_fn_c4c5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_6fe1(
    __location: *mut __Cr_function_fn_c4f1c,
    __args: *mut __Cr_function_fn_c4f1c,
) -> *mut __Cr_function_fn_c4f1c {
    construct_at_function_fn_ec36(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b572(__location: *mut optional_const_Type_ptr) -> *mut optional_const_Type_ptr {
    construct_at_bd31(__location)
}

#[inline]
pub unsafe fn __construct_at_e8f8(
    __location: *mut optional_const_Type_ptr,
    __args: optional_const_Type_ptr,
) -> *mut optional_const_Type_ptr {
    construct_at_7af3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c463(
    __location: *mut pair_const_fn_Symbol,
    __args: piecewise_construct_t,
    __args_3: tuple_fn_ref,
    __args_4: tuple,
) -> *mut pair_const_fn_Symbol {
    construct_at_9810(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d53b(
    __location: *mut pair_const_i32_0c2c,
    __args: *mut pair_i32_unique_ptr_InstanceTypeTree,
) -> *mut pair_const_i32_0c2c {
    construct_at_6881(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5e50(
    __location: *mut pair_61bd,
    __args: piecewise_construct_t,
    __args_3: tuple_pair_usize_Symbol_ptr_ref,
    __args_4: tuple,
) -> *mut pair_61bd {
    construct_at_047c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1b06(
    __location: *mut pair_const_string_bool,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_bool {
    construct_at_7474(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a159(
    __location: *mut pair_const_string_8989,
    __args: *const string,
    __args_3: *mut *const JsonObject,
) -> *mut pair_const_string_8989 {
    construct_at_6e5f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_d16e(
    __location: *mut pair_const_string_8989,
    __args: *mut string,
    __args_3: *mut *const JsonObject,
) -> *mut pair_const_string_8989 {
    construct_at_31ef(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_be0d(
    __location: *mut pair_const_string_61c3,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_61c3 {
    construct_at_7bcf(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_69bc(
    __location: *mut pair_const_string_const_ClassType_ptr,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_const_ClassType_ptr {
    construct_at_c3be(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_14c4(
    __location: *mut pair_const_string_2a2a,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_2a2a {
    construct_at_51ad(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9943(
    __location: *mut pair_const_string_5287,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_5287 {
    construct_at_e6e2(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_32cc(
    __location: *mut pair_const_string_0af9,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_0af9 {
    construct_at_772f(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0a1e(
    __location: *mut pair_const_string_ab2a,
    __args: *mut pair_const_string_ab2a,
) -> *mut pair_const_string_ab2a {
    construct_at_a715(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b275(
    __location: *mut pair_const_string_string,
    __args: *const pair_const_string_string,
) -> *mut pair_const_string_string {
    construct_at_b85f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e325(
    __location: *mut pair_const_string_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_string {
    construct_at_b8ad(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7fc7(
    __location: *mut pair_const_string_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_string {
    construct_at_f5b4(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_8712(
    __location: *mut pair_const_string_string,
    __args: *mut pair_const_string_string,
) -> *mut pair_const_string_string {
    construct_at_e0c6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_85a9(
    __location: *mut pair_const_string_string,
    __args: *mut string,
    __args_3: *const string,
) -> *mut pair_const_string_string {
    construct_at_8709(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4c6e(
    __location: *mut pair_const_string_7ce9,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_7ce9 {
    construct_at_8fc8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_61f2(
    __location: *mut pair_const_string_b4f6,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_b4f6 {
    construct_at_e630(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1e20(
    __location: *mut pair_const_string_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_usize {
    construct_at_6ecb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_ffa7(
    __location: *mut pair_const_string_3e97,
    __args: *const string,
    __args_3: *mut *mut BitFieldStructDeclaration,
) -> *mut pair_const_string_3e97 {
    construct_at_d18d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_f99d(
    __location: *mut pair_const_string_3e97,
    __args: *mut string,
    __args_3: *mut *mut BitFieldStructDeclaration,
) -> *mut pair_const_string_3e97 {
    construct_at_53b4(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1778(
    __location: *mut pair_const_string_LocalValue,
    __args: *mut pair_const_string_LocalValue,
) -> *mut pair_const_string_LocalValue {
    construct_at_8bb7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_25e4(
    __location: *mut pair_const_string_SourceId,
    __args: *mut string,
    __args_3: *mut SourceId,
) -> *mut pair_const_string_SourceId {
    construct_at_954f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_679b(
    __location: *mut pair_const_string_SourcePosition,
    __args: *const string,
    __args_3: *mut SourcePosition,
) -> *mut pair_const_string_SourcePosition {
    construct_at_975a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_c515(
    __location: *mut pair_const_string_Symbol,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_Symbol {
    construct_at_f666(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1c18(
    __location: *mut pair_const_string_VisitResult,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_VisitResult {
    construct_at_0bf8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9a46(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_JsonValue {
    construct_at_7c55(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c487(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_JsonValue {
    construct_at_918e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5722(
    __location: *mut pair_const_string_JsonValue,
    __args: *mut pair_string_JsonValue,
) -> *mut pair_const_string_JsonValue {
    construct_at_eb48(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c120(
    __location: *mut pair_b889,
    __args: piecewise_construct_t,
    __args_3: tuple_vector_const_Type_ptr_ref,
    __args_4: tuple,
) -> *mut pair_b889 {
    construct_at_a1f5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c8c2(
    __location: *mut pair_f69b,
    __args: piecewise_construct_t,
    __args_3: tuple_vector_const_Type_ptr_ref,
    __args_4: tuple,
) -> *mut pair_f69b {
    construct_at_1deb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_e95d(
    __location: *mut pair_const_usize_usize,
    __args: pair_usize_usize,
) -> *mut pair_const_usize_usize {
    construct_at_7146(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_228d(
    __location: *mut pair_0c4a,
    __args: piecewise_construct_t,
    __args_3: tuple_ClassType_ptr_ref,
    __args_4: tuple,
) -> *mut pair_0c4a {
    construct_at_61a0(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d6d2(
    __location: *mut __Cr_pair_const_Declarable_ptr_usize_3b261,
    __args: __Cr_pair_const_Declarable_ptr_usize_df493,
) -> *mut __Cr_pair_const_Declarable_ptr_usize_3b261 {
    construct_at_1a89(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_83cd(
    __location: *mut pair_const_DefinitionLocation_string,
    __args: *mut pair_DefinitionLocation_string,
) -> *mut pair_const_DefinitionLocation_string {
    construct_at_f787(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d367(
    __location: *mut pair_a1ab,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_Expression_ptr_ref_1ab56,
    __args_4: tuple,
) -> *mut pair_a1ab {
    construct_at_87c3(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_fe07(
    __location: *mut pair_a1ab,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_Expression_ptr_ref_be346,
    __args_4: tuple,
) -> *mut pair_a1ab {
    construct_at_6e5b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a293(
    __location: *mut pair_const_ExternMacro_ptr_string,
    __args: piecewise_construct_t,
    __args_3: tuple_ExternMacro_ptr_ref,
    __args_4: tuple,
) -> *mut pair_const_ExternMacro_ptr_string {
    construct_at_9e67(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_fd7c(
    __location: *mut __Cr_pair_const_Field_ptr_usize_6cb85,
    __args: __Cr_pair_const_Field_ptr_usize_5a304,
) -> *mut __Cr_pair_const_Field_ptr_usize_6cb85 {
    construct_at_8455(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_961f(
    __location: *mut pair_const_SourceId_set_SourceId,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_set_SourceId {
    construct_at_9591(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0bd6(
    __location: *mut pair_const_SourceId_10c5,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_10c5 {
    construct_at_c870(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_d03a(
    __location: *mut pair_const_SourceId_0463,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_0463 {
    construct_at_28aa(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_da35(
    __location: *mut pair_const_SourceId_PerFileStreams,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_PerFileStreams {
    construct_at_8d8b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0c21(
    __location: *mut pair_const_SourceId_4ea1,
    __args: piecewise_construct_t,
    __args_3: tuple_SourceId_ref,
    __args_4: tuple,
) -> *mut pair_const_SourceId_4ea1 {
    construct_at_b27e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_2e54(
    __location: *mut __Cr_pair_const_Value_ptr_usize_c6b82,
    __args: __Cr_pair_const_Value_ptr_usize_4884e,
) -> *mut __Cr_pair_const_Value_ptr_usize_c6b82 {
    construct_at_1292(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_pair_i32_i32_e462(
    __location: *mut pair_i32_i32,
    __args: pair_i32_i32,
) -> *mut pair_i32_i32 {
    construct_at_pair_i32_i32_c351(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_21c4(
    __location: *mut pair_string_string,
    __args: *const pair_string_string,
) -> *mut pair_string_string {
    construct_at_dca6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0c57(
    __location: *mut pair_string_string,
    __args: *mut pair_string_string,
) -> *mut pair_string_string {
    construct_at_070e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a181(
    __location: *mut pair_string_JsonValue,
    __args: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    construct_at_71e7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1cbf(__location: *mut pair_4759, __args: *mut pair_e64d) -> *mut pair_4759 {
    construct_at_25bc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_461e(
    __location: *mut pair_const_Callable_ptr_usize,
    __args: pair_Callable_ptr_usize,
) -> *mut pair_const_Callable_ptr_usize {
    construct_at_c5f3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bdde(
    __location: *mut pair_GenericCallable_ptr_string,
    __args: *const pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    construct_at_e0f1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_62f6(
    __location: *mut pair_GenericCallable_ptr_string,
    __args: *mut pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    construct_at_b876(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8621(
    __location: *mut pair_SourcePosition_SourcePosition,
    __args: *mut SourcePosition,
    __args_3: *mut SourcePosition,
) -> *mut pair_SourcePosition_SourcePosition {
    construct_at_16d7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_4405(
    __location: *mut pair_TorqueMacro_ptr_SourceId,
    __args: pair_TorqueMacro_ptr_SourceId,
) -> *mut pair_TorqueMacro_ptr_SourceId {
    construct_at_7ffb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_ptr_4f97(__location: *mut *mut string, __args: *mut string) -> *mut *mut string {
    construct_at_string_ptr_8319(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_ptr_1ea8(__location: *mut *mut string, __args: *mut string) -> *mut *mut string {
    construct_at_string_ptr_529f(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_4d227(
    __location: *mut string,
    __args: *const string,
) -> *mut string {
    __Cr_construct_at_string_string_ref_string_ptr_string_ptr_string_ref_35_d53eb(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_42_d2ad1(
    __location: *mut string,
    __args: *mut string,
) -> *mut string {
    __Cr_construct_at_string_string_ref_string_ptr_string_ptr_string_ref_35_802d5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_string_ptr(__location: *mut string) -> *mut string {
    construct_at_string_string_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_string_string_string_ptr(__location: *mut string, __args: *mut string) -> *mut string {
    construct_at_string_string_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_string_view_string_ptr(
    __location: *mut string,
    __args: string_view,
) -> *mut string {
    construct_at_string_string_view_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_fa16(
    __location: *mut unique_ptr_InstanceTypeTree,
    __args: *mut unique_ptr_InstanceTypeTree,
) -> *mut unique_ptr_InstanceTypeTree {
    construct_at_f426(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_916c(
    __location: *mut unique_ptr_AggregateType,
    __args: *mut unique_ptr_AggregateType,
) -> *mut unique_ptr_AggregateType {
    construct_at_65bc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0ad9(
    __location: *mut unique_ptr_AstNode,
    __args: *mut unique_ptr_AstNode,
) -> *mut unique_ptr_AstNode {
    construct_at_ce6b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b05e(
    __location: *mut unique_ptr_Binding_LocalLabel,
    __args: *mut unique_ptr_Binding_LocalLabel,
) -> *mut unique_ptr_Binding_LocalLabel {
    construct_at_dca2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e8aa(
    __location: *mut unique_ptr_Binding_LocalValue,
    __args: *mut unique_ptr_Binding_LocalValue,
) -> *mut unique_ptr_Binding_LocalValue {
    construct_at_7d13(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8d06(
    __location: *mut unique_ptr_BitFieldStructType,
    __args: *mut unique_ptr_BitFieldStructType,
) -> *mut unique_ptr_BitFieldStructType {
    construct_at_84b1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ee76(
    __location: *mut unique_ptr_Declarable,
    __args: *mut unique_ptr_Declarable,
) -> *mut unique_ptr_Declarable {
    construct_at_acbe(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e697(
    __location: *mut unique_ptr_Namespace,
    __args: *mut unique_ptr_Namespace,
) -> *mut unique_ptr_Namespace {
    construct_at_3197(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_unique_ptr_Rule_2688(
    __location: *mut unique_ptr_Rule,
    __args: *mut unique_ptr_Rule,
) -> *mut unique_ptr_Rule {
    construct_at_unique_ptr_Rule_d59f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6113(
    __location: *mut unique_ptr_Symbol,
    __args: *mut unique_ptr_Symbol,
) -> *mut unique_ptr_Symbol {
    construct_at_943f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_unique_ptr_Type_acef(
    __location: *mut unique_ptr_Type,
    __args: *mut unique_ptr_Type,
) -> *mut unique_ptr_Type {
    construct_at_unique_ptr_Type_734f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4877(
    __location: *mut vector_const_Type_ptr,
    __args: *mut vector_const_Type_ptr,
) -> *mut vector_const_Type_ptr {
    construct_at_8899(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_94f9(
    __location: *mut vector_const_Type_ptr,
    __args: *mut vector_const_Type_ptr,
) -> *mut vector_const_Type_ptr {
    construct_at_2cfb(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_vector_string_02df(
    __location: *mut vector_string,
    __args: *mut vector_string,
) -> *mut vector_string {
    construct_at_vector_string_9c99(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_75c5(
    __location: *mut vector_Declaration_ptr,
    __args: *mut vector_Declaration_ptr,
) -> *mut vector_Declaration_ptr {
    construct_at_4eda(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8fc1(
    __location: *mut vector_TypeConstraint,
    __args: *mut vector_TypeConstraint,
) -> *mut vector_TypeConstraint {
    construct_at_b06c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2137(
    __location: *mut vector_TypeExpression_ptr,
    __args: *mut vector_TypeExpression_ptr,
) -> *mut vector_TypeExpression_ptr {
    construct_at_e957(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_usize_usize_ref_usize_ptr(__location: *mut usize, __args: usize) -> *mut usize {
    construct_at_usize_usize_ref_usize_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Annotation_4369(__location: *mut Annotation, __args: *mut Annotation) -> *mut Annotation {
    construct_at_Annotation_8e9d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_f381(
    __location: *mut AnnotationParameter,
    __args: *mut AnnotationParameter,
) -> *mut AnnotationParameter {
    construct_at_0b68(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_16b3(
    __location: *mut *mut Binding_LocalLabel,
    __args: *mut Binding_LocalLabel,
) -> *mut *mut Binding_LocalLabel {
    construct_at_4bfc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_51c8(
    __location: *mut *mut Binding_LocalLabel,
    __args: *mut Binding_LocalLabel,
) -> *mut *mut Binding_LocalLabel {
    construct_at_d4a7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9fe9(
    __location: *mut Binding_LocalLabel,
    __args: *mut BindingsManager_LocalLabel,
    __args_3: *const i8,
    __args_4: *mut LocalLabel,
) -> *mut Binding_LocalLabel {
    construct_at_6e3c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_60b9(
    __location: *mut *mut Binding_LocalValue,
    __args: *mut Binding_LocalValue,
) -> *mut *mut Binding_LocalValue {
    construct_at_e2a5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BitField_c49e(__location: *mut BitField, __args: *const BitField) -> *mut BitField {
    construct_at_BitField_de89(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_BitField_BitField_BitField_ptr(
    __location: *mut BitField,
    __args: *mut BitField,
) -> *mut BitField {
    construct_at_BitField_BitField_BitField_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_bce7(
    __location: *mut BitFieldDeclaration,
    __args: *mut BitFieldDeclaration,
) -> *mut BitFieldDeclaration {
    construct_at_bbac(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Block_ptr_ptr_3810(
    __location: *mut *mut *mut Block,
    __args: *mut *mut Block,
) -> *mut *mut *mut Block {
    construct_at_Block_ptr_ptr_808e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Block_ptr_ptr_35cd(
    __location: *mut *mut *mut Block,
    __args: *mut *mut Block,
) -> *mut *mut *mut Block {
    construct_at_Block_ptr_ptr_a337(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Block_ptr_0589(__location: *mut *mut Block, __args: *mut Block) -> *mut *mut Block {
    construct_at_Block_ptr_2463(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Block_ptr_d560(__location: *mut *mut Block, __args: *mut Block) -> *mut *mut Block {
    construct_at_Block_ptr_f8c4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Block_eab7(
    __location: *mut Block,
    __args: *mut ControlFlowGraph,
    __args_3: usize,
    __args_4: *mut optional_Stack_const_Type_ptr,
    __args_5: *mut bool,
) -> *mut Block {
    construct_at_Block_9cb1(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_Builtin_ptr_fb14(
    __location: *mut *mut Builtin,
    __args: *mut Builtin,
) -> *mut *mut Builtin {
    construct_at_Builtin_ptr_9d5c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_5b54(
    __location: *mut BuiltinPointerType,
    __args: *mut BuiltinPointerType,
) -> *mut BuiltinPointerType {
    construct_at_4cc1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CfgAssembler_377b(
    __location: *mut CfgAssembler,
    __args: *mut CfgAssembler,
) -> *mut CfgAssembler {
    construct_at_CfgAssembler_cacf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9440(
    __location: *mut ClassFieldExpression,
    __args: *const ClassFieldExpression,
) -> *mut ClassFieldExpression {
    construct_at_dbc1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0866(
    __location: *mut ClassFieldExpression,
    __args: *mut ClassFieldExpression,
) -> *mut ClassFieldExpression {
    construct_at_69cc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4eff(
    __location: *mut ClassFieldIndexInfo,
    __args: ClassFieldIndexInfo,
) -> *mut ClassFieldIndexInfo {
    construct_at_8ac9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0097(
    __location: *mut ConditionalAnnotation,
    __args: *const ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    construct_at_b8d4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_28a4(
    __location: *mut ConditionalAnnotation,
    __args: *mut ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    construct_at_7ebc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_CppInclude_97f3(__location: *mut CppInclude, __args: *mut CppInclude) -> *mut CppInclude {
    construct_at_CppInclude_1b49(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Declarable_ptr_6e9d(
    __location: *mut *mut Declarable,
    __args: *mut Declarable,
) -> *mut *mut Declarable {
    construct_at_Declarable_ptr_06bd(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Declarable_ptr_18f2(
    __location: *mut *mut Declarable,
    __args: *mut Declarable,
) -> *mut *mut Declarable {
    construct_at_Declarable_ptr_a3b5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Declaration_ptr_0614(
    __location: *mut *mut Declaration,
    __args: *mut Declaration,
) -> *mut *mut Declaration {
    construct_at_Declaration_ptr_9f88(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Declaration_ptr_3edd(
    __location: *mut *mut Declaration,
    __args: *mut Declaration,
) -> *mut *mut Declaration {
    construct_at_Declaration_ptr_a403(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Declaration_ptr_5693(
    __location: *mut *mut Declaration,
    __args: *mut Declaration,
) -> *mut *mut Declaration {
    construct_at_Declaration_ptr_ab93(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_26b7(__location: *mut DefinitionLocation) -> *mut DefinitionLocation {
    construct_at_6fbf(__location)
}

#[inline]
pub unsafe fn __construct_at_a049(
    __location: *mut DefinitionLocation,
    __args: *mut DefinitionLocation,
) -> *mut DefinitionLocation {
    construct_at_87e8(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_EnumDescription_be31(
    __location: *mut EnumDescription,
    __args: *mut EnumDescription,
) -> *mut EnumDescription {
    construct_at_EnumDescription_11f4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Entry_string_f6a9(
    __location: *mut EnumDescription_Entry,
    __args: *mut string,
    __args_3: *mut string,
) -> *mut EnumDescription_Entry {
    construct_at_Entry_string_a40c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_Entry_Entry_Entry_ptr(
    __location: *mut EnumDescription_Entry,
    __args: *mut EnumDescription_Entry,
) -> *mut EnumDescription_Entry {
    construct_at_Entry_Entry_Entry_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_EnumEntry_8b4f(__location: *mut EnumEntry, __args: *mut EnumEntry) -> *mut EnumEntry {
    construct_at_EnumEntry_c3d3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Expression_ptr_9fbe(
    __location: *mut *mut Expression,
    __args: *mut ConditionalExpression,
) -> *mut *mut Expression {
    construct_at_Expression_ptr_13d1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Expression_ptr_690c(
    __location: *mut *mut Expression,
    __args: *mut Expression,
) -> *mut *mut Expression {
    construct_at_Expression_ptr_97e2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Field_Field_ref_Field_ptr(__location: *mut Field, __args: *const Field) -> *mut Field {
    construct_at_Field_Field_ref_Field_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Field_Field_Field_ptr(__location: *mut Field, __args: *mut Field) -> *mut Field {
    construct_at_Field_Field_Field_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7411(
    __location: *mut *mut GenericCallable,
    __args: *mut GenericCallable,
) -> *mut *mut GenericCallable {
    construct_at_e488(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_GenericParameter_b858(
    __location: *mut GenericParameter,
    __args: *mut GenericParameter,
) -> *mut GenericParameter {
    construct_at_GenericParameter_0b41(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_GenericType_ptr_b2b4(
    __location: *mut *mut GenericType,
    __args: *mut GenericType,
) -> *mut *mut GenericType {
    construct_at_GenericType_ptr_4b1c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ac5c(
    __location: *mut GlobalContext_KytheInlineMetadata,
    __args: *mut GlobalContext_KytheInlineMetadata,
) -> *mut GlobalContext_KytheInlineMetadata {
    construct_at_3d7b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Identifier_ptr_1c7e(
    __location: *mut *mut Identifier,
    __args: *mut Identifier,
) -> *mut *mut Identifier {
    construct_at_Identifier_ptr_4e7b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Identifier_ptr_5f6d(
    __location: *mut *mut Identifier,
    __args: *mut Identifier,
) -> *mut *mut Identifier {
    construct_at_Identifier_ptr_31d2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a3e1(
    __location: *mut ImplicitParameters,
    __args: *mut ImplicitParameters,
) -> *mut ImplicitParameters {
    construct_at_a7c1(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Instruction_a2c9(
    __location: *mut Instruction,
    __args: *mut Instruction,
) -> *mut Instruction {
    construct_at_Instruction_334f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Instruction_981e(
    __location: *mut Instruction,
    __args: *mut Instruction,
) -> *mut Instruction {
    construct_at_Instruction_3ea4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Item_const_Item_Item_ptr(__location: *mut Item, __args: *const Item) -> *mut Item {
    construct_at_Item_const_Item_Item_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Item_Item_Item_ptr(__location: *mut Item, __args: *mut Item) -> *mut Item {
    construct_at_Item_Item_Item_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_LabelAndTypes_3b49(
    __location: *mut LabelAndTypes,
    __args: *mut LabelAndTypes,
) -> *mut LabelAndTypes {
    construct_at_LabelAndTypes_1285(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_LabelDeclaration_8264(
    __location: *mut LabelDeclaration,
    __args: *const LabelDeclaration,
) -> *mut LabelDeclaration {
    construct_at_LabelDeclaration_2388(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_LabelDeclaration_0eec(
    __location: *mut LabelDeclaration,
    __args: *mut LabelDeclaration,
) -> *mut LabelDeclaration {
    construct_at_LabelDeclaration_d364(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_7758(
    __location: *mut LocationReference,
    __args: *const LocationReference,
) -> *mut LocationReference {
    construct_at_ee18(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_0bbb(
    __location: *mut LocationReference,
    __args: *mut LocationReference,
) -> *mut LocationReference {
    construct_at_1301(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Macro_ptr_edfc(__location: *mut *mut Macro, __args: *mut Macro) -> *mut *mut Macro {
    construct_at_Macro_ptr_fa30(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_MatchedInput_14c2(
    __location: *mut MatchedInput,
    __args: *mut MatchedInput,
) -> *mut MatchedInput {
    construct_at_MatchedInput_559b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Method_ptr_b970(__location: *mut *mut Method, __args: *mut Method) -> *mut *mut Method {
    construct_at_Method_ptr_a245(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_2079(
    __location: *mut NameAndExpression,
    __args: NameAndExpression,
) -> *mut NameAndExpression {
    construct_at_99c2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_9f79(
    __location: *mut NameAndTypeExpression,
    __args: NameAndTypeExpression,
) -> *mut NameAndTypeExpression {
    construct_at_cb9b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Namespace_ptr_3229(
    __location: *mut *mut Namespace,
    __args: *mut Namespace,
) -> *mut *mut Namespace {
    construct_at_Namespace_ptr_f268(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ObjectSlotKind_7839(
    __location: *mut ObjectSlotKind,
    __args: ObjectSlotKind,
) -> *mut ObjectSlotKind {
    construct_at_ObjectSlotKind_c474(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ParseResult_8387(
    __location: *mut ParseResult,
    __args: *mut ParseResult,
) -> *mut ParseResult {
    construct_at_ParseResult_cd3f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_485d(
    __location: *mut *mut RuntimeFunction,
    __args: *mut RuntimeFunction,
) -> *mut *mut RuntimeFunction {
    construct_at_889b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Signature_4a74(__location: *mut Signature, __args: *const Signature) -> *mut Signature {
    construct_at_Signature_ac55(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Signature_2997(__location: *mut Signature, __args: *mut Signature) -> *mut Signature {
    construct_at_Signature_4c98(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourceFileMap_c1d4(
    __location: *mut SourceFileMap,
    __args: *mut SourceFileMap,
) -> *mut SourceFileMap {
    construct_at_SourceFileMap_efc2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourceFileMap_91ad(
    __location: *mut SourceFileMap,
    __args: *mut SourceFileMap,
) -> *mut SourceFileMap {
    construct_at_SourceFileMap_5cba(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourceId_a370(__location: *mut SourceId, __args: SourceId) -> *mut SourceId {
    construct_at_SourceId_06cf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourceId_SourceId_SourceId_ptr(
    __location: *mut SourceId,
    __args: SourceId,
) -> *mut SourceId {
    construct_at_SourceId_SourceId_SourceId_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourcePosition_6aa6(
    __location: *mut SourcePosition,
    __args: *const SourcePosition,
) -> *mut SourcePosition {
    construct_at_SourcePosition_3163(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_SourcePosition_6430(
    __location: *mut SourcePosition,
    __args: *mut SourcePosition,
) -> *mut SourcePosition {
    construct_at_SourcePosition_5b38(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c6ed(
    __location: *mut SpecializationKey_GenericType,
    __args: *const SpecializationKey_GenericType,
) -> *mut SpecializationKey_GenericType {
    construct_at_f4e5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_cdc6(
    __location: *mut Stack_const_Type_ptr,
    __args: *const Stack_const_Type_ptr,
) -> *mut Stack_const_Type_ptr {
    construct_at_dad4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8d98(
    __location: *mut Stack_const_Type_ptr,
    __args: *mut Stack_const_Type_ptr,
) -> *mut Stack_const_Type_ptr {
    construct_at_c616(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_87c9(
    __location: *mut Stack_const_Type_ptr,
    __args: *mut Stack_const_Type_ptr,
) -> *mut Stack_const_Type_ptr {
    construct_at_1afa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Stack_string_b1a2(
    __location: *mut Stack_string,
    __args: *mut Stack_string,
) -> *mut Stack_string {
    construct_at_Stack_string_9bdc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a70f(
    __location: *mut Stack_DefinitionLocation,
    __args: *const Stack_DefinitionLocation,
) -> *mut Stack_DefinitionLocation {
    construct_at_f680(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Statement_ptr_6eb4(
    __location: *mut *mut Statement,
    __args: *mut ExpressionStatement,
) -> *mut *mut Statement {
    construct_at_Statement_ptr_3019(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Statement_ptr_32b4(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    construct_at_Statement_ptr_340b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Statement_ptr_3d01(
    __location: *mut *mut Statement,
    __args: *mut Statement,
) -> *mut *mut Statement {
    construct_at_Statement_ptr_d9b7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_6dbb(
    __location: *mut StructFieldExpression,
    __args: *mut StructFieldExpression,
) -> *mut StructFieldExpression {
    construct_at_9c21(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Symbol_ptr_fa7a(__location: *mut *mut Symbol, __args: *mut Symbol) -> *mut *mut Symbol {
    construct_at_Symbol_ptr_9fbf(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TorqueMessage_46c2(
    __location: *mut TorqueMessage,
    __args: *const TorqueMessage,
) -> *mut TorqueMessage {
    construct_at_TorqueMessage_64a4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TorqueMessage_5630(
    __location: *mut TorqueMessage,
    __args: *mut TorqueMessage,
) -> *mut TorqueMessage {
    construct_at_TorqueMessage_4b4e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TorqueMessage_5c49(
    __location: *mut TorqueMessage,
    __args: *mut TorqueMessage,
) -> *mut TorqueMessage {
    construct_at_TorqueMessage_1356(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TryHandler_ptr_a2a7(
    __location: *mut *mut TryHandler,
    __args: *mut TryHandler,
) -> *mut *mut TryHandler {
    construct_at_TryHandler_ptr_df89(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TryHandler_ptr_54a9(
    __location: *mut *mut TryHandler,
    __args: *mut TryHandler,
) -> *mut *mut TryHandler {
    construct_at_TryHandler_ptr_d4c7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TypeAlias_ptr_ac8a(
    __location: *mut *mut TypeAlias,
    __args: *mut TypeAlias,
) -> *mut *mut TypeAlias {
    construct_at_TypeAlias_ptr_4a7c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TypeChecker_9181(
    __location: *mut TypeChecker,
    __args: *const TypeChecker,
) -> *mut TypeChecker {
    construct_at_TypeChecker_ad7c(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TypeChecker_f195(
    __location: *mut TypeChecker,
    __args: *mut TypeChecker,
) -> *mut TypeChecker {
    construct_at_TypeChecker_f48f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TypeChecker_d955(
    __location: *mut TypeChecker,
    __args: *mut TypeChecker,
) -> *mut TypeChecker {
    construct_at_TypeChecker_66ea(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TypeConstraint_a54b(
    __location: *mut TypeConstraint,
    __args: TypeConstraint,
) -> *mut TypeConstraint {
    construct_at_TypeConstraint_ddae(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e607(
    __location: *mut *mut TypeExpression,
    __args: *mut TypeExpression,
) -> *mut *mut TypeExpression {
    construct_at_fdd9(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_551d(
    __location: *mut *mut TypeExpression,
    __args: *mut TypeExpression,
) -> *mut *mut TypeExpression {
    construct_at_5bc4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TypeswitchCase_bbed(
    __location: *mut TypeswitchCase,
    __args: *mut TypeswitchCase,
) -> *mut TypeswitchCase {
    construct_at_TypeswitchCase_167e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_UnionType_ee4b(__location: *mut UnionType, __args: *mut UnionType) -> *mut UnionType {
    construct_at_UnionType_7eaa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Value_ptr_0759(__location: *mut *mut Value, __args: *mut Value) -> *mut *mut Value {
    construct_at_Value_ptr_5ebc(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_VisitResult_d843(
    __location: *mut VisitResult,
    __args: *const VisitResult,
) -> *mut VisitResult {
    construct_at_VisitResult_2530(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_VisitResult_9ae1(
    __location: *mut VisitResult,
    __args: *mut VisitResult,
) -> *mut VisitResult {
    construct_at_VisitResult_b1d0(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_VisitResult_12c1(
    __location: *mut VisitResult,
    __args: *mut VisitResult,
) -> *mut VisitResult {
    construct_at_VisitResult_f08f(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Parameter_string_c65b(
    __location: *mut Function_Parameter,
    __args: *mut string,
    __args_3: *mut string,
    __args_4: *mut string,
) -> *mut Function_Parameter {
    construct_at_Parameter_string_e7cf(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_Parameter_bf25(
    __location: *mut Function_Parameter,
    __args: *mut Function_Parameter,
) -> *mut Function_Parameter {
    construct_at_Parameter_73a4(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1b74(
    __location: *mut IncludeGuardScope,
    __args: *mut File,
    __args_3: *mut string,
) -> *mut IncludeGuardScope {
    construct_at_2b2b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_858e(
    __location: *mut TemplateParameter,
    __args: *const TemplateParameter,
) -> *mut TemplateParameter {
    construct_at_7cec(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_JsonValue_9e37(__location: *mut JsonValue, __args: *mut JsonValue) -> *mut JsonValue {
    construct_at_JsonValue_a92f(__location, __args)
}

#[inline]
pub unsafe fn __destroy_at_cd75(__loc: *mut __hash_node_ed6e) { __hash_node_ed6e::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_2a9c(__loc: *mut __hash_node_0dda) { __hash_node_0dda::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_e3b5(__loc: *mut __hash_node_8859) { __hash_node_8859::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_2c4c(__loc: *mut __hash_node_8139) { __hash_node_8139::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_fae8(__loc: *mut __hash_node_d4ca) { __hash_node_d4ca::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_2d5b(__loc: *mut __hash_node_5ff8) { __hash_node_5ff8::__Cr_dtor_328aa(__loc); }

#[inline]
pub unsafe fn __destroy_at_db93(__loc: *mut __hash_node_57fd) { __hash_node_57fd::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_b309(__loc: *mut __hash_node_0906) { __hash_node_0906::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_9570(__loc: *mut __hash_node_BuiltinPointerType_void_ptr) {
    __hash_node_BuiltinPointerType_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at___hash_node_UnionType_void_ptr(__loc: *mut __hash_node_UnionType_void_ptr) {
    __hash_node_UnionType_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at___list_node_Block_void_ptr(__loc: *mut __list_node_Block_void_ptr) {
    __list_node_Block_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_fn_Symbol(__loc: *mut pair_const_fn_Symbol) { pair_const_fn_Symbol::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_feee(__loc: *mut pair_const_i32_0c2c) { pair_const_i32_0c2c::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_d5ca(__loc: *mut pair_61bd) { pair_61bd::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_bool(__loc: *mut pair_const_string_bool) {
    pair_const_string_bool::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_b0a3(__loc: *mut pair_const_string_8989) { pair_const_string_8989::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_231c(__loc: *mut pair_const_string_61c3) { pair_const_string_61c3::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_a069(__loc: *mut pair_const_string_const_ClassType_ptr) {
    pair_const_string_const_ClassType_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_08d9(__loc: *mut pair_const_string_2a2a) { pair_const_string_2a2a::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_809d(__loc: *mut pair_const_string_5287) { pair_const_string_5287::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_d5dd(__loc: *mut pair_const_string_0af9) { pair_const_string_0af9::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ec1d(__loc: *mut pair_const_string_ab2a) { pair_const_string_ab2a::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_07fb(__loc: *mut pair_const_string_7ce9) { pair_const_string_7ce9::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_db97(__loc: *mut pair_const_string_b4f6) { pair_const_string_b4f6::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_1993(__loc: *mut pair_const_string_3e97) { pair_const_string_3e97::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_LocalValue(__loc: *mut pair_const_string_LocalValue) {
    pair_const_string_LocalValue::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_SourceId(__loc: *mut pair_const_string_SourceId) {
    pair_const_string_SourceId::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_SourcePosition(__loc: *mut pair_const_string_SourcePosition) {
    pair_const_string_SourcePosition::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Symbol(__loc: *mut pair_const_string_Symbol) {
    pair_const_string_Symbol::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_VisitResult(__loc: *mut pair_const_string_VisitResult) {
    pair_const_string_VisitResult::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_JsonValue(__loc: *mut pair_const_string_JsonValue) {
    pair_const_string_JsonValue::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_528b(__loc: *mut pair_b889) { pair_b889::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_6ddc(__loc: *mut pair_f69b) { pair_f69b::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_06f6(__loc: *mut pair_const_DefinitionLocation_string) {
    pair_const_DefinitionLocation_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_26fb(__loc: *mut pair_const_ExternMacro_ptr_string) {
    pair_const_ExternMacro_ptr_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_55ee(__loc: *mut pair_const_Field_ptr_2a5b) { pair_const_Field_ptr_2a5b::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_SourceId_set_SourceId(__loc: *mut pair_const_SourceId_set_SourceId) {
    pair_const_SourceId_set_SourceId::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_5510(__loc: *mut pair_const_SourceId_10c5) { pair_const_SourceId_10c5::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_d81f(__loc: *mut pair_const_SourceId_0463) { pair_const_SourceId_0463::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_76f6(__loc: *mut pair_const_SourceId_PerFileStreams) {
    pair_const_SourceId_PerFileStreams::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6e03(__loc: *mut pair_const_SourceId_4ea1) { pair_const_SourceId_4ea1::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_string_JsonValue(__loc: *mut pair_string_JsonValue) {
    pair_string_JsonValue::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_f5ba(__loc: *mut pair_4759) { pair_4759::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_GenericCallable_ptr_string(__loc: *mut pair_GenericCallable_ptr_string) {
    pair_GenericCallable_ptr_string::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_InstanceTypeTree(__loc: *mut unique_ptr_InstanceTypeTree) {
    unique_ptr_InstanceTypeTree::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_AggregateType(__loc: *mut unique_ptr_AggregateType) {
    unique_ptr_AggregateType::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_AstNode(__loc: *mut unique_ptr_AstNode) { unique_ptr_AstNode::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Binding_LocalLabel(__loc: *mut unique_ptr_Binding_LocalLabel) {
    unique_ptr_Binding_LocalLabel::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Binding_LocalValue(__loc: *mut unique_ptr_Binding_LocalValue) {
    unique_ptr_Binding_LocalValue::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_BitFieldStructType(__loc: *mut unique_ptr_BitFieldStructType) {
    unique_ptr_BitFieldStructType::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Declarable(__loc: *mut unique_ptr_Declarable) {
    unique_ptr_Declarable::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Namespace(__loc: *mut unique_ptr_Namespace) { unique_ptr_Namespace::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Rule(__loc: *mut unique_ptr_Rule) { unique_ptr_Rule::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Symbol(__loc: *mut unique_ptr_Symbol) { unique_ptr_Symbol::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Type(__loc: *mut unique_ptr_Type) { unique_ptr_Type::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_string(__loc: *mut vector_string) { vector_string::__Cr_dtor_81355(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_Declaration_ptr(__loc: *mut vector_Declaration_ptr) {
    vector_Declaration_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Annotation(__loc: *mut Annotation) { Annotation::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BitField(__loc: *mut BitField) { BitField::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Block(__loc: *mut Block) { Block::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_BuiltinPointerType(__loc: *mut BuiltinPointerType) { BuiltinPointerType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ClassFieldExpression(__loc: *mut ClassFieldExpression) { ClassFieldExpression::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ConditionalAnnotation(__loc: *mut ConditionalAnnotation) {
    ConditionalAnnotation::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CppInclude(__loc: *mut CppInclude) { CppInclude::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Entry(__loc: *mut EnumDescription_Entry) { EnumDescription_Entry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_EnumDescription(__loc: *mut EnumDescription) { EnumDescription::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_EnumEntry(__loc: *mut EnumEntry) { EnumEntry::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Field(__loc: *mut Field) { Field::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_KytheInlineMetadata(__loc: *mut GlobalContext_KytheInlineMetadata) {
    GlobalContext_KytheInlineMetadata::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_Instruction(__loc: *mut Instruction) { Instruction::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_LabelAndTypes(__loc: *mut LabelAndTypes) { LabelAndTypes::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_LabelDeclaration(__loc: *mut LabelDeclaration) { LabelDeclaration::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_LocationReference(__loc: *mut LocationReference) { LocationReference::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_ParseResult(__loc: *mut ParseResult) { ParseResult::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Signature(__loc: *mut Signature) { Signature::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TorqueMessage(__loc: *mut TorqueMessage) { TorqueMessage::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TypeChecker(__loc: *mut TypeChecker) { TypeChecker::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_UnionType(__loc: *mut UnionType) { UnionType::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_VisitResult(__loc: *mut VisitResult) { VisitResult::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_Parameter(__loc: *mut Function_Parameter) { Function_Parameter::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_TemplateParameter(__loc: *mut TemplateParameter) { TemplateParameter::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_JsonValue(__loc: *mut JsonValue) { JsonValue::dtor(__loc); }
