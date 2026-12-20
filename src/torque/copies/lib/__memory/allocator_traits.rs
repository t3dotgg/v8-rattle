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

use crate::lib::__hash_table::{__hash_node_0906, __hash_node_2dd3, __hash_node_57fd, __hash_node_f7c6};
use crate::lib::__memory::allocator::{
    allocator, allocator_143e, allocator_200e, allocator_37d1, allocator_3a15, allocator_4e6e, allocator_574c,
    allocator_6962, allocator_9202, allocator_9929, allocator___hash_node_UnionType_void_ptr,
    allocator___tree_node_CppInclude_void_ptr, allocator_a10f, allocator_b8d9, allocator_cbf4, allocator_e28e,
    allocator_f9d7,
};
use crate::lib::__memory::allocator_traits::{
    allocator_traits, allocator_traits_6e03, allocator_traits_allocator_string, allocator_traits_d24b,
};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::lib::__optional::optional::{__Cr_optional_15d95, optional_Stack_const_Type_ptr};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__tree::{__tree_node_327a, __tree_node_ebfa};
use crate::lib::__utility::pair::{
    pair, pair_61bd, pair_GenericCallable_ptr_string, pair_const_DefinitionLocation_string,
    pair_const_ExternMacro_ptr_string, pair_const_SourceId_4ea1, pair_const_fn_Symbol, pair_const_string_2a2a,
    pair_const_string_JsonValue, pair_const_string_LocalValue, pair_const_string_Symbol, pair_const_string_VisitResult,
    pair_const_string_ab2a, pair_const_string_bool, pair_const_string_const_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::{vector_Declaration_ptr, vector_const_Type_ptr, vector_string};
use crate::lib::list::__list_node;
use crate::lib::set::set_SourceId;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_pair_usize_Symbol_ptr_ref};
use crate::src::torque::ast::{
    Annotation, ClassFieldExpression, ConditionalAnnotation, EnumDescription, EnumDescription_Entry, Expression,
    Identifier, LabelAndTypes,
};
use crate::src::torque::cfg::{Block, ControlFlowGraph};
use crate::src::torque::copies::lib::__memory::construct_at::{
    __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_d2ad1, __construct_at_0097,
    __construct_at_0866, __construct_at_0a1e, __construct_at_0c21, __construct_at_0c57, __construct_at_14c4,
    __construct_at_1778, __construct_at_1b06, __construct_at_1c18, __construct_at_228d, __construct_at_26b7,
    __construct_at_28a4, __construct_at_5722, __construct_at_5b54, __construct_at_5e50, __construct_at_62f6,
    __construct_at_7758, __construct_at_7fc7, __construct_at_83cd, __construct_at_858e, __construct_at_85a9,
    __construct_at_8621, __construct_at_8712, __construct_at_9440, __construct_at_961f, __construct_at_9a46,
    __construct_at_Annotation_4369, __construct_at_BitField_BitField_BitField_ptr, __construct_at_Block_eab7,
    __construct_at_CppInclude_97f3, __construct_at_Entry_Entry_Entry_ptr, __construct_at_Entry_string_f6a9,
    __construct_at_EnumDescription_be31, __construct_at_EnumEntry_8b4f, __construct_at_Field_Field_Field_ptr,
    __construct_at_Field_Field_ref_Field_ptr, __construct_at_JsonValue_9e37, __construct_at_LabelAndTypes_3b49,
    __construct_at_LabelDeclaration_0eec, __construct_at_LabelDeclaration_8264, __construct_at_Parameter_bf25,
    __construct_at_Parameter_string_c65b, __construct_at_ParseResult_8387, __construct_at_Signature_2997,
    __construct_at_Signature_4a74, __construct_at_TorqueMessage_46c2, __construct_at_TorqueMessage_5c49,
    __construct_at_TypeChecker_9181, __construct_at_TypeChecker_d955, __construct_at_TypeChecker_f195,
    __construct_at_UnionType_ee4b, __construct_at_VisitResult_12c1, __construct_at_VisitResult_9ae1,
    __construct_at_VisitResult_d843, __construct_at_a181, __construct_at_a293, __construct_at_ac5c,
    __construct_at_b572, __construct_at_bdde, __construct_at_c120, __construct_at_c463, __construct_at_c487,
    __construct_at_c515, __construct_at_c8c2, __construct_at_const_Type_ptr_Type_ptr_ptr, __construct_at_d367,
    __construct_at_da35, __construct_at_e325, __construct_at_fe07, __construct_at_string_string_ptr,
    __construct_at_string_string_view_string_ptr, __destroy_at_08d9, __destroy_at_6e03, __destroy_at_76f6,
    __destroy_at_Annotation, __destroy_at_BitField, __destroy_at_Block, __destroy_at_BuiltinPointerType,
    __destroy_at_ClassFieldExpression, __destroy_at_ConditionalAnnotation, __destroy_at_CppInclude, __destroy_at_Entry,
    __destroy_at_EnumDescription, __destroy_at_EnumEntry, __destroy_at_Field, __destroy_at_Instruction,
    __destroy_at_JsonValue, __destroy_at_KytheInlineMetadata, __destroy_at_LabelAndTypes,
    __destroy_at_LabelDeclaration, __destroy_at_LocationReference, __destroy_at_Parameter, __destroy_at_ParseResult,
    __destroy_at_Signature, __destroy_at_TemplateParameter, __destroy_at_TypeChecker, __destroy_at_UnionType,
    __destroy_at_VisitResult, __destroy_at_d5ca, __destroy_at_ec1d, __destroy_at_pair_const_fn_Symbol,
    __destroy_at_pair_const_string_LocalValue, __destroy_at_pair_const_string_Symbol,
    __destroy_at_pair_const_string_VisitResult, __destroy_at_unique_ptr_AggregateType, __destroy_at_unique_ptr_AstNode,
    __destroy_at_unique_ptr_Binding_LocalLabel, __destroy_at_unique_ptr_Binding_LocalValue,
    __destroy_at_unique_ptr_BitFieldStructType, __destroy_at_unique_ptr_Declarable,
    __destroy_at_unique_ptr_InstanceTypeTree, __destroy_at_unique_ptr_Namespace, __destroy_at_unique_ptr_Rule,
    __destroy_at_unique_ptr_Symbol, __destroy_at_unique_ptr_Type, __destroy_at_vector_Declaration_ptr,
    __destroy_at_vector_string,
};
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
use crate::src::torque::declarable::{Callable, ExternMacro};
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::global_context::{CppInclude, GlobalContext_KytheInlineMetadata, GlobalContext_PerFileStreams};
use crate::src::torque::implementation_visitor::LocationReference;
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, Signature, Type, TypeChecker, UnionType,
    VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

