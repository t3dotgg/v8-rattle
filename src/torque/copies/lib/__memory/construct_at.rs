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

use crate::lib::__functional::function::__Cr_function_703b7;
use crate::lib::__hash_table::{
    __hash_node, __hash_node_0906, __hash_node_2dd3, __hash_node_57fd, __hash_node_f7c6, __hash_node_string_void_ptr,
};
use crate::lib::__memory::allocator::{
    allocator, allocator_0e5e, allocator_143e, allocator_200e, allocator_28b7, allocator_37d1, allocator_3a15,
    allocator_4e6e, allocator_574c, allocator_8968, allocator_9202, allocator_9476, allocator_9929,
    allocator___hash_node_UnionType_void_ptr, allocator___tree_node_CppInclude_void_ptr, allocator_a10f,
    allocator_b8d9, allocator_cbf4, allocator_d05e, allocator_e28e, allocator_f9d7,
};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_Stack_const_Type_ptr};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_node_327a, __tree_node_ebfa, __tree_node_string_void_ptr};
use crate::lib::__utility::pair::{
    pair, pair_61bd, pair_GenericCallable_ptr_string, pair_const_DefinitionLocation_string,
    pair_const_ExternMacro_ptr_string, pair_const_SourceId_4ea1, pair_const_fn_Symbol, pair_const_string_2a2a,
    pair_const_string_7ce9, pair_const_string_JsonValue, pair_const_string_LocalValue, pair_const_string_Symbol,
    pair_const_string_VisitResult, pair_const_string_ab2a, pair_const_string_b4f6, pair_const_string_bool,
    pair_const_string_const_string, pair_const_string_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_Declaration_ptr, vector_const_Type_ptr, vector_string};
use crate::lib::list::{__list_node, __list_node_base};
use crate::lib::set::set_SourceId;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_pair_usize_Symbol_ptr_ref};
use crate::opaque::{
    __hash_value_type_string_bool, __hash_value_type_string_string, __hash_value_type_string_usize,
    __hash_value_type_string_vector_Declarable_ptr, __value_type_DefinitionLocation_string, __value_type_SourceId_e699,
    __value_type_const_ExternMacro_ptr_string, __value_type_const_string_const_string, __value_type_fn_Symbol,
    __value_type_string_3e33, __value_type_string_5731, __value_type_string_JsonValue, __value_type_string_LocalValue,
    __value_type_string_Symbol, __value_type_string_VisitResult, __value_type_string_map_string_SourcePosition,
    __value_type_string_usize,
};
use crate::src::torque::ast::{
    Annotation, AnnotationParameter, ClassFieldExpression, ConditionalAnnotation, EnumDescription,
    EnumDescription_Entry, Expression, Identifier, ImplicitParameters, LabelAndTypes,
};
use crate::src::torque::cfg::{Block, CfgAssembler, ControlFlowGraph};
use crate::src::torque::cpp_builder::{File, Function_Parameter, IncludeGuardScope, TemplateParameter};
use crate::src::torque::declarable::{Callable, ExternMacro, GenericType};
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::global_context::{CppInclude, GlobalContext_KytheInlineMetadata, GlobalContext_PerFileStreams};
use crate::src::torque::implementation_visitor::{Binding, BindingsManager, LocalLabel, LocationReference};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, Signature, SpecializationKey, Type, TypeChecker,
    UnionType, VisitResult,
};
use crate::src::torque::utils::{Stack, TorqueMessage};

// construct_at