impl allocator_traits<allocator<*const Type>> {
    #[inline]
    pub unsafe fn construct_const_Type_ptr_0(p1: allocator<*const Type>, __p: *mut *const Type) {
        __construct_at_const_Type_ptr_Type_ptr_ptr(__p);
    }
}

impl allocator_traits<allocator<__hash_node_2dd3>> {
    #[inline]
    pub unsafe fn construct_9696(
        p1: allocator<__hash_node_2dd3>,
        __p: *mut pair<*const ClassType, *mut InstanceTypeTree>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *const ClassType>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_228d(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__hash_node_f7c6>> {
    #[inline]
    pub unsafe fn construct_3741(
        p1: allocator<__hash_node_f7c6>,
        __p: *mut pair<*const Expression, *const Identifier>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut *const Expression>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_d367(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_c14d(
        p1: allocator<__hash_node_f7c6>,
        __p: *mut pair<*const Expression, *const Identifier>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *const Expression>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_fe07(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_a10f> {
    #[inline]
    pub unsafe fn construct_d6af_allocator_a10f_ref(
        p1: allocator_a10f,
        __p: *mut pair_const_string_bool,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_1b06(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__hash_node_57fd>> {
    #[inline]
    pub unsafe fn construct_a594(
        p1: allocator<__hash_node_57fd>,
        __p: *mut pair<vector_const_Type_ptr, *const Type>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c120(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__hash_node_0906>> {
    #[inline]
    pub unsafe fn construct_9648(
        p1: allocator<__hash_node_0906>,
        __p: *mut pair<vector_const_Type_ptr, *mut Callable>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const vector_const_Type_ptr>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c8c2(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_9202> {
    #[inline]
    pub unsafe fn construct_e3fd(p1: allocator_9202, __p: *mut BuiltinPointerType, __args: *mut BuiltinPointerType) {
        __construct_at_5b54(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_BuiltinPointerType_0(p1: allocator_9202, __p: *mut BuiltinPointerType) {
        __destroy_at_BuiltinPointerType(__p);
    }
}

impl allocator_traits<allocator___hash_node_UnionType_void_ptr> {
    #[inline]
    pub unsafe fn construct_UnionType_UnionType_0(
        p1: allocator___hash_node_UnionType_void_ptr,
        __p: *mut UnionType,
        __args: *mut UnionType,
    ) {
        __construct_at_UnionType_ee4b(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_UnionType_0(p1: allocator___hash_node_UnionType_void_ptr, __p: *mut UnionType) {
        __destroy_at_UnionType(__p);
    }
}

impl allocator_traits_6e03 {
    #[inline]
    pub unsafe fn construct_Block_52c5(
        p1: allocator<__list_node<Block>>,
        __p: *mut Block,
        __args: *mut ControlFlowGraph,
        __args_4: usize,
        __args_5: *mut optional_Stack_const_Type_ptr,
        __args_6: *mut bool,
    ) {
        __construct_at_Block_eab7(__p, __args, __args_4, __args_5, __args_6);
    }

    #[inline]
    pub unsafe fn destroy_Block_0_allocator___list_node_Block_void_ptr_ref(
        p1: allocator<__list_node<Block>>,
        __p: *mut Block,
    ) {
        __destroy_at_Block(__p);
    }
}

impl allocator_traits<allocator_574c> {
    #[inline]
    pub unsafe fn construct_bf9e(
        p1: allocator_574c,
        __p: *mut pair_const_fn_Symbol,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const Option<unsafe fn(*mut *const i8) -> bool>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c463(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_fn_Symbol_0(p1: allocator_574c, __p: *mut pair_const_fn_Symbol) {
        __destroy_at_pair_const_fn_Symbol(__p);
    }
}

impl allocator_traits<allocator_143e> {
    #[inline]
    pub unsafe fn construct_abc0(
        p1: allocator_143e,
        __p: *mut pair_const_ExternMacro_ptr_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const *const ExternMacro>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_a293(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator_200e> {
    #[inline]
    pub unsafe fn construct_eebc(
        p1: allocator_200e,
        __p: *mut pair_const_string_2a2a,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_14c4(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_0bad(p1: allocator_200e, __p: *mut pair_const_string_2a2a) { __destroy_at_08d9(__p); }
}

impl allocator_traits<allocator_9929> {
    #[inline]
    pub unsafe fn construct_c23a(
        p1: allocator_9929,
        __p: *mut pair_const_string_ab2a,
        __args: *mut pair_const_string_ab2a,
    ) {
        __construct_at_0a1e(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_94e0(p1: allocator_9929, __p: *mut pair_const_string_ab2a) { __destroy_at_ec1d(__p); }
}

impl allocator_traits<allocator_37d1> {
    #[inline]
    pub unsafe fn construct_de5c(
        p1: allocator_37d1,
        __p: *mut pair_const_string_const_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_e325(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_e132(
        p1: allocator_37d1,
        __p: *mut pair_const_string_const_string,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_7fc7(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_b755(
        p1: allocator_37d1,
        __p: *mut pair_const_string_const_string,
        __args: *mut pair_const_string_const_string,
    ) {
        __construct_at_8712(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_39cb(
        p1: allocator_37d1,
        __p: *mut pair_const_string_const_string,
        __args: *mut basic_string<i8>,
        __args_4: *const basic_string<i8>,
    ) {
        __construct_at_85a9(__p, __args, __args_4);
    }
}

impl allocator_traits<allocator_f9d7> {
    #[inline]
    pub unsafe fn construct_7994(
        p1: allocator_f9d7,
        __p: *mut pair_const_string_LocalValue,
        __args: *mut pair_const_string_LocalValue,
    ) {
        __construct_at_1778(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_LocalValue_0(p1: allocator_f9d7, __p: *mut pair_const_string_LocalValue) {
        __destroy_at_pair_const_string_LocalValue(__p);
    }
}

impl allocator_traits<allocator_e28e> {
    #[inline]
    pub unsafe fn construct_f60d(
        p1: allocator_e28e,
        __p: *mut pair_const_string_Symbol,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c515(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_Symbol_0(p1: allocator_e28e, __p: *mut pair_const_string_Symbol) {
        __destroy_at_pair_const_string_Symbol(__p);
    }
}

impl allocator_traits<allocator_b8d9> {
    #[inline]
    pub unsafe fn construct_f9f3(
        p1: allocator_b8d9,
        __p: *mut pair_const_string_VisitResult,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_1c18(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_pair_const_string_VisitResult_0(p1: allocator_b8d9, __p: *mut pair_const_string_VisitResult) {
        __destroy_at_pair_const_string_VisitResult(__p);
    }
}

impl allocator_traits<allocator_4e6e> {
    #[inline]
    pub unsafe fn construct_eb5d(
        p1: allocator_4e6e,
        __p: *mut pair_const_string_JsonValue,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_9a46(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_c4b6(
        p1: allocator_4e6e,
        __p: *mut pair_const_string_JsonValue,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_c487(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_c6c5(
        p1: allocator_4e6e,
        __p: *mut pair_const_string_JsonValue,
        __args: *mut pair_const_string_JsonValue,
    ) {
        __construct_at_5722(__p, __args);
    }
}

impl allocator_traits<allocator_cbf4> {
    #[inline]
    pub unsafe fn construct_ef23(
        p1: allocator_cbf4,
        __p: *mut pair_const_DefinitionLocation_string,
        __args: *mut pair_const_DefinitionLocation_string,
    ) {
        __construct_at_83cd(__p, __args);
    }
}

impl allocator_traits<allocator<__tree_node_ebfa>> {
    #[inline]
    pub unsafe fn construct_9eba(
        p1: allocator<__tree_node_ebfa>,
        __p: *mut pair<SourceId, set_SourceId>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const SourceId>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_961f(__p, __args, __args_4, __args_5);
    }
}

impl allocator_traits<allocator<__tree_node_327a>> {
    #[inline]
    pub unsafe fn construct_5dd5(
        p1: allocator<__tree_node_327a>,
        __p: *mut pair<SourceId, GlobalContext_PerFileStreams>,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const SourceId>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_da35(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_0166(
        p1: allocator<__tree_node_327a>,
        __p: *mut pair<SourceId, GlobalContext_PerFileStreams>,
    ) {
        __destroy_at_76f6(__p);
    }
}

impl allocator_traits<allocator_3a15> {
    #[inline]
    pub unsafe fn construct_d60f(
        p1: allocator_3a15,
        __p: *mut pair_const_SourceId_4ea1,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*const SourceId>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_0c21(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_fe94(p1: allocator_3a15, __p: *mut pair_const_SourceId_4ea1) { __destroy_at_6e03(__p); }
}

impl allocator_traits<allocator___tree_node_CppInclude_void_ptr> {
    #[inline]
    pub unsafe fn construct_CppInclude_CppInclude_0(
        p1: allocator___tree_node_CppInclude_void_ptr,
        __p: *mut CppInclude,
        __args: *mut CppInclude,
    ) {
        __construct_at_CppInclude_97f3(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_CppInclude_0(p1: allocator___tree_node_CppInclude_void_ptr, __p: *mut CppInclude) {
        __destroy_at_CppInclude(__p);
    }
}

impl allocator_traits_d24b {
    #[inline]
    pub unsafe fn construct_optional_const_Type_ptr_0(
        p1: allocator<__Cr_optional_15d95<*const Type>>,
        __p: *mut __Cr_optional_15d95<*const Type>,
    ) {
        __construct_at_b572(__p);
    }
}

impl allocator_traits<allocator<pair_61bd>> {
    #[inline]
    pub unsafe fn construct_55c0(
        p1: allocator<pair_61bd>,
        __p: *mut pair_61bd,
        __args: piecewise_construct_t,
        __args_4: tuple_pair_usize_Symbol_ptr_ref,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_5e50(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn destroy_162c(p1: allocator<pair_61bd>, __p: *mut pair_61bd) { __destroy_at_d5ca(__p); }
}

impl allocator_traits<allocator<pair_const_string_const_string>> {
    #[inline]
    pub unsafe fn construct_da4b(
        p1: allocator<pair_const_string_const_string>,
        __p: *mut pair_const_string_const_string,
        __args: *mut pair_const_string_const_string,
    ) {
        __construct_at_0c57(__p, __args);
    }
}

impl allocator_traits<allocator<pair_const_string_JsonValue>> {
    #[inline]
    pub unsafe fn construct_4988(
        p1: allocator<pair_const_string_JsonValue>,
        __p: *mut pair_const_string_JsonValue,
        __args: *mut pair_const_string_JsonValue,
    ) {
        __construct_at_a181(__p, __args);
    }
}

impl allocator_traits<allocator<pair_GenericCallable_ptr_string>> {
    #[inline]
    pub unsafe fn construct_a5df(
        p1: allocator<pair_GenericCallable_ptr_string>,
        __p: *mut pair_GenericCallable_ptr_string,
        __args: *const pair_GenericCallable_ptr_string,
    ) {
        __construct_at_bdde(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_98b0(
        p1: allocator<pair_GenericCallable_ptr_string>,
        __p: *mut pair_GenericCallable_ptr_string,
        __args: *mut pair_GenericCallable_ptr_string,
    ) {
        __construct_at_62f6(__p, __args);
    }
}

impl allocator_traits<allocator_6962> {
    #[inline]
    pub unsafe fn construct_6350(
        p1: allocator_6962,
        __p: *mut pair<SourcePosition, SourcePosition>,
        __args: *mut SourcePosition,
        __args_4: *mut SourcePosition,
    ) {
        __construct_at_8621(__p, __args, __args_4);
    }
}

impl allocator_traits_allocator_string {
    #[inline]
    pub unsafe fn __Cr_construct_string_0_allocator_string_ref_string_ptr_361_6e5af(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
    ) {
        __construct_at_string_string_ptr(__p);
    }

    #[inline]
    pub unsafe fn __Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_8bd7b(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: *mut basic_string<i8>,
    ) {
        __Cr___construct_at_string_string_ref_string_ptr_string_ptr_string_ref_43_d2ad1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_string_string_view_0(
        p1: allocator<basic_string<i8>>,
        __p: *mut basic_string<i8>,
        __args: basic_string_view<i8, char_traits_i8>,
    ) {
        __construct_at_string_string_view_string_ptr(__p, __args);
    }
}

impl allocator_traits<allocator<Annotation>> {
    #[inline]
    pub unsafe fn construct_Annotation_Annotation_0(
        p1: allocator<Annotation>,
        __p: *mut Annotation,
        __args: *mut Annotation,
    ) {
        __construct_at_Annotation_4369(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Annotation_0(p1: allocator<Annotation>, __p: *mut Annotation) {
        __destroy_at_Annotation(__p);
    }
}

impl allocator_traits<allocator<BitField>> {
    #[inline]
    pub unsafe fn construct_BitField_BitField_0(p1: allocator<BitField>, __p: *mut BitField, __args: *mut BitField) {
        __construct_at_BitField_BitField_BitField_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_BitField_0(p1: allocator<BitField>, __p: *mut BitField) { __destroy_at_BitField(__p); }
}

impl allocator_traits<allocator<ClassFieldExpression>> {
    #[inline]
    pub unsafe fn construct_9e27(
        p1: allocator<ClassFieldExpression>,
        __p: *mut ClassFieldExpression,
        __args: *const ClassFieldExpression,
    ) {
        __construct_at_9440(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_cf45(
        p1: allocator<ClassFieldExpression>,
        __p: *mut ClassFieldExpression,
        __args: *mut ClassFieldExpression,
    ) {
        __construct_at_0866(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ClassFieldExpression_0(p1: allocator<ClassFieldExpression>, __p: *mut ClassFieldExpression) {
        __destroy_at_ClassFieldExpression(__p);
    }
}

impl allocator_traits<allocator<ConditionalAnnotation>> {
    #[inline]
    pub unsafe fn construct_021b(
        p1: allocator<ConditionalAnnotation>,
        __p: *mut ConditionalAnnotation,
        __args: *const ConditionalAnnotation,
    ) {
        __construct_at_0097(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_c359(
        p1: allocator<ConditionalAnnotation>,
        __p: *mut ConditionalAnnotation,
        __args: *mut ConditionalAnnotation,
    ) {
        __construct_at_28a4(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ConditionalAnnotation_0(
        p1: allocator<ConditionalAnnotation>,
        __p: *mut ConditionalAnnotation,
    ) {
        __destroy_at_ConditionalAnnotation(__p);
    }
}

impl allocator_traits<allocator<DefinitionLocation>> {
    #[inline]
    pub unsafe fn construct_DefinitionLocation_0(p1: allocator<DefinitionLocation>, __p: *mut DefinitionLocation) {
        __construct_at_26b7(__p);
    }
}

impl allocator_traits<allocator<EnumDescription_Entry>> {
    #[inline]
    pub unsafe fn construct_Entry_string_string_ref_0(
        p1: allocator<EnumDescription_Entry>,
        __p: *mut EnumDescription_Entry,
        __args: *mut basic_string<i8>,
        __args_4: *mut basic_string<i8>,
    ) {
        __construct_at_Entry_string_f6a9(__p, __args, __args_4);
    }

    #[inline]
    pub unsafe fn __Cr_construct_Entry_Entry_0_allocator_Entry_ref_Entry_ptr_Entry_ref_361_a46bc(
        p1: allocator<EnumDescription_Entry>,
        __p: *mut EnumDescription_Entry,
        __args: *mut EnumDescription_Entry,
    ) {
        __construct_at_Entry_Entry_Entry_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_13c71(
        p1: allocator<EnumDescription_Entry>,
        __p: *mut EnumDescription_Entry,
    ) {
        __destroy_at_Entry(__p);
    }
}

impl allocator_traits<allocator<EnumDescription>> {
    #[inline]
    pub unsafe fn construct_EnumDescription_94f3(
        p1: allocator<EnumDescription>,
        __p: *mut EnumDescription,
        __args: *mut EnumDescription,
    ) {
        __construct_at_EnumDescription_be31(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_EnumDescription_0(p1: allocator<EnumDescription>, __p: *mut EnumDescription) {
        __destroy_at_EnumDescription(__p);
    }
}

impl allocator_traits<allocator<EnumEntry>> {
    #[inline]
    pub unsafe fn construct_EnumEntry_EnumEntry_0(
        p1: allocator<EnumEntry>,
        __p: *mut EnumEntry,
        __args: *mut EnumEntry,
    ) {
        __construct_at_EnumEntry_8b4f(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_EnumEntry_0(p1: allocator<EnumEntry>, __p: *mut EnumEntry) { __destroy_at_EnumEntry(__p); }
}

impl allocator_traits<allocator<Field>> {
    #[inline]
    pub unsafe fn construct_Field_Field_ref_0(p1: allocator<Field>, __p: *mut Field, __args: *const Field) {
        __construct_at_Field_Field_ref_Field_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Field_Field_0(p1: allocator<Field>, __p: *mut Field, __args: *mut Field) {
        __construct_at_Field_Field_Field_ptr(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Field_0(p1: allocator<Field>, __p: *mut Field) { __destroy_at_Field(__p); }
}

impl allocator_traits<allocator<GlobalContext_KytheInlineMetadata>> {
    #[inline]
    pub unsafe fn construct_a497(
        p1: allocator<GlobalContext_KytheInlineMetadata>,
        __p: *mut GlobalContext_KytheInlineMetadata,
        __args: *mut GlobalContext_KytheInlineMetadata,
    ) {
        __construct_at_ac5c(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_KytheInlineMetadata_0(
        p1: allocator<GlobalContext_KytheInlineMetadata>,
        __p: *mut GlobalContext_KytheInlineMetadata,
    ) {
        __destroy_at_KytheInlineMetadata(__p);
    }
}

impl allocator_traits<allocator<LabelAndTypes>> {
    #[inline]
    pub unsafe fn construct_LabelAndTypes_LabelAndTypes_0(
        p1: allocator<LabelAndTypes>,
        __p: *mut LabelAndTypes,
        __args: *mut LabelAndTypes,
    ) {
        __construct_at_LabelAndTypes_3b49(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_LabelAndTypes_0(p1: allocator<LabelAndTypes>, __p: *mut LabelAndTypes) {
        __destroy_at_LabelAndTypes(__p);
    }
}

impl allocator_traits<allocator<LabelDeclaration>> {
    #[inline]
    pub unsafe fn construct_LabelDeclaration_109a(
        p1: allocator<LabelDeclaration>,
        __p: *mut LabelDeclaration,
        __args: *const LabelDeclaration,
    ) {
        __construct_at_LabelDeclaration_8264(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_LabelDeclaration_9a45(
        p1: allocator<LabelDeclaration>,
        __p: *mut LabelDeclaration,
        __args: *mut LabelDeclaration,
    ) {
        __construct_at_LabelDeclaration_0eec(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_LabelDeclaration_0(p1: allocator<LabelDeclaration>, __p: *mut LabelDeclaration) {
        __destroy_at_LabelDeclaration(__p);
    }
}

impl allocator_traits<allocator<LocationReference>> {
    #[inline]
    pub unsafe fn construct_7a63(
        p1: allocator<LocationReference>,
        __p: *mut LocationReference,
        __args: *const LocationReference,
    ) {
        __construct_at_7758(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_LocationReference_0(p1: allocator<LocationReference>, __p: *mut LocationReference) {
        __destroy_at_LocationReference(__p);
    }
}

impl allocator_traits<allocator<ParseResult>> {
    #[inline]
    pub unsafe fn construct_ParseResult_ParseResult_0(
        p1: allocator<ParseResult>,
        __p: *mut ParseResult,
        __args: *mut ParseResult,
    ) {
        __construct_at_ParseResult_8387(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_ParseResult_0(p1: allocator<ParseResult>, __p: *mut ParseResult) {
        __destroy_at_ParseResult(__p);
    }
}

impl allocator_traits<allocator<Signature>> {
    #[inline]
    pub unsafe fn construct_Signature_Signature_ref_0(
        p1: allocator<Signature>,
        __p: *mut Signature,
        __args: *const Signature,
    ) {
        __construct_at_Signature_4a74(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_Signature_Signature_0(
        p1: allocator<Signature>,
        __p: *mut Signature,
        __args: *mut Signature,
    ) {
        __construct_at_Signature_2997(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Signature_0(p1: allocator<Signature>, __p: *mut Signature) { __destroy_at_Signature(__p); }
}

impl allocator_traits<allocator<TorqueMessage>> {
    #[inline]
    pub unsafe fn construct_TorqueMessage_0814(
        p1: allocator<TorqueMessage>,
        __p: *mut TorqueMessage,
        __args: *const TorqueMessage,
    ) {
        __construct_at_TorqueMessage_46c2(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TorqueMessage_TorqueMessage_0(
        p1: allocator<TorqueMessage>,
        __p: *mut TorqueMessage,
        __args: *mut TorqueMessage,
    ) {
        __construct_at_TorqueMessage_5c49(__p, __args);
    }
}

impl allocator_traits<allocator<TypeChecker>> {
    #[inline]
    pub unsafe fn __Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_4281d(
        p1: allocator<TypeChecker>,
        __p: *mut TypeChecker,
        __args: *const TypeChecker,
    ) {
        __construct_at_TypeChecker_9181(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_e0b3b(
        p1: allocator<TypeChecker>,
        __p: *mut TypeChecker,
        __args: *mut TypeChecker,
    ) {
        __construct_at_TypeChecker_f195(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_TypeChecker_TypeChecker_0(
        p1: allocator<TypeChecker>,
        __p: *mut TypeChecker,
        __args: *mut TypeChecker,
    ) {
        __construct_at_TypeChecker_d955(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_TypeChecker_0(p1: allocator<TypeChecker>, __p: *mut TypeChecker) {
        __destroy_at_TypeChecker(__p);
    }
}

impl allocator_traits<allocator<VisitResult>> {
    #[inline]
    pub unsafe fn __Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_afe9c(
        p1: allocator<VisitResult>,
        __p: *mut VisitResult,
        __args: *const VisitResult,
    ) {
        __construct_at_VisitResult_d843(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_0fe2a(
        p1: allocator<VisitResult>,
        __p: *mut VisitResult,
        __args: *mut VisitResult,
    ) {
        __construct_at_VisitResult_9ae1(__p, __args);
    }

    #[inline]
    pub unsafe fn construct_VisitResult_VisitResult_0(
        p1: allocator<VisitResult>,
        __p: *mut VisitResult,
        __args: *mut VisitResult,
    ) {
        __construct_at_VisitResult_12c1(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_VisitResult_0(p1: allocator<VisitResult>, __p: *mut VisitResult) {
        __destroy_at_VisitResult(__p);
    }
}

impl allocator_traits<allocator<Function_Parameter>> {
    #[inline]
    pub unsafe fn construct_Parameter_string_string_string_0(
        p1: allocator<Function_Parameter>,
        __p: *mut Function_Parameter,
        __args: *mut basic_string<i8>,
        __args_4: *mut basic_string<i8>,
        __args_5: *mut basic_string<i8>,
    ) {
        __construct_at_Parameter_string_c65b(__p, __args, __args_4, __args_5);
    }

    #[inline]
    pub unsafe fn construct_Parameter_Parameter_0(
        p1: allocator<Function_Parameter>,
        __p: *mut Function_Parameter,
        __args: *mut Function_Parameter,
    ) {
        __construct_at_Parameter_bf25(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_Parameter_0(p1: allocator<Function_Parameter>, __p: *mut Function_Parameter) {
        __destroy_at_Parameter(__p);
    }
}

impl allocator_traits<allocator<TemplateParameter>> {
    #[inline]
    pub unsafe fn construct_c2bd(
        p1: allocator<TemplateParameter>,
        __p: *mut TemplateParameter,
        __args: *const TemplateParameter,
    ) {
        __construct_at_858e(__p, __args);
    }

    #[inline]
    pub unsafe fn destroy_TemplateParameter_0(p1: allocator<TemplateParameter>, __p: *mut TemplateParameter) {
        __destroy_at_TemplateParameter(__p);
    }
}

impl allocator_traits<allocator<JsonValue>> {
    #[inline]
    pub unsafe fn __Cr_construct_JsonValue_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_JsonValue_5e5b3(
        p1: allocator<JsonValue>,
        __p: *mut JsonValue,
        __args: *mut JsonValue,
    ) {
        __construct_at_JsonValue_9e37(__p, __args);
    }

    #[inline]
    pub unsafe fn __Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_24eee(
        p1: allocator<JsonValue>,
        __p: *mut JsonValue,
    ) {
        __destroy_at_JsonValue(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_InstanceTypeTree>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_InstanceTypeTree_0(
        p1: allocator<unique_ptr_InstanceTypeTree>,
        __p: *mut unique_ptr_InstanceTypeTree,
    ) {
        __destroy_at_unique_ptr_InstanceTypeTree(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_AggregateType>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_AggregateType_0(
        p1: allocator<unique_ptr_AggregateType>,
        __p: *mut unique_ptr_AggregateType,
    ) {
        __destroy_at_unique_ptr_AggregateType(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_AstNode>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_AstNode_0(p1: allocator<unique_ptr_AstNode>, __p: *mut unique_ptr_AstNode) {
        __destroy_at_unique_ptr_AstNode(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Binding_LocalLabel>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Binding_LocalLabel_0(
        p1: allocator<unique_ptr_Binding_LocalLabel>,
        __p: *mut unique_ptr_Binding_LocalLabel,
    ) {
        __destroy_at_unique_ptr_Binding_LocalLabel(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Binding_LocalValue>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Binding_LocalValue_0(
        p1: allocator<unique_ptr_Binding_LocalValue>,
        __p: *mut unique_ptr_Binding_LocalValue,
    ) {
        __destroy_at_unique_ptr_Binding_LocalValue(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_BitFieldStructType>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_BitFieldStructType_0(
        p1: allocator<unique_ptr_BitFieldStructType>,
        __p: *mut unique_ptr_BitFieldStructType,
    ) {
        __destroy_at_unique_ptr_BitFieldStructType(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Declarable>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Declarable_0(
        p1: allocator<unique_ptr_Declarable>,
        __p: *mut unique_ptr_Declarable,
    ) {
        __destroy_at_unique_ptr_Declarable(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Namespace>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Namespace_0(p1: allocator<unique_ptr_Namespace>, __p: *mut unique_ptr_Namespace) {
        __destroy_at_unique_ptr_Namespace(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Rule>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Rule_0(p1: allocator<unique_ptr_Rule>, __p: *mut unique_ptr_Rule) {
        __destroy_at_unique_ptr_Rule(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Symbol>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Symbol_0(p1: allocator<unique_ptr_Symbol>, __p: *mut unique_ptr_Symbol) {
        __destroy_at_unique_ptr_Symbol(__p);
    }
}

impl allocator_traits<allocator<unique_ptr_Type>> {
    #[inline]
    pub unsafe fn destroy_unique_ptr_Type_0(p1: allocator<unique_ptr_Type>, __p: *mut unique_ptr_Type) {
        __destroy_at_unique_ptr_Type(__p);
    }
}

impl allocator_traits<allocator<vector_string>> {
    #[inline]
    pub unsafe fn destroy_vector_string_0(p1: allocator<vector_string>, __p: *mut vector_string) {
        __destroy_at_vector_string(__p);
    }
}

impl allocator_traits<allocator<vector_Declaration_ptr>> {
    #[inline]
    pub unsafe fn destroy_vector_Declaration_ptr_0(
        p1: allocator<vector_Declaration_ptr>,
        __p: *mut vector_Declaration_ptr,
    ) {
        __destroy_at_vector_Declaration_ptr(__p);
    }
}

impl allocator_traits<allocator<Instruction>> {
    #[inline]
    pub unsafe fn destroy_Instruction_0(p1: allocator<Instruction>, __p: *mut Instruction) {
        __destroy_at_Instruction(__p);
    }
}