#[inline]
pub unsafe fn construct_at_7f62(__location: *mut *const Callable, __args: *mut Callable) -> *mut *const Callable {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_const_Type_ptr_Type_ptr_ptr(__location: *mut *const Type) -> *mut *const Type {
    rt::new_at(__location, std::ptr::null::<Type>())
}

#[inline]
pub unsafe fn construct_at_7e18(
    __location: *mut __hash_node_2dd3,
    __args: usize,
    __args_3: allocator<__hash_node_2dd3>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *const ClassType>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_2dd3 {
    __hash_node_2dd3::ctor_f636(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_926d(
    __location: *mut __hash_node_f7c6,
    __args: usize,
    __args_3: allocator<__hash_node_f7c6>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut *const Expression>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_f7c6 {
    __hash_node_f7c6::ctor_ad50(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_d308(
    __location: *mut __hash_node_f7c6,
    __args: usize,
    __args_3: allocator<__hash_node_f7c6>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *const Expression>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_f7c6 {
    __hash_node_f7c6::ctor_a2f2(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_3ab2(
    __location: *mut __hash_node<__hash_value_type_string_bool, pair_const_string_bool>,
    __args: usize,
    __args_3: allocator_a10f,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_bool, pair_const_string_bool> {
    __hash_node::<__hash_value_type_string_bool, pair_const_string_bool>::ctor_dfaa(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f5ee(
    __location: *mut __hash_node<__hash_value_type_string_string, pair_const_string_const_string>,
    __args: usize,
    __args_3: allocator_0e5e,
    __args_4: *const pair_const_string_const_string,
) -> *mut __hash_node<__hash_value_type_string_string, pair_const_string_const_string> {
    __hash_node::<__hash_value_type_string_string, pair_const_string_const_string>::ctor_2b40(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3fad(
    __location: *mut __hash_node<__hash_value_type_string_vector_Declarable_ptr, pair_const_string_b4f6>,
    __args: usize,
    __args_3: allocator_d05e,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_vector_Declarable_ptr, pair_const_string_b4f6> {
    __hash_node::<__hash_value_type_string_vector_Declarable_ptr, pair_const_string_b4f6>::ctor_e0a7(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f3d8(
    __location: *mut __hash_node<__hash_value_type_string_usize, pair_const_string_usize>,
    __args: usize,
    __args_3: allocator_9476,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_usize, pair_const_string_usize> {
    __hash_node::<__hash_value_type_string_usize, pair_const_string_usize>::ctor_45ff(
        __location, __args, __args_3, __args_4, __args_5, __args_6,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_804c(
    __location: *mut __hash_node_57fd,
    __args: usize,
    __args_3: allocator<__hash_node_57fd>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_57fd {
    __hash_node_57fd::ctor_cfd2(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_d588(
    __location: *mut __hash_node_0906,
    __args: usize,
    __args_3: allocator<__hash_node_0906>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_0906 {
    __hash_node_0906::ctor_cfb4(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_10df(
    __location: *mut __hash_node_string_void_ptr,
    __args: usize,
    __args_3: allocator<__hash_node_string_void_ptr>,
    __args_4: *const basic_string<i8>,
) -> *mut __hash_node_string_void_ptr {
    __hash_node_string_void_ptr::ctor_3b70(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_8c64(
    __location: *mut __hash_node<BuiltinPointerType, BuiltinPointerType>,
    __args: usize,
    __args_3: allocator_9202,
    __args_4: *mut BuiltinPointerType,
) -> *mut __hash_node<BuiltinPointerType, BuiltinPointerType> {
    __hash_node::<BuiltinPointerType, BuiltinPointerType>::ctor_1585(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_d3a5(
    __location: *mut __hash_node<UnionType, UnionType>,
    __args: usize,
    __args_3: allocator___hash_node_UnionType_void_ptr,
    __args_4: *mut UnionType,
) -> *mut __hash_node<UnionType, UnionType> {
    __hash_node::<UnionType, UnionType>::ctor_3945(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b5bf(
    __location: *mut __list_node<Block>,
    __args: *mut __list_node_base<Block>,
    __args_3: *mut __list_node_base<Block>,
) -> *mut __list_node<Block> {
    rt::new_at(__location, __list_node::<Block>::__Cr_new_T_T_0facb(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_8776(
    __location: *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
    __args: allocator_574c,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol> {
    __Cr___tree_node_c55ed::<__value_type_fn_Symbol, pair_const_fn_Symbol>::ctor_8f42(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1a58(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type_const_ExternMacro_ptr_string,
        pair_const_ExternMacro_ptr_string,
    >,
    __args: allocator_143e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *const ExternMacro>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string> {
    __Cr___tree_node_c55ed::<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string>::ctor_ddf5(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_92aa(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
    __args: allocator_200e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a> {
    __Cr___tree_node_c55ed::<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>::ctor_1c48(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_abc9(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
    __args: allocator_9929,
    __args_3: *mut pair_const_string_ab2a,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a> {
    __Cr___tree_node_c55ed::<__value_type_string_5731, pair_const_string_ab2a>::ctor_c565(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_f7a9(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *const pair_const_string_const_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_f8c0(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f25a(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_c5d9(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_9454(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_d4f9(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_cd1b(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *mut pair_const_string_const_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_61af(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1855(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *mut basic_string<i8>,
    __args_4: *const basic_string<i8>,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    __Cr___tree_node_c55ed::<__value_type_const_string_const_string, pair_const_string_const_string>::ctor_96d4(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_6f19(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
    __args: allocator_8968,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9> {
    __Cr___tree_node_c55ed::<__value_type_string_3e33, pair_const_string_7ce9>::ctor_1272(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8d8a(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
    __args: allocator_28b7,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize> {
    __Cr___tree_node_c55ed::<__value_type_string_usize, pair_const_string_usize>::ctor_d490(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_999d(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
    __args: allocator_f9d7,
    __args_3: *mut pair_const_string_LocalValue,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue> {
    __Cr___tree_node_c55ed::<__value_type_string_LocalValue, pair_const_string_LocalValue>::ctor_10d7(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_ac38(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
    __args: allocator_e28e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol> {
    __Cr___tree_node_c55ed::<__value_type_string_Symbol, pair_const_string_Symbol>::ctor_b97d(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_cb05(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
    __args: allocator_b8d9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult> {
    __Cr___tree_node_c55ed::<__value_type_string_VisitResult, pair_const_string_VisitResult>::ctor_d66f(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_1312(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    __Cr___tree_node_c55ed::<__value_type_string_JsonValue, pair_const_string_JsonValue>::ctor_b171(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_55a4(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    __Cr___tree_node_c55ed::<__value_type_string_JsonValue, pair_const_string_JsonValue>::ctor_99c3(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_d43c(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    __args: allocator_4e6e,
    __args_3: *mut pair_const_string_JsonValue,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    __Cr___tree_node_c55ed::<__value_type_string_JsonValue, pair_const_string_JsonValue>::ctor_2c56(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f6e7(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type_DefinitionLocation_string,
        pair_const_DefinitionLocation_string,
    >,
    __args: allocator_cbf4,
    __args_3: *mut pair_const_DefinitionLocation_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string> {
    __Cr___tree_node_c55ed::<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string>::ctor_399b(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_9fa7(
    __location: *mut __tree_node_ebfa,
    __args: allocator<__tree_node_ebfa>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const SourceId>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_ebfa {
    __tree_node_ebfa::ctor_71ef(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_6416(
    __location: *mut __tree_node_327a,
    __args: allocator<__tree_node_327a>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const SourceId>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_327a {
    __tree_node_327a::ctor_200f(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_077a(
    __location: *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
    __args: allocator_3a15,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const SourceId>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1> {
    __Cr___tree_node_c55ed::<__value_type_SourceId_e699, pair_const_SourceId_4ea1>::ctor_599e(
        __location, __args, __args_3, __args_4, __args_5,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3db5(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator<__tree_node_string_void_ptr>,
    __args_3: *const basic_string<i8>,
) -> *mut __tree_node_string_void_ptr {
    __tree_node_string_void_ptr::ctor_e0a2(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_841a(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator<__tree_node_string_void_ptr>,
    __args_3: *mut basic_string<i8>,
) -> *mut __tree_node_string_void_ptr {
    __tree_node_string_void_ptr::ctor_76ab(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_bb0f(
    __location: *mut __Cr___tree_node_c55ed<CppInclude, CppInclude>,
    __args: allocator___tree_node_CppInclude_void_ptr,
    __args_3: *mut CppInclude,
) -> *mut __Cr___tree_node_c55ed<CppInclude, CppInclude> {
    __Cr___tree_node_c55ed::<CppInclude, CppInclude>::ctor_f385(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_function_fn_c4c5(
    __location: *mut __Cr_function_703b7<*mut LocationReference>,
    __args: *const __Cr_function_703b7<*mut LocationReference>,
) -> *mut __Cr_function_703b7<*mut LocationReference> {
    rt::new_at(__location, <__Cr_function_703b7<*mut LocationReference>>::__Cr_new_function_fn_ref_842cc(__args))
}

#[inline]
pub unsafe fn construct_at_function_fn_ec36(
    __location: *mut __Cr_function_703b7<*mut LocationReference>,
    __args: *mut __Cr_function_703b7<*mut LocationReference>,
) -> *mut __Cr_function_703b7<*mut LocationReference> {
    rt::new_at(__location, <__Cr_function_703b7<*mut LocationReference>>::__Cr_new_function_fn_ref_dcadf(__args))
}

#[inline]
pub unsafe fn construct_at_bd31(
    __location: *mut __Cr_optional_15d95<*const Type>,
) -> *mut __Cr_optional_15d95<*const Type> {
    rt::new_at(__location, __Cr_optional_15d95::<*const Type>::__Cr_new_686c3())
}

#[inline]
pub unsafe fn construct_at_9810(
    __location: *mut pair_const_fn_Symbol,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_fn_Symbol {
    rt::new_at(__location, pair_const_fn_Symbol::new_fn_ref(__args, __args_3, __args_4))
}

#[inline]
pub unsafe fn construct_at_047c(
    __location: *mut pair_61bd,
    __args: piecewise_construct_t,
    __args_3: tuple_pair_usize_Symbol_ptr_ref,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_61bd {
    pair_61bd::ctor_pair_usize_Symbol_ptr_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_7474(
    __location: *mut pair_const_string_bool,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_bool {
    pair_const_string_bool::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_1063e(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_51ad(
    __location: *mut pair_const_string_2a2a,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_2a2a {
    pair_const_string_2a2a::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_3299a(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_a715(
    __location: *mut pair_const_string_ab2a,
    __args: *mut pair_const_string_ab2a,
) -> *mut pair_const_string_ab2a {
    pair_const_string_ab2a::ctor_pair_const_string_ab2a_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b8ad(
    __location: *mut pair_const_string_const_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_83de5(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_f5b4(
    __location: *mut pair_const_string_const_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_90e46(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_e0c6(
    __location: *mut pair_const_string_const_string,
    __args: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_pair_const_string_string_ref_4f9d5(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_8709(
    __location: *mut pair_const_string_const_string,
    __args: *mut basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::__Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_7bc95(
        __location, __args, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_6ecb(
    __location: *mut pair_const_string_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_usize {
    pair_const_string_usize::__Cr_ctor_piecewise_construct_t_tuple_string_ref_tuple_21_730ed(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8bb7(
    __location: *mut pair_const_string_LocalValue,
    __args: *mut pair_const_string_LocalValue,
) -> *mut pair_const_string_LocalValue {
    pair_const_string_LocalValue::ctor_pair_const_string_LocalValue_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_f666(
    __location: *mut pair_const_string_Symbol,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_Symbol {
    pair_const_string_Symbol::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_bdd5d(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_0bf8(
    __location: *mut pair_const_string_VisitResult,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_VisitResult {
    pair_const_string_VisitResult::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_1bf94(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_7c55(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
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
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_JsonValue {
    pair_const_string_JsonValue::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_7b13a(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_eb48(
    __location: *mut pair_const_string_JsonValue,
    __args: *mut pair_const_string_JsonValue,
) -> *mut pair_const_string_JsonValue {
    pair_const_string_JsonValue::ctor_string_JsonValue_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a1f5(
    __location: *mut pair<vector_const_Type_ptr, *const Type>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<vector_const_Type_ptr, *const Type> {
    pair::<vector_const_Type_ptr, *const Type>::__Cr_ctor_vector_const_Type_ptr_ref_piecewise_construct_t_tuple_vector_const_Type_p_ef878(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_1deb(
    __location: *mut pair<vector_const_Type_ptr, *mut Callable>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<vector_const_Type_ptr, *mut Callable> {
    pair::<vector_const_Type_ptr, *mut Callable>::__Cr_ctor_vector_const_Type_ptr_ref_piecewise_construct_t_tuple_vector_const_Type_p_b0d3a(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_61a0(
    __location: *mut pair<*const ClassType, *mut InstanceTypeTree>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const ClassType>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const ClassType, *mut InstanceTypeTree> {
    rt::new_at(
        __location,
        pair::<*const ClassType, *mut InstanceTypeTree>::__Cr_new_piecewise_construct_t_T_tuple_213_159f7(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_f787(
    __location: *mut pair_const_DefinitionLocation_string,
    __args: *mut pair_const_DefinitionLocation_string,
) -> *mut pair_const_DefinitionLocation_string {
    pair_const_DefinitionLocation_string::ctor_DefinitionLocation_string_0(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_87c3(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *const Expression>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const Expression, *const Identifier> {
    rt::new_at(
        __location,
        pair::<*const Expression, *const Identifier>::__Cr_new_piecewise_construct_t_T_tuple_213_e9e31(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_6e5b(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const Expression>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const Expression, *const Identifier> {
    rt::new_at(
        __location,
        pair::<*const Expression, *const Identifier>::__Cr_new_piecewise_construct_t_T_tuple_213_d1295(
            __args, __args_3, __args_4,
        ),
    )
}

#[inline]
pub unsafe fn construct_at_9e67(
    __location: *mut pair_const_ExternMacro_ptr_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const ExternMacro>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_ExternMacro_ptr_string {
    pair_const_ExternMacro_ptr_string::__Cr_ctor_piecewise_construct_t_T_tuple_213_a79d1(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_9591(
    __location: *mut pair<SourceId, set_SourceId>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const SourceId>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<SourceId, set_SourceId> {
    pair::<SourceId, set_SourceId>::__Cr_ctor_SourceId_ref_piecewise_construct_t_tuple_SourceId_ref_tuple__1aa55(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8d8b(
    __location: *mut pair<SourceId, GlobalContext_PerFileStreams>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const SourceId>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<SourceId, GlobalContext_PerFileStreams> {
    pair::<SourceId, GlobalContext_PerFileStreams>::__Cr_ctor_SourceId_ref_piecewise_construct_t_tuple_SourceId_ref_tuple__b783b(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_b27e(
    __location: *mut pair_const_SourceId_4ea1,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const SourceId>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_SourceId_4ea1 {
    pair_const_SourceId_4ea1::__Cr_ctor_SourceId_ref_piecewise_construct_t_tuple_SourceId_ref_tuple__ada91(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_070e(
    __location: *mut pair_const_string_const_string,
    __args: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    pair_const_string_const_string::ctor_pair_string_string_ref(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_71e7(
    __location: *mut pair_const_string_JsonValue,
    __args: *mut pair_const_string_JsonValue,
) -> *mut pair_const_string_JsonValue {
    pair_const_string_JsonValue::__Cr_ctor_pair_string_JsonValue_ref_eccc6(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_e0f1(
    __location: *mut pair_GenericCallable_ptr_string,
    __args: *const pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    pair_GenericCallable_ptr_string::__Cr_ctor_T_3c9b1(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_b876(
    __location: *mut pair_GenericCallable_ptr_string,
    __args: *mut pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    pair_GenericCallable_ptr_string::__Cr_ctor_T_cb681(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_16d7(
    __location: *mut pair<SourcePosition, SourcePosition>,
    __args: *mut SourcePosition,
    __args_3: *mut SourcePosition,
) -> *mut pair<SourcePosition, SourcePosition> {
    rt::new_at(__location, pair::<SourcePosition, SourcePosition>::__Cr_new_T_T_155_70917(__args, __args_3))
}

#[inline]
pub unsafe fn __Cr_construct_at_string_string_ref_string_ptr_string_ptr_string_ref_35_d53eb(
    __location: *mut basic_string<i8>,
    __args: *const basic_string<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(__location, __args);
    __location
}

#[inline]
pub unsafe fn __Cr_construct_at_string_string_ref_string_ptr_string_ptr_string_ref_35_802d5(
    __location: *mut basic_string<i8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::__Cr_ctor_string_ref_366d5(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_ptr(__location: *mut basic_string<i8>) -> *mut basic_string<i8> {
    <basic_string<i8>>::ctor(__location);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_string_ptr(
    __location: *mut basic_string<i8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_string_string_view_string_ptr(
    __location: *mut basic_string<i8>,
    __args: basic_string_view<i8, char_traits_i8>,
) -> *mut basic_string<i8> {
    <basic_string<i8>>::ctor_string_view_0(__location, __args, rt::zeroed!(allocator<i8>));
    __location
}

#[inline]
pub unsafe fn construct_at_8899(
    __location: *mut vector_const_Type_ptr,
    __args: *mut vector_const_Type_ptr,
) -> *mut vector_const_Type_ptr {
    vector_const_Type_ptr::__Cr_ctor_T_7b1d7(__location, __args);
    __location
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
pub unsafe fn construct_at_6e3c(
    __location: *mut Binding<LocalLabel>,
    __args: *mut BindingsManager<LocalLabel>,
    __args_3: *const i8,
    __args_4: *mut LocalLabel,
) -> *mut Binding<LocalLabel> {
    rt::temp!(t_2, basic_string<i8>);
    Binding::<LocalLabel>::ctor_LocalLabel(
        __location,
        __args,
        {
            <basic_string<i8>>::ctor_0(t_2.p(), __args_3, rt::zeroed!(allocator<i8>));
            t_2.live()
        },
        __args_4,
    );
    __location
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
            optional_Stack_const_Type_ptr::ctor_optional_Stack_const_Type_ptr_ref(t_2.p(), __args_4);
            t_2.live()
        },
        *__args_5,
    );
    __location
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
pub unsafe fn construct_at_6fbf(__location: *mut DefinitionLocation) -> *mut DefinitionLocation {
    rt::new_at(__location, DefinitionLocation::new())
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
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
) -> *mut EnumDescription_Entry {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    EnumDescription_Entry::ctor_string(
        __location,
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
            t_2.live()
        },
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(t_3.p(), __args_3);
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
pub unsafe fn construct_at_3d7b(
    __location: *mut GlobalContext_KytheInlineMetadata,
    __args: *mut GlobalContext_KytheInlineMetadata,
) -> *mut GlobalContext_KytheInlineMetadata {
    GlobalContext_KytheInlineMetadata::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_a7c1(
    __location: *mut ImplicitParameters,
    __args: *mut ImplicitParameters,
) -> *mut ImplicitParameters {
    rt::new_at(__location, ImplicitParameters::new(__args))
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
pub unsafe fn construct_at_ParseResult_cd3f(
    __location: *mut ParseResult,
    __args: *mut ParseResult,
) -> *mut ParseResult {
    rt::new_at(__location, ParseResult::new(__args))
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
pub unsafe fn construct_at_f4e5(
    __location: *mut SpecializationKey<GenericType>,
    __args: *const SpecializationKey<GenericType>,
) -> *mut SpecializationKey<GenericType> {
    SpecializationKey::<GenericType>::ctor(__location, __args);
    __location
}

#[inline]
pub unsafe fn construct_at_c616(
    __location: *mut Stack<*const Type>,
    __args: *mut Stack<*const Type>,
) -> *mut Stack<*const Type> {
    Stack::<*const Type>::ctor(__location, __args);
    __location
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
pub unsafe fn construct_at_UnionType_7eaa(__location: *mut UnionType, __args: *mut UnionType) -> *mut UnionType {
    UnionType::torque_ctor_UnionType_ref_f2be1(__location, __args);
    __location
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
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut basic_string<i8>,
) -> *mut Function_Parameter {
    rt::temp!(t_2, basic_string<i8>);
    rt::temp!(t_3, basic_string<i8>);
    rt::temp!(t_4, basic_string<i8>);
    Function_Parameter::ctor_string(
        __location,
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), __args);
            t_2.live()
        },
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_3.p(), __args_3);
            t_3.live()
        },
        {
            <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_4.p(), __args_4);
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
    __args_3: *mut basic_string<i8>,
) -> *mut IncludeGuardScope {
    rt::temp!(t_2, basic_string<i8>);
    IncludeGuardScope::ctor(__location, __args, {
        <basic_string<i8>>::__Cr_ctor_string_ref_c350e(t_2.p(), __args_3);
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
pub unsafe fn __construct_at_9287(__location: *mut *const Callable, __args: *mut Callable) -> *mut *const Callable {
    construct_at_7f62(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_const_Type_ptr_Type_ptr_ptr(__location: *mut *const Type) -> *mut *const Type {
    construct_at_const_Type_ptr_Type_ptr_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_a23b(
    __location: *mut __hash_node_2dd3,
    __args: usize,
    __args_3: allocator<__hash_node_2dd3>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *const ClassType>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_2dd3 {
    construct_at_7e18(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_10e0(
    __location: *mut __hash_node_f7c6,
    __args: usize,
    __args_3: allocator<__hash_node_f7c6>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut *const Expression>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_f7c6 {
    construct_at_926d(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_ed4a(
    __location: *mut __hash_node_f7c6,
    __args: usize,
    __args_3: allocator<__hash_node_f7c6>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const *const Expression>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_f7c6 {
    construct_at_d308(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_a2c0(
    __location: *mut __hash_node<__hash_value_type_string_bool, pair_const_string_bool>,
    __args: usize,
    __args_3: allocator_a10f,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_bool, pair_const_string_bool> {
    construct_at_3ab2(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_72a6(
    __location: *mut __hash_node<__hash_value_type_string_string, pair_const_string_const_string>,
    __args: usize,
    __args_3: allocator_0e5e,
    __args_4: *const pair_const_string_const_string,
) -> *mut __hash_node<__hash_value_type_string_string, pair_const_string_const_string> {
    construct_at_f5ee(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_e317(
    __location: *mut __hash_node<__hash_value_type_string_vector_Declarable_ptr, pair_const_string_b4f6>,
    __args: usize,
    __args_3: allocator_d05e,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_vector_Declarable_ptr, pair_const_string_b4f6> {
    construct_at_3fad(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_8e43(
    __location: *mut __hash_node<__hash_value_type_string_usize, pair_const_string_usize>,
    __args: usize,
    __args_3: allocator_9476,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_usize, pair_const_string_usize> {
    construct_at_f3d8(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1754(
    __location: *mut __hash_node_57fd,
    __args: usize,
    __args_3: allocator<__hash_node_57fd>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_57fd {
    construct_at_804c(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_d9c1(
    __location: *mut __hash_node_0906,
    __args: usize,
    __args_3: allocator<__hash_node_0906>,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node_0906 {
    construct_at_d588(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_096d(
    __location: *mut __hash_node_string_void_ptr,
    __args: usize,
    __args_3: allocator<__hash_node_string_void_ptr>,
    __args_4: *const basic_string<i8>,
) -> *mut __hash_node_string_void_ptr {
    construct_at_10df(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b1c7(
    __location: *mut __hash_node<BuiltinPointerType, BuiltinPointerType>,
    __args: usize,
    __args_3: allocator_9202,
    __args_4: *mut BuiltinPointerType,
) -> *mut __hash_node<BuiltinPointerType, BuiltinPointerType> {
    construct_at_8c64(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_f0d1(
    __location: *mut __hash_node<UnionType, UnionType>,
    __args: usize,
    __args_3: allocator___hash_node_UnionType_void_ptr,
    __args_4: *mut UnionType,
) -> *mut __hash_node<UnionType, UnionType> {
    construct_at_d3a5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_b30b(
    __location: *mut __list_node<Block>,
    __args: *mut __list_node_base<Block>,
    __args_3: *mut __list_node_base<Block>,
) -> *mut __list_node<Block> {
    construct_at_b5bf(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7dfd(
    __location: *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol>,
    __args: allocator_574c,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_fn_Symbol, pair_const_fn_Symbol> {
    construct_at_8776(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c798(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type_const_ExternMacro_ptr_string,
        pair_const_ExternMacro_ptr_string,
    >,
    __args: allocator_143e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const *const ExternMacro>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_ExternMacro_ptr_string, pair_const_ExternMacro_ptr_string> {
    construct_at_1a58(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c9df(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a>,
    __args: allocator_200e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_map_string_SourcePosition, pair_const_string_2a2a> {
    construct_at_92aa(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_9101(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a>,
    __args: allocator_9929,
    __args_3: *mut pair_const_string_ab2a,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_5731, pair_const_string_ab2a> {
    construct_at_abc9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_e0cf(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *const pair_const_string_const_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_f7a9(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9d58(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_f25a(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_c2a4(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_9454(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_acb3(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *mut pair_const_string_const_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_cd1b(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_621c(
    __location: *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string>,
    __args: allocator_37d1,
    __args_3: *mut basic_string<i8>,
    __args_4: *const basic_string<i8>,
) -> *mut __Cr___tree_node_c55ed<__value_type_const_string_const_string, pair_const_string_const_string> {
    construct_at_1855(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1fd5(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9>,
    __args: allocator_8968,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_3e33, pair_const_string_7ce9> {
    construct_at_6f19(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_95d3(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize>,
    __args: allocator_28b7,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_usize, pair_const_string_usize> {
    construct_at_8d8a(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_0001(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue>,
    __args: allocator_f9d7,
    __args_3: *mut pair_const_string_LocalValue,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_LocalValue, pair_const_string_LocalValue> {
    construct_at_999d(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_38cf(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol>,
    __args: allocator_e28e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Symbol, pair_const_string_Symbol> {
    construct_at_ac38(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_cbb0(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult>,
    __args: allocator_b8d9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_VisitResult, pair_const_string_VisitResult> {
    construct_at_cb05(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_f716(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    construct_at_1312(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_9b74(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    __args: allocator_4e6e,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    construct_at_55a4(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6829(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue>,
    __args: allocator_4e6e,
    __args_3: *mut pair_const_string_JsonValue,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_JsonValue, pair_const_string_JsonValue> {
    construct_at_d43c(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_2452(
    __location: *mut __Cr___tree_node_c55ed<
        __value_type_DefinitionLocation_string,
        pair_const_DefinitionLocation_string,
    >,
    __args: allocator_cbf4,
    __args_3: *mut pair_const_DefinitionLocation_string,
) -> *mut __Cr___tree_node_c55ed<__value_type_DefinitionLocation_string, pair_const_DefinitionLocation_string> {
    construct_at_f6e7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_af26(
    __location: *mut __tree_node_ebfa,
    __args: allocator<__tree_node_ebfa>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const SourceId>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_ebfa {
    construct_at_9fa7(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_fc38(
    __location: *mut __tree_node_327a,
    __args: allocator<__tree_node_327a>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const SourceId>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_327a {
    construct_at_6416(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_2f8b(
    __location: *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1>,
    __args: allocator_3a15,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*const SourceId>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_SourceId_e699, pair_const_SourceId_4ea1> {
    construct_at_077a(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_536e(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator<__tree_node_string_void_ptr>,
    __args_3: *const basic_string<i8>,
) -> *mut __tree_node_string_void_ptr {
    construct_at_3db5(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_dcb5(
    __location: *mut __tree_node_string_void_ptr,
    __args: allocator<__tree_node_string_void_ptr>,
    __args_3: *mut basic_string<i8>,
) -> *mut __tree_node_string_void_ptr {
    construct_at_841a(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_ce24(
    __location: *mut __Cr___tree_node_c55ed<CppInclude, CppInclude>,
    __args: allocator___tree_node_CppInclude_void_ptr,
    __args_3: *mut CppInclude,
) -> *mut __Cr___tree_node_c55ed<CppInclude, CppInclude> {
    construct_at_bb0f(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_function_fn_127a(
    __location: *mut __Cr_function_703b7<*mut LocationReference>,
    __args: *const __Cr_function_703b7<*mut LocationReference>,
) -> *mut __Cr_function_703b7<*mut LocationReference> {
    construct_at_function_fn_c4c5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_function_fn_6fe1(
    __location: *mut __Cr_function_703b7<*mut LocationReference>,
    __args: *mut __Cr_function_703b7<*mut LocationReference>,
) -> *mut __Cr_function_703b7<*mut LocationReference> {
    construct_at_function_fn_ec36(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_b572(
    __location: *mut __Cr_optional_15d95<*const Type>,
) -> *mut __Cr_optional_15d95<*const Type> {
    construct_at_bd31(__location)
}

#[inline]
pub unsafe fn __construct_at_c463(
    __location: *mut pair_const_fn_Symbol,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_fn_Symbol {
    construct_at_9810(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5e50(
    __location: *mut pair_61bd,
    __args: piecewise_construct_t,
    __args_3: tuple_pair_usize_Symbol_ptr_ref,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_61bd {
    construct_at_047c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1b06(
    __location: *mut pair_const_string_bool,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_bool {
    construct_at_7474(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_14c4(
    __location: *mut pair_const_string_2a2a,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_2a2a {
    construct_at_51ad(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0a1e(
    __location: *mut pair_const_string_ab2a,
    __args: *mut pair_const_string_ab2a,
) -> *mut pair_const_string_ab2a {
    construct_at_a715(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_e325(
    __location: *mut pair_const_string_const_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_const_string {
    construct_at_b8ad(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_7fc7(
    __location: *mut pair_const_string_const_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_const_string {
    construct_at_f5b4(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_8712(
    __location: *mut pair_const_string_const_string,
    __args: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    construct_at_e0c6(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_85a9(
    __location: *mut pair_const_string_const_string,
    __args: *mut basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> *mut pair_const_string_const_string {
    construct_at_8709(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_1e20(
    __location: *mut pair_const_string_usize,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_usize {
    construct_at_6ecb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1778(
    __location: *mut pair_const_string_LocalValue,
    __args: *mut pair_const_string_LocalValue,
) -> *mut pair_const_string_LocalValue {
    construct_at_8bb7(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c515(
    __location: *mut pair_const_string_Symbol,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_Symbol {
    construct_at_f666(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_1c18(
    __location: *mut pair_const_string_VisitResult,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_VisitResult {
    construct_at_0bf8(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_9a46(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_JsonValue {
    construct_at_7c55(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c487(
    __location: *mut pair_const_string_JsonValue,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_JsonValue {
    construct_at_918e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_5722(
    __location: *mut pair_const_string_JsonValue,
    __args: *mut pair_const_string_JsonValue,
) -> *mut pair_const_string_JsonValue {
    construct_at_eb48(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c120(
    __location: *mut pair<vector_const_Type_ptr, *const Type>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<vector_const_Type_ptr, *const Type> {
    construct_at_a1f5(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_c8c2(
    __location: *mut pair<vector_const_Type_ptr, *mut Callable>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<vector_const_Type_ptr, *mut Callable> {
    construct_at_1deb(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_228d(
    __location: *mut pair<*const ClassType, *mut InstanceTypeTree>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const ClassType>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const ClassType, *mut InstanceTypeTree> {
    construct_at_61a0(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_83cd(
    __location: *mut pair_const_DefinitionLocation_string,
    __args: *mut pair_const_DefinitionLocation_string,
) -> *mut pair_const_DefinitionLocation_string {
    construct_at_f787(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d367(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut *const Expression>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const Expression, *const Identifier> {
    construct_at_87c3(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_fe07(
    __location: *mut pair<*const Expression, *const Identifier>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const Expression>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<*const Expression, *const Identifier> {
    construct_at_6e5b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_a293(
    __location: *mut pair_const_ExternMacro_ptr_string,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const *const ExternMacro>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_ExternMacro_ptr_string {
    construct_at_9e67(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_961f(
    __location: *mut pair<SourceId, set_SourceId>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const SourceId>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<SourceId, set_SourceId> {
    construct_at_9591(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_da35(
    __location: *mut pair<SourceId, GlobalContext_PerFileStreams>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const SourceId>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<SourceId, GlobalContext_PerFileStreams> {
    construct_at_8d8b(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0c21(
    __location: *mut pair_const_SourceId_4ea1,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const SourceId>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_SourceId_4ea1 {
    construct_at_b27e(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_0c57(
    __location: *mut pair_const_string_const_string,
    __args: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    construct_at_070e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a181(
    __location: *mut pair_const_string_JsonValue,
    __args: *mut pair_const_string_JsonValue,
) -> *mut pair_const_string_JsonValue {
    construct_at_71e7(__location, __args)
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
    __location: *mut pair<SourcePosition, SourcePosition>,
    __args: *mut SourcePosition,
    __args_3: *mut SourcePosition,
) -> *mut pair<SourcePosition, SourcePosition> {
    construct_at_16d7(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_4d227(
    __location: *mut basic_string<i8>,
    __args: *const basic_string<i8>,
) -> *mut basic_string<i8> {
    __Cr_construct_at_string_string_ref_string_ptr_string_ptr_string_ref_35_d53eb(__location, __args)
}

#[inline]
pub unsafe fn __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_d2ad1(
    __location: *mut basic_string<i8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    __Cr_construct_at_string_string_ref_string_ptr_string_ptr_string_ref_35_802d5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_string_ptr(__location: *mut basic_string<i8>) -> *mut basic_string<i8> {
    construct_at_string_string_ptr(__location)
}

#[inline]
pub unsafe fn __construct_at_string_string_string_ptr(
    __location: *mut basic_string<i8>,
    __args: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    construct_at_string_string_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_string_string_view_string_ptr(
    __location: *mut basic_string<i8>,
    __args: basic_string_view<i8, char_traits_i8>,
) -> *mut basic_string<i8> {
    construct_at_string_string_view_string_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_4877(
    __location: *mut vector_const_Type_ptr,
    __args: *mut vector_const_Type_ptr,
) -> *mut vector_const_Type_ptr {
    construct_at_8899(__location, __args)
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
pub unsafe fn __construct_at_9fe9(
    __location: *mut Binding<LocalLabel>,
    __args: *mut BindingsManager<LocalLabel>,
    __args_3: *const i8,
    __args_4: *mut LocalLabel,
) -> *mut Binding<LocalLabel> {
    construct_at_6e3c(__location, __args, __args_3, __args_4)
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
pub unsafe fn __construct_at_26b7(__location: *mut DefinitionLocation) -> *mut DefinitionLocation {
    construct_at_6fbf(__location)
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
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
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
pub unsafe fn __construct_at_Field_Field_ref_Field_ptr(__location: *mut Field, __args: *const Field) -> *mut Field {
    construct_at_Field_Field_ref_Field_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_Field_Field_Field_ptr(__location: *mut Field, __args: *mut Field) -> *mut Field {
    construct_at_Field_Field_Field_ptr(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_ac5c(
    __location: *mut GlobalContext_KytheInlineMetadata,
    __args: *mut GlobalContext_KytheInlineMetadata,
) -> *mut GlobalContext_KytheInlineMetadata {
    construct_at_3d7b(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a3e1(
    __location: *mut ImplicitParameters,
    __args: *mut ImplicitParameters,
) -> *mut ImplicitParameters {
    construct_at_a7c1(__location, __args)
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
pub unsafe fn __construct_at_ParseResult_8387(
    __location: *mut ParseResult,
    __args: *mut ParseResult,
) -> *mut ParseResult {
    construct_at_ParseResult_cd3f(__location, __args)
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
pub unsafe fn __construct_at_c6ed(
    __location: *mut SpecializationKey<GenericType>,
    __args: *const SpecializationKey<GenericType>,
) -> *mut SpecializationKey<GenericType> {
    construct_at_f4e5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8d98(
    __location: *mut Stack<*const Type>,
    __args: *mut Stack<*const Type>,
) -> *mut Stack<*const Type> {
    construct_at_c616(__location, __args)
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
pub unsafe fn __construct_at_UnionType_ee4b(__location: *mut UnionType, __args: *mut UnionType) -> *mut UnionType {
    construct_at_UnionType_7eaa(__location, __args)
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
    __args: *mut basic_string<i8>,
    __args_3: *mut basic_string<i8>,
    __args_4: *mut basic_string<i8>,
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
    __args_3: *mut basic_string<i8>,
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

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_pair_const_fn_Symbol(__loc: *mut pair_const_fn_Symbol) {
    pair_const_fn_Symbol::__Cr_dtor_59758(__loc);
}

#[inline]
pub unsafe fn __destroy_at_d5ca(__loc: *mut pair_61bd) { pair_61bd::__Cr_dtor_67692(__loc); }

#[inline]
pub unsafe fn __destroy_at_08d9(__loc: *mut pair_const_string_2a2a) { pair_const_string_2a2a::__Cr_dtor_0d716(__loc); }

#[inline]
pub unsafe fn __destroy_at_ec1d(__loc: *mut pair_const_string_ab2a) { pair_const_string_ab2a::__Cr_dtor_22d62(__loc); }

#[inline]
pub unsafe fn __destroy_at_pair_const_string_LocalValue(__loc: *mut pair_const_string_LocalValue) {
    pair_const_string_LocalValue::__Cr_dtor_0ffc1(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_Symbol(__loc: *mut pair_const_string_Symbol) {
    pair_const_string_Symbol::__Cr_dtor_1489a(__loc);
}

#[inline]
pub unsafe fn __destroy_at_pair_const_string_VisitResult(__loc: *mut pair_const_string_VisitResult) {
    pair_const_string_VisitResult::__Cr_dtor_232fb(__loc);
}

#[inline]
pub unsafe fn __destroy_at_76f6(__loc: *mut pair<SourceId, GlobalContext_PerFileStreams>) {
    pair::<SourceId, GlobalContext_PerFileStreams>::__Cr_dtor_dc60d(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6e03(__loc: *mut pair_const_SourceId_4ea1) {
    pair_const_SourceId_4ea1::__Cr_dtor_da7b3(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_InstanceTypeTree(__loc: *mut unique_ptr_InstanceTypeTree) {
    unique_ptr_InstanceTypeTree::__Cr_dtor_4ced2(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_AggregateType(__loc: *mut unique_ptr_AggregateType) {
    unique_ptr_AggregateType::__Cr_dtor_cb5f9(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_AstNode(__loc: *mut unique_ptr_AstNode) {
    unique_ptr_AstNode::__Cr_dtor_64aae(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Binding_LocalLabel(__loc: *mut unique_ptr_Binding_LocalLabel) {
    unique_ptr_Binding_LocalLabel::__Cr_dtor_873c6(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Binding_LocalValue(__loc: *mut unique_ptr_Binding_LocalValue) {
    unique_ptr_Binding_LocalValue::__Cr_dtor_67756(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_BitFieldStructType(__loc: *mut unique_ptr_BitFieldStructType) {
    unique_ptr_BitFieldStructType::__Cr_dtor_8fe19(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Declarable(__loc: *mut unique_ptr_Declarable) {
    unique_ptr_Declarable::__Cr_dtor_e7143(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Namespace(__loc: *mut unique_ptr_Namespace) {
    unique_ptr_Namespace::__Cr_dtor_73387(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Rule(__loc: *mut unique_ptr_Rule) { unique_ptr_Rule::__Cr_dtor_d67f4(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Symbol(__loc: *mut unique_ptr_Symbol) {
    unique_ptr_Symbol::__Cr_dtor_06e74(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Type(__loc: *mut unique_ptr_Type) { unique_ptr_Type::__Cr_dtor_5ef86(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_string(__loc: *mut vector_string) { vector_string::__Cr_dtor_81355(__loc); }

#[inline]
pub unsafe fn __destroy_at_vector_Declaration_ptr(__loc: *mut vector_Declaration_ptr) {
    vector_Declaration_ptr::__Cr_dtor_29b11(__loc);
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
