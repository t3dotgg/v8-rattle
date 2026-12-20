//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_eq_strong_ordering__CmpUnspecifiedParam_82742, weak_ordering,
};
use crate::lib::__compare::synth_three_way::{Lambda, __synth_three_way_};
use crate::lib::__hash_table::{
    __hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_iterator_0c20, __hash_iterator_3a45,
    __hash_iterator___hash_node_string_void_ptr_ptr,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__tree::{
    __tree_const_iterator_string_3d7e, __tree_end_node___tree_node_base_void_ptr_ptr, __tree_iterator_846b,
    __tree_iterator_98de, __tree_iterator_string_d3f1, __tree_node_base_void_ptr,
};
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{
    __get_pair_0, __get_pair_1, pair_0ef7, pair_3654, pair_36a0, pair_44d5, pair_4f21, pair_552f, pair_737e, pair_9d8a,
    pair_9f05, pair_c7ea, pair_const_string_ptr_be35, pair_const_string_string, pair_const_string_usize,
    pair_const_usize_usize, pair_e210, pair_e9ac, pair_i32_i32, pair_string_ptr_bool,
    pair_string_ptr_ptr_string_ptr_ptr, pair_string_ptr_string_ptr, pair_string_string, pair_usize_usize,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::map::__map_iterator_5ad6;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, tuple};
use crate::lib::unordered_map::__hash_map_iterator_6810;
use crate::src::torque::ast::{
    AnnotationParameter, BitFieldStructDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration,
    Expression, GenericParameter, Identifier, Statement, TypeExpression,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__hash_table::{
    __hash_const_iterator_3e32, __hash_const_iterator_670a, __hash_const_iterator_a7c4, __hash_const_iterator_b533,
    __hash_const_iterator_ed97, __hash_iterator_0065, __hash_iterator_0522, __hash_iterator_0631, __hash_iterator_315b,
    __hash_iterator_3747, __hash_iterator_5131, __hash_iterator_6f78, __hash_iterator_7c45, __hash_iterator_8302,
    __hash_iterator_8e6d, __hash_iterator_95b4, __hash_iterator_b6d1, __hash_iterator_c822, __hash_iterator_d432,
    __hash_iterator_e2d2, __hash_iterator_ee00, __hash_iterator_fd2b, __hash_iterator_ffa9,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::reverse_iterator_ExternMacro_ptr_ptr;
use crate::src::torque::copies::lib::__iterator::wrap_iter::__wrap_iter_ExternMacro_ptr_ptr;
use crate::src::torque::copies::lib::__memory::unique_ptr::unique_ptr_InstanceTypeTree;
use crate::src::torque::copies::lib::__optional::optional::{
    optional_Binding_LocalLabel_ptr, optional_Binding_LocalValue_ptr,
};
use crate::src::torque::copies::lib::__tree::{
    __Cr___tree_iterator_0cf1_a0cf1, __Cr___tree_iterator_0cf1_e0cf1, __tree_const_iterator_78d3,
    __tree_const_iterator_CppInclude_d6fb, __tree_const_iterator_SourceId_0310,
    __tree_const_iterator_const_Item_ptr_8a12, __tree_const_iterator_const_Type_ptr_01d5, __tree_iterator_00c8,
    __tree_iterator_0c0b, __tree_iterator_1821, __tree_iterator_1bd3, __tree_iterator_2608, __tree_iterator_29fc,
    __tree_iterator_346a, __tree_iterator_34c1, __tree_iterator_3813, __tree_iterator_40c8, __tree_iterator_8cab,
    __tree_iterator_9871, __tree_iterator_9fe8, __tree_iterator_CppInclude_d1b0, __tree_iterator_SourceId_d191,
    __tree_iterator_a6cf, __tree_iterator_b06b, __tree_iterator_b180, __tree_iterator_bffd,
    __tree_iterator_const_Item_ptr_7124, __tree_iterator_const_Type_ptr_52c6, __tree_iterator_da91,
    __tree_iterator_e890, __tree_iterator_ec79, __tree_iterator_f613,
};
use crate::src::torque::copies::lib::__vector::vector::{
    vector_Declarable_ptr, vector_c912, vector_const_ExternMacro_ptr, vector_const_Type_ptr,
};
use crate::src::torque::copies::lib::map::{
    JsonObject, __map_iterator_0624, __map_iterator_12ae, __map_iterator_1ac8, __map_iterator_264a,
    __map_iterator_2a5f, __map_iterator_34e9, __map_iterator_3929, __map_iterator_866e, __map_iterator_a78b,
    map_string_SourcePosition,
};
use crate::src::torque::copies::lib::set::{set_SourceId, set_SourcePosition, set_const_Item_ptr};
use crate::src::torque::copies::lib::tuple::{
    __Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_0c7ed,
    __Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_b3884,
    __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead, __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd,
    __Cr_tuple_Expression_ptr_ref_1ab56, __Cr_tuple_Expression_ptr_ref_be346, get_0_ClassType_ptr_ref,
    get_0_ExternMacro_ptr_ref, get_0_SourceId_ref, get_0_fn_ref, get_0_pair_usize_Symbol_ptr_ref,
    get_0_vector_const_Type_ptr_ref, tuple_ClassType_ptr_ref, tuple_ExternMacro_ptr_ref, tuple_SourceId_ref,
    tuple_fn_ref, tuple_pair_usize_Symbol_ptr_ref, tuple_vector_const_Type_ptr_ref,
};
use crate::src::torque::copies::lib::unordered_map::{
    __hash_map_iterator_4d12, __hash_map_iterator_6826, __hash_map_iterator_7da3, __hash_map_iterator_ec17,
};
use crate::src::torque::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator, raw_hash_set_e039_iterator,
};
use crate::src::torque::cpp_builder::TemplateParameter;
use crate::src::torque::declarable::{Callable, Declarable, ExternMacro, GenericCallable, TorqueMacro, Value};
use crate::src::torque::earley_parser::{Item, Symbol};
use crate::src::torque::global_context::GlobalContext_PerFileStreams;
use crate::src::torque::implementation_visitor::{Binding_LocalLabel, LocalValue};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::PublishDiagnosticsNotification;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::types::{
    AggregateType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Type, TypeChecker, VisitResult,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_3ea02 {
    pub first: raw_hash_set_e039_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_9a942 {
    pub first: raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_fn_Symbol {
    pub first: Option<unsafe fn(*mut *const i8) -> bool>,
    pub second: Symbol,
}

impl rt::Destroy for pair_const_fn_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_fn_Symbol) { pair_const_fn_Symbol::dtor(this) }
}

impl pair_const_fn_Symbol {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Symbol::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_i32_0c2c {
    pub first: i32,
    pub second: unique_ptr_InstanceTypeTree,
}

impl pair_const_i32_0c2c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_InstanceTypeTree::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3b92 {
    pub first: *mut *const JsonObject,
    pub second: *mut *const JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a154 {
    pub first: *const *const JsonObject,
    pub second: *const *const JsonObject,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_61bd {
    pub first: pair_usize_Symbol_ptr,
    pub second: set_const_Item_ptr,
}

impl rt::Destroy for pair_61bd {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_61bd) { pair_61bd::dtor(this) }
}

impl pair_61bd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_const_Item_ptr::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e239 {
    pub first: *const pair_GenericCallable_ptr_string,
    pub second: *const pair_GenericCallable_ptr_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_bool {
    pub first: string,
    pub second: bool,
}

impl rt::Destroy for pair_const_string_bool {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_bool) { pair_const_string_bool::dtor(this) }
}

impl pair_const_string_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_8989 {
    pub first: string,
    pub second: *const JsonObject,
}

impl pair_const_string_8989 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_61c3 {
    pub first: string,
    pub second: *const AggregateType,
}

impl rt::Destroy for pair_const_string_61c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_61c3) { pair_const_string_61c3::dtor(this) }
}

impl pair_const_string_61c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_const_ClassType_ptr {
    pub first: string,
    pub second: *const ClassType,
}

impl rt::Destroy for pair_const_string_const_ClassType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_const_ClassType_ptr) {
        pair_const_string_const_ClassType_ptr::dtor(this)
    }
}

impl pair_const_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_2a2a {
    pub first: string,
    pub second: map_string_SourcePosition,
}

impl rt::Destroy for pair_const_string_2a2a {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_2a2a) { pair_const_string_2a2a::dtor(this) }
}

impl pair_const_string_2a2a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_SourcePosition::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_5287 {
    pub first: string,
    pub second: optional_Binding_LocalLabel_ptr,
}

impl rt::Destroy for pair_const_string_5287 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_5287) { pair_const_string_5287::dtor(this) }
}

impl pair_const_string_5287 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_0af9 {
    pub first: string,
    pub second: optional_Binding_LocalValue_ptr,
}

impl rt::Destroy for pair_const_string_0af9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_0af9) { pair_const_string_0af9::dtor(this) }
}

impl pair_const_string_0af9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_ab2a {
    pub first: string,
    pub second: pair_d14d,
}

impl rt::Destroy for pair_const_string_ab2a {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_ab2a) { pair_const_string_ab2a::dtor(this) }
}

impl pair_const_string_ab2a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        pair_d14d::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_7ce9 {
    pub first: string,
    pub second: vector_const_ExternMacro_ptr,
}

impl rt::Destroy for pair_const_string_7ce9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_7ce9) { pair_const_string_7ce9::dtor(this) }
}

impl pair_const_string_7ce9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_const_ExternMacro_ptr::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_b4f6 {
    pub first: string,
    pub second: vector_Declarable_ptr,
}

impl rt::Destroy for pair_const_string_b4f6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_b4f6) { pair_const_string_b4f6::dtor(this) }
}

impl pair_const_string_b4f6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Declarable_ptr::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

impl rt::Destroy for pair_const_string_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_usize) { pair_const_string_usize::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_3e97 {
    pub first: string,
    pub second: *mut BitFieldStructDeclaration,
}

impl pair_const_string_3e97 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_LocalValue {
    pub first: string,
    pub second: LocalValue,
}

impl rt::Destroy for pair_const_string_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_LocalValue) { pair_const_string_LocalValue::dtor(this) }
}

impl pair_const_string_LocalValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        LocalValue::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_SourceId {
    pub first: string,
    pub second: SourceId,
}

impl pair_const_string_SourceId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_SourcePosition {
    pub first: string,
    pub second: SourcePosition,
}

impl pair_const_string_SourcePosition {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_Symbol {
    pub first: string,
    pub second: Symbol,
}

impl rt::Destroy for pair_const_string_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_Symbol) { pair_const_string_Symbol::dtor(this) }
}

impl pair_const_string_Symbol {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Symbol::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_VisitResult {
    pub first: string,
    pub second: VisitResult,
}

impl rt::Destroy for pair_const_string_VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_VisitResult) { pair_const_string_VisitResult::dtor(this) }
}

impl pair_const_string_VisitResult {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        VisitResult::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_JsonValue {
    pub first: string,
    pub second: JsonValue,
}

impl rt::Destroy for pair_const_string_JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_string_JsonValue) { pair_const_string_JsonValue::dtor(this) }
}

impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JsonValue::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b889 {
    pub first: vector_const_Type_ptr,
    pub second: *const Type,
}

impl rt::Destroy for pair_b889 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_b889) { pair_b889::dtor(this) }
}

impl pair_b889 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_const_Type_ptr::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f69b {
    pub first: vector_const_Type_ptr,
    pub second: *mut Callable,
}

impl rt::Destroy for pair_f69b {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_f69b) { pair_f69b::dtor(this) }
}

impl pair_f69b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_const_Type_ptr::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9072 {
    pub first: *const ClassFieldExpression,
    pub second: *const ClassFieldExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0c4a {
    pub first: *const ClassType,
    pub second: *mut InstanceTypeTree,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c525 {
    pub first: *const ConditionalAnnotation,
    pub second: *const ConditionalAnnotation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Declarable_ptr_usize_df493 {
    pub first: *const Declarable,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Declarable_ptr_usize_3b261 {
    pub first: *const Declarable,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_70a7 {
    pub first: *const DefinitionLocation,
    pub second: *const DefinitionLocation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_DefinitionLocation_string {
    pub first: DefinitionLocation,
    pub second: string,
}

impl pair_const_DefinitionLocation_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a1ab {
    pub first: *const Expression,
    pub second: *const Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_702d {
    pub first: *mut *const ExternMacro,
    pub second: *mut *const ExternMacro,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ExternMacro_ptr_ptr_isize {
    pub first: *mut *const ExternMacro,
    pub second: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_ExternMacro_ptr_string {
    pub first: *const ExternMacro,
    pub second: string,
}

impl rt::Destroy for pair_const_ExternMacro_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_ExternMacro_ptr_string) { pair_const_ExternMacro_ptr_string::dtor(this) }
}

impl pair_const_ExternMacro_ptr_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Field_ptr_const_Field_ptr {
    pub first: *const Field,
    pub second: *const Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Field_ptr_usize_5a304 {
    pub first: *const Field,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Field_ptr_2a5b {
    pub first: *const Field,
    pub second: set_SourcePosition,
}

impl pair_const_Field_ptr_2a5b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_SourcePosition::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Field_ptr_usize_6cb85 {
    pub first: *const Field,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d4bd {
    pub first: *const GenericParameter,
    pub second: *const GenericParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f8b1 {
    pub first: *const LabelDeclaration,
    pub second: *const LabelDeclaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c59f {
    pub first: *const SourceId,
    pub second: *const SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_SourceId_set_SourceId {
    pub first: SourceId,
    pub second: set_SourceId,
}

impl rt::Destroy for pair_const_SourceId_set_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_SourceId_set_SourceId) { pair_const_SourceId_set_SourceId::dtor(this) }
}

impl pair_const_SourceId_set_SourceId {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { set_SourceId::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_SourceId_10c5 {
    pub first: SourceId,
    pub second: vector_c912,
}

impl rt::Destroy for pair_const_SourceId_10c5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_SourceId_10c5) { pair_const_SourceId_10c5::dtor(this) }
}

impl pair_const_SourceId_10c5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_c912::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_SourceId_0463 {
    pub first: SourceId,
    pub second: vector_Declarable_ptr,
}

impl rt::Destroy for pair_const_SourceId_0463 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_SourceId_0463) { pair_const_SourceId_0463::dtor(this) }
}

impl pair_const_SourceId_0463 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Declarable_ptr::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_SourceId_PerFileStreams {
    pub first: SourceId,
    pub second: GlobalContext_PerFileStreams,
}

impl rt::Destroy for pair_const_SourceId_PerFileStreams {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_SourceId_PerFileStreams) { pair_const_SourceId_PerFileStreams::dtor(this) }
}

impl pair_const_SourceId_PerFileStreams {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GlobalContext_PerFileStreams::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_SourceId_4ea1 {
    pub first: SourceId,
    pub second: PublishDiagnosticsNotification,
}

impl rt::Destroy for pair_const_SourceId_4ea1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_const_SourceId_4ea1) { pair_const_SourceId_4ea1::dtor(this) }
}

impl pair_const_SourceId_4ea1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { PublishDiagnosticsNotification::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Type_ptr_ptr_Type_ptr_ptr {
    pub first: *mut *const Type,
    pub second: *mut *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4d08 {
    pub first: *const *const Type,
    pub second: *const *const Type,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_97e8 {
    pub first: *const TypeChecker,
    pub second: *const TypeChecker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Value_ptr_usize_4884e {
    pub first: *const Value,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Value_ptr_usize_c6b82 {
    pub first: *const Value,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c570 {
    pub first: *const VisitResult,
    pub second: *const VisitResult,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_66cb {
    pub first: *const TemplateParameter,
    pub second: *const TemplateParameter,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_i32_unique_ptr_InstanceTypeTree {
    pub first: i32,
    pub second: unique_ptr_InstanceTypeTree,
}

impl rt::Destroy for pair_i32_unique_ptr_InstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_i32_unique_ptr_InstanceTypeTree) {
        pair_i32_unique_ptr_InstanceTypeTree::dtor(this)
    }
}

impl pair_i32_unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_InstanceTypeTree::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_56d7 {
    pub first: __hash_const_iterator_a7c4,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f75e {
    pub first: __hash_const_iterator_b533,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2ebd {
    pub first: __hash_const_iterator_ed97,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5765 {
    pub first: __hash_const_iterator_3e32,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_512a {
    pub first: __hash_const_iterator_670a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0c65 {
    pub first: __hash_iterator_b6d1,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a6d0 {
    pub first: __hash_iterator_ee00,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2054 {
    pub first: __hash_iterator_0522,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e2c0 {
    pub first: __hash_iterator_7c45,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d765 {
    pub first: __hash_iterator_5131,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7c13 {
    pub first: __hash_iterator_e2d2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2f16 {
    pub first: __hash_iterator_6f78,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_35fc {
    pub first: __hash_iterator_8302,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d8d9 {
    pub first: __hash_iterator_3747,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_06fa {
    pub first: __hash_iterator_d432,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4b48 {
    pub first: __hash_iterator_8e6d,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d049 {
    pub first: __hash_iterator_0631,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d459 {
    pub first: __hash_iterator_fd2b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2246 {
    pub first: __hash_iterator_315b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_00ca {
    pub first: __hash_iterator_95b4,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_594f {
    pub first: __hash_iterator_c822,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_98b4 {
    pub first: __hash_iterator_ffa9,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3795 {
    pub first: __hash_iterator_0065,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_53d5 {
    pub first: __hash_map_iterator_6826,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_774d {
    pub first: __hash_map_iterator_7da3,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ff8d {
    pub first: __hash_map_iterator_ec17,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e235 {
    pub first: __hash_map_iterator_4d12,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_99d0 {
    pub first: __map_iterator_34e9,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ddf2 {
    pub first: __map_iterator_1ac8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5042 {
    pub first: __map_iterator_12ae,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fcb5 {
    pub first: __map_iterator_a78b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c128 {
    pub first: __map_iterator_866e,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_26ba {
    pub first: __map_iterator_0624,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d6d5 {
    pub first: __map_iterator_264a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_13c7 {
    pub first: __map_iterator_2a5f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fe2e {
    pub first: __map_iterator_3929,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f945 {
    pub first: __tree_const_iterator_const_Item_ptr_8a12,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fd9f {
    pub first: __tree_const_iterator_const_Type_ptr_01d5,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3cc8 {
    pub first: __tree_const_iterator_78d3,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_00cc {
    pub first: __tree_const_iterator_CppInclude_d6fb,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_93e9 {
    pub first: __tree_const_iterator_SourceId_0310,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3732 {
    pub first: __tree_iterator_const_Item_ptr_7124,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4677 {
    pub first: __tree_iterator_const_Type_ptr_52c6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3ef2 {
    pub first: __tree_iterator_b180,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c991 {
    pub first: __Cr___tree_iterator_0cf1_a0cf1,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c608 {
    pub first: __tree_iterator_e890,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ebeb {
    pub first: __tree_iterator_346a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_121b {
    pub first: __tree_iterator_40c8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0490 {
    pub first: __tree_iterator_ec79,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3d2f {
    pub first: __tree_iterator_29fc,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c46d {
    pub first: __tree_iterator_34c1,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_42be {
    pub first: __tree_iterator_9871,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3c96 {
    pub first: __tree_iterator_9fe8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3131 {
    pub first: __tree_iterator_f613,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d200 {
    pub first: __tree_iterator_bffd,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_83db {
    pub first: __tree_iterator_a6cf,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d53f {
    pub first: __tree_iterator_b06b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2a40 {
    pub first: __tree_iterator_1821,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9ba9 {
    pub first: __tree_iterator_3813,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0de8 {
    pub first: __Cr___tree_iterator_0cf1_e0cf1,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bd38 {
    pub first: __tree_iterator_2608,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b503 {
    pub first: __tree_iterator_0c0b,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6861 {
    pub first: __tree_iterator_8cab,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ba15 {
    pub first: __tree_iterator_00c8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d9be {
    pub first: __tree_iterator_da91,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d238 {
    pub first: __tree_iterator_1bd3,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1cda {
    pub first: __tree_iterator_CppInclude_d1b0,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e04f {
    pub first: __tree_iterator_SourceId_d191,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f4d0 {
    pub first: __wrap_iter_ExternMacro_ptr_ptr,
    pub second: __wrap_iter_ExternMacro_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a8b9 {
    pub first: *mut *mut pair_61bd,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_df3e {
    pub first: reverse_iterator_ExternMacro_ptr_ptr,
    pub second: reverse_iterator_ExternMacro_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_883d {
    pub first: reverse_iterator___wrap_iter_string_ptr,
    pub second: reverse_iterator___wrap_iter_string_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_JsonValue {
    pub first: string,
    pub second: JsonValue,
}

impl rt::Destroy for pair_string_JsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_string_JsonValue) { pair_string_JsonValue::dtor(this) }
}

impl pair_string_JsonValue {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        JsonValue::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_view_const_i8_ptr {
    pub first: string_view,
    pub second: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_usize_Symbol_ptr {
    pub first: usize,
    pub second: *mut Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e64d {
    pub first: *mut InstanceTypeTree,
    pub second: unique_ptr_InstanceTypeTree,
}

impl rt::Destroy for pair_e64d {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_e64d) { pair_e64d::dtor(this) }
}

impl pair_e64d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_InstanceTypeTree::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4759 {
    pub first: *mut InstanceTypeTree,
    pub second: unique_ptr_InstanceTypeTree,
}

impl pair_4759 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_InstanceTypeTree::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d14d {
    pub first: AnnotationParameter,
    pub second: SourcePosition,
}

impl rt::Destroy for pair_d14d {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_d14d) { pair_d14d::dtor(this) }
}

impl pair_d14d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { AnnotationParameter::dtor(&raw mut (*this).first); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fb50 {
    pub first: *const *mut Binding_LocalLabel,
    pub second: *const *mut Binding_LocalLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5f4b {
    pub first: *mut *mut *mut Block,
    pub second: *mut *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Block_ptr_ptr_Block_ptr_ptr {
    pub first: *mut *mut Block,
    pub second: *mut *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ef85 {
    pub first: *const *mut Block,
    pub second: *const *mut Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Callable_ptr_usize {
    pub first: *mut Callable,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Callable_ptr_usize {
    pub first: *mut Callable,
    pub second: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9ff0 {
    pub first: *const *mut Declarable,
    pub second: *const *mut Declarable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fc89 {
    pub first: *mut *mut Declaration,
    pub second: *mut *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a085 {
    pub first: *const *mut Declaration,
    pub second: *const *mut Declaration,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_DefinitionLocation_string {
    pub first: DefinitionLocation,
    pub second: string,
}

impl rt::Destroy for pair_DefinitionLocation_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_DefinitionLocation_string) { pair_DefinitionLocation_string::dtor(this) }
}

impl pair_DefinitionLocation_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4ab9 {
    pub first: *const *mut Expression,
    pub second: *const *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Field_ptr_Field_ptr {
    pub first: *mut Field,
    pub second: *mut Field,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_GenericCallable_ptr_string {
    pub first: *mut GenericCallable,
    pub second: string,
}

impl rt::Destroy for pair_GenericCallable_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair_GenericCallable_ptr_string) { pair_GenericCallable_ptr_string::dtor(this) }
}

impl pair_GenericCallable_ptr_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6343 {
    pub first: *mut *mut Identifier,
    pub second: *mut *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ddbf {
    pub first: *const *mut Identifier,
    pub second: *const *mut Identifier,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Instruction_ptr_Instruction_ptr {
    pub first: *mut Instruction,
    pub second: *mut Instruction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Item_ptr_ptr_bool {
    pub first: *mut *mut Item,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ObjectSlotKind_ptr_bool {
    pub first: *mut ObjectSlotKind,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_SourcePosition_SourcePosition {
    pub first: SourcePosition,
    pub second: SourcePosition,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f071 {
    pub first: *const *mut Statement,
    pub second: *const *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8f2c {
    pub first: *const *mut Symbol,
    pub second: *const *mut Symbol,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TorqueMacro_ptr_SourceId {
    pub first: *mut TorqueMacro,
    pub second: SourceId,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_TypeChecker_ptr_TypeChecker_ptr {
    pub first: *mut TypeChecker,
    pub second: *mut TypeChecker,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7ef4 {
    pub first: *const *mut TypeExpression,
    pub second: *const *mut TypeExpression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_VisitResult_ptr_VisitResult_ptr {
    pub first: *mut VisitResult,
    pub second: *mut VisitResult,
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_const_string_string_ref_1e429(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, &raw const (*p1).second);
    }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_string_string_ref_9bff2(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, &raw const (*p1).second);
    }
}

impl pair_d14d {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_d14d_ref_6dfc7(this: *mut Self, p1: *const Self) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_8320a(&raw mut (*this).first, &raw const (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_GenericCallable_ptr_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_GenericCallable_ptr_string_ref_582c0(this: *mut Self, p1: *const Self) {
        (*this).first = (*p1).first;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, &raw const (*p1).second);
    }
}

impl pair_const_string_ab2a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        pair_d14d::__Cr_ctor_pair_d14d_ref_0d3d1(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_const_string_string_ref_4f9d5(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_const_string_LocalValue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        LocalValue::torque_ctor_LocalValue_ref_7c69e(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_string_string_ref_10cf6(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_string_JsonValue {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        JsonValue::ctor_JsonValue_ref(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_d14d {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_d14d_ref_0d3d1(this: *mut Self, p1: *mut Self) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_89cdd(&raw mut (*this).first, &raw mut (*p1).first);
        (*this).second = (*p1).second;
    }
}

impl pair_GenericCallable_ptr_string {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_GenericCallable_ptr_string_ref_11a3e(this: *mut Self, p1: *mut Self) {
        (*this).first = (*p1).first;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn ctor_07d9(this: *mut Self) {
        string::ctor(&raw mut (*this).first);
        string::ctor(&raw mut (*this).second);
    }
}

impl pair_string_JsonValue {
    #[inline]
    pub unsafe fn ctor_431e(this: *mut Self) {
        string::ctor(&raw mut (*this).first);
        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_ab2a {
    #[inline]
    pub unsafe fn ctor_a1fb(this: *mut Self, __t1: *const string, __t2: *const pair_d14d) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __t1);
        pair_d14d::__Cr_ctor_pair_d14d_ref_6dfc7(&raw mut (*this).second, __t2);
    }
}

impl pair_ExternMacro_ptr_ptr_isize {
    #[inline]
    pub unsafe fn new_fc45(__t1: *mut *const ExternMacro, __t2: isize) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_DefinitionLocation_string {
    #[inline]
    pub unsafe fn ctor_beae(this: *mut Self, __t1: *const DefinitionLocation, __t2: *const string) {
        (*this).first = *__t1;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __t2);
    }
}

impl __Cr_pair_iterator_bool_3ea02 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_e039_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_9a942 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(
        __u1: raw_hash_set_NodeHashSetPolicy_Item_hash_Item_iterator,
        __u2: bool,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3b92 {
    #[inline]
    pub unsafe fn new_6bda(__u1: *mut *const JsonObject, __u2: *mut *const JsonObject) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a154 {
    #[inline]
    pub unsafe fn new_0736(__u1: *const *const JsonObject, __u2: *const *const JsonObject) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0ef7 {
    #[inline]
    pub unsafe fn new_af72(__u1: *const pair_string_string, __u2: *const pair_string_string) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e239 {
    #[inline]
    pub unsafe fn new_72d5(
        __u1: *const pair_GenericCallable_ptr_string,
        __u2: *const pair_GenericCallable_ptr_string,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_string_ptr_be35 {
    #[inline]
    pub unsafe fn new_const_string_ptr_7d76(__u1: *const string, __u2: *const string) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_string_8989 {
    #[inline]
    pub unsafe fn ctor_string_ref_30fd(this: *mut Self, __u1: *const string, __u2: *mut *const JsonObject) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn ctor_string_ref_73af(this: *mut Self, __u1: *mut string, __u2: *mut *const JsonObject) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_e4e40(
        this: *mut Self,
        __u1: *const [i8; 16],
        __u2: *const [i8; 7],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_ddb6d(
        this: *mut Self,
        __u1: *const [i8; 21],
        __u2: *const [i8; 6],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_11b04(
        this: *mut Self,
        __u1: *const [i8; 6],
        __u2: *const [i8; 5],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_57c9b(
        this: *mut Self,
        __u1: *const [i8; 6],
        __u2: *const [i8; 6],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_b44e4(
        this: *mut Self,
        __u1: *const [i8; 7],
        __u2: *const [i8; 6],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_7e8b0(
        this: *mut Self,
        __u1: *const [i8; 8],
        __u2: *const [i8; 7],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_b7e87(
        this: *mut Self,
        __u1: *const [i8; 8],
        __u2: *const [i8; 8],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_08847(
        this: *mut Self,
        __u1: *const [i8; 9],
        __u2: *const [i8; 8],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_7bc95(
        this: *mut Self,
        __u1: *mut string,
        __u2: *const string,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_string_ref_0_string_ref_string_ref_155_66183(
        this: *mut Self,
        __u1: *mut string,
        __u2: *mut string,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }
}

impl pair_const_string_3e97 {
    #[inline]
    pub unsafe fn ctor_string_ref_251e(
        this: *mut Self,
        __u1: *const string,
        __u2: *mut *mut BitFieldStructDeclaration,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn ctor_string_ref_df46(this: *mut Self, __u1: *mut string, __u2: *mut *mut BitFieldStructDeclaration) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_const_string_LocalValue {
    #[inline]
    pub unsafe fn ctor_string_ref_LocalValue_0(this: *mut Self, __u1: *const string, __u2: *mut LocalValue) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        LocalValue::torque_ctor_LocalValue_ref_7c69e(&raw mut (*this).second, __u2);
    }
}

impl pair_const_string_SourceId {
    #[inline]
    pub unsafe fn ctor_string_ref_SourceId_0(this: *mut Self, __u1: *mut string, __u2: *mut SourceId) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_const_string_SourcePosition {
    #[inline]
    pub unsafe fn ctor_string_ref_SourcePosition_0(this: *mut Self, __u1: *const string, __u2: *mut SourcePosition) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_9072 {
    #[inline]
    pub unsafe fn new_9997(__u1: *const ClassFieldExpression, __u2: *const ClassFieldExpression) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c525 {
    #[inline]
    pub unsafe fn new_5e30(__u1: *const ConditionalAnnotation, __u2: *const ConditionalAnnotation) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_Declarable_ptr_usize_df493 {
    #[inline]
    pub unsafe fn new_Declarable_ptr_ref_usize_ref_0(__u1: *const Declarable, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_70a7 {
    #[inline]
    pub unsafe fn new_babd(__u1: *const DefinitionLocation, __u2: *const DefinitionLocation) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_702d {
    #[inline]
    pub unsafe fn new_29e5(__u1: *mut *const ExternMacro, __u2: *mut *const ExternMacro) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_Field_ptr_const_Field_ptr {
    #[inline]
    pub unsafe fn new_const_Field_ptr_3a5c(__u1: *const Field, __u2: *const Field) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_Field_ptr_usize_5a304 {
    #[inline]
    pub unsafe fn new_Field_ptr_ref_usize_ref_0(__u1: *const Field, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d4bd {
    #[inline]
    pub unsafe fn new_fe32(__u1: *const GenericParameter, __u2: *const GenericParameter) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f8b1 {
    #[inline]
    pub unsafe fn new_9219(__u1: *const LabelDeclaration, __u2: *const LabelDeclaration) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c59f {
    #[inline]
    pub unsafe fn new_9b38(__u1: *const SourceId, __u2: *const SourceId) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_Type_ptr_ptr_Type_ptr_ptr {
    #[inline]
    pub unsafe fn new_Type_ptr_ptr_Type_ptr_ptr_0(__u1: *mut *const Type, __u2: *mut *const Type) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4d08 {
    #[inline]
    pub unsafe fn new_73d5(__u1: *const *const Type, __u2: *const *const Type) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_97e8 {
    #[inline]
    pub unsafe fn new_d81e(__u1: *const TypeChecker, __u2: *const TypeChecker) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_Value_ptr_usize_4884e {
    #[inline]
    pub unsafe fn new_Value_ptr_ref_usize_ref_0(__u1: *const Value, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c570 {
    #[inline]
    pub unsafe fn new_875b(__u1: *const VisitResult, __u2: *const VisitResult) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_66cb {
    #[inline]
    pub unsafe fn new_5822(__u1: *const TemplateParameter, __u2: *const TemplateParameter) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i32_ref_i32_ref_0_i32_ref_i32_ref_155_b2c55(__u1: i32, __u2: i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_i32_unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn new_i32_ref_c9b0(__u1: i32, __u2: *mut unique_ptr_InstanceTypeTree) -> Self {
        Self { first: __u1, second: unique_ptr_InstanceTypeTree::new(__u2) }
    }
}

impl pair_0c65 {
    #[inline]
    pub unsafe fn new_228c(__u1: __hash_iterator_b6d1, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_a6d0 {
    #[inline]
    pub unsafe fn new_d46c(__u1: __hash_iterator_ee00, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_2054 {
    #[inline]
    pub unsafe fn new_f6f4(__u1: __hash_iterator_0522, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e2c0 {
    #[inline]
    pub unsafe fn new_3711(__u1: __hash_iterator_7c45, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d765 {
    #[inline]
    pub unsafe fn new_5cad(__u1: __hash_iterator_5131, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_7c13 {
    #[inline]
    pub unsafe fn new_d66c(__u1: __hash_iterator_e2d2, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_2f16 {
    #[inline]
    pub unsafe fn new_762b(__u1: __hash_iterator_6f78, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_35fc {
    #[inline]
    pub unsafe fn new_1a4f(__u1: __hash_iterator_8302, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d8d9 {
    #[inline]
    pub unsafe fn new_ced9(__u1: __hash_iterator_3747, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_06fa {
    #[inline]
    pub unsafe fn new_b02d(__u1: __hash_iterator_d432, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_9d8a {
    #[inline]
    pub unsafe fn new_e4d4(__u1: __hash_iterator_0c20, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4b48 {
    #[inline]
    pub unsafe fn new_df30(__u1: __hash_iterator_8e6d, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d049 {
    #[inline]
    pub unsafe fn new_2545(__u1: __hash_iterator_0631, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d459 {
    #[inline]
    pub unsafe fn new_11fe(__u1: __hash_iterator_fd2b, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_2246 {
    #[inline]
    pub unsafe fn new_ff04(__u1: __hash_iterator_315b, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e9ac {
    #[inline]
    pub unsafe fn new_eb1a(__u1: __hash_iterator_3a45, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_00ca {
    #[inline]
    pub unsafe fn new_623c(__u1: __hash_iterator_95b4, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_737e {
    #[inline]
    pub unsafe fn new_dccb(__u1: __hash_iterator___hash_node_string_void_ptr_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_594f {
    #[inline]
    pub unsafe fn new_ad2a(__u1: __hash_iterator_c822, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_98b4 {
    #[inline]
    pub unsafe fn new_b7e2(__u1: __hash_iterator_ffa9, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_3795 {
    #[inline]
    pub unsafe fn new_9cd1(__u1: __hash_iterator_0065, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_552f {
    #[inline]
    pub unsafe fn new_542c(
        __u1: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __u2: *mut *mut __tree_node_base_void_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_d702(
        __u1: *mut __tree_end_node___tree_node_base_void_ptr_ptr,
        __u2: *mut *mut __tree_node_base_void_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3732 {
    #[inline]
    pub unsafe fn new_08c6(__u1: __tree_iterator_const_Item_ptr_7124, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4677 {
    #[inline]
    pub unsafe fn new_4f96(__u1: __tree_iterator_const_Type_ptr_52c6, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3ef2 {
    #[inline]
    pub unsafe fn new_18a0(__u1: __tree_iterator_b180, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_c991 {
    #[inline]
    pub unsafe fn new_f07f(__u1: __Cr___tree_iterator_0cf1_a0cf1, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c608 {
    #[inline]
    pub unsafe fn new_ee5d(__u1: __tree_iterator_e890, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_ebeb {
    #[inline]
    pub unsafe fn new_1de6(__u1: __tree_iterator_346a, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_121b {
    #[inline]
    pub unsafe fn new_5e20(__u1: __tree_iterator_40c8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_0490 {
    #[inline]
    pub unsafe fn new_80e4(__u1: __tree_iterator_ec79, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_3d2f {
    #[inline]
    pub unsafe fn new_13a7(__u1: __tree_iterator_29fc, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_4f21 {
    #[inline]
    pub unsafe fn new_ecb1(__u1: __tree_iterator_98de, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_c46d {
    #[inline]
    pub unsafe fn new_4399(__u1: __tree_iterator_34c1, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e210 {
    #[inline]
    pub unsafe fn new_54f0(__u1: __tree_iterator_846b, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_42be {
    #[inline]
    pub unsafe fn new_5334(__u1: __tree_iterator_9871, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_3c96 {
    #[inline]
    pub unsafe fn new_2e6c(__u1: __tree_iterator_9fe8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_3131 {
    #[inline]
    pub unsafe fn new_8402(__u1: __tree_iterator_f613, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d200 {
    #[inline]
    pub unsafe fn new_049c(__u1: __tree_iterator_bffd, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_83db {
    #[inline]
    pub unsafe fn new_c4c8(__u1: __tree_iterator_a6cf, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d53f {
    #[inline]
    pub unsafe fn new_e9d6(__u1: __tree_iterator_b06b, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_2a40 {
    #[inline]
    pub unsafe fn new_d141(__u1: __tree_iterator_1821, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_9ba9 {
    #[inline]
    pub unsafe fn new_391b(__u1: __tree_iterator_3813, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_0de8 {
    #[inline]
    pub unsafe fn new_9d0e(__u1: __Cr___tree_iterator_0cf1_e0cf1, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bd38 {
    #[inline]
    pub unsafe fn new_bd80(__u1: __tree_iterator_2608, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_b503 {
    #[inline]
    pub unsafe fn new_49d1(__u1: __tree_iterator_0c0b, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_6861 {
    #[inline]
    pub unsafe fn new_12cb(__u1: __tree_iterator_8cab, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_ba15 {
    #[inline]
    pub unsafe fn new_d113(__u1: __tree_iterator_00c8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d9be {
    #[inline]
    pub unsafe fn new_3cf3(__u1: __tree_iterator_da91, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d238 {
    #[inline]
    pub unsafe fn new_fd11(__u1: __tree_iterator_1bd3, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_44d5 {
    #[inline]
    pub unsafe fn new_aa00(__u1: __tree_iterator_string_d3f1, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1cda {
    #[inline]
    pub unsafe fn new_d6ff(__u1: __tree_iterator_CppInclude_d1b0, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_e04f {
    #[inline]
    pub unsafe fn new_8969(__u1: __tree_iterator_SourceId_d191, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f4d0 {
    #[inline]
    pub unsafe fn new_b12b(__u1: __wrap_iter_ExternMacro_ptr_ptr, __u2: __wrap_iter_ExternMacro_ptr_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_6453(__u1: __wrap_iter_ExternMacro_ptr_ptr, __u2: __wrap_iter_ExternMacro_ptr_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a8b9 {
    #[inline]
    pub unsafe fn new_93df(__u1: *mut *mut pair_61bd, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }

    #[inline]
    pub unsafe fn new_5e63(__u1: *mut *mut pair_61bd, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_df3e {
    #[inline]
    pub unsafe fn new_cbfc(
        __u1: reverse_iterator_ExternMacro_ptr_ptr,
        __u2: reverse_iterator_ExternMacro_ptr_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_883d {
    #[inline]
    pub unsafe fn new_b4f6(
        __u1: reverse_iterator___wrap_iter_string_ptr,
        __u2: reverse_iterator___wrap_iter_string_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_ptr_ptr_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ptr_string_ptr_ptr_0_string_ptr_ptr_ref_string_ptr_ptr_ref_155_44624(
        __u1: *mut *mut string,
        __u2: *mut *mut string,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_ptr_bool {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ref_bool_ref_0_string_ptr_ref_bool_ref_155_96b73(
        __u1: *mut string,
        __u2: bool,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_ptr_string_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_string_ptr_0_string_ptr_ref_string_ptr_ref_155_7a33d(
        __u1: *mut string,
        __u2: *mut string,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_e61f5(
        this: *mut Self,
        __u1: *const [i8; 3],
        __u2: *const [i8; 10],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_fde24(
        this: *mut Self,
        __u1: *const [i8; 7],
        __u2: *const [i8; 24],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn ctor_string_ref_i8_array_ref_0(this: *mut Self, __u1: *const string, __u2: *const [i8; 24]) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn ctor_string_i8_array_ref_0(this: *mut Self, __u1: *mut string, __u2: *const [i8; 27]) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_string_0_string_ref_string_ref_155_5b61c(
        this: *mut Self,
        __u1: *mut string,
        __u2: *mut string,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, __u2);
    }
}

impl pair_usize_usize {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_usize_ref_0_usize_ref_usize_ref_155_7c5d0(__u1: usize, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_usize_Symbol_ptr {
    #[inline]
    pub unsafe fn new_usize_ref_Symbol_ptr_ref_0(__u1: usize, __u2: *mut Symbol) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_usize_Symbol_ptr_0(__u1: usize, __u2: *mut Symbol) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e64d {
    #[inline]
    pub unsafe fn new_d211(__u1: *mut InstanceTypeTree, __u2: *mut unique_ptr_InstanceTypeTree) -> Self {
        Self { first: __u1, second: unique_ptr_InstanceTypeTree::new(__u2) }
    }
}

impl pair_d14d {
    #[inline]
    pub unsafe fn ctor_329b(this: *mut Self, __u1: *const AnnotationParameter, __u2: *mut SourcePosition) {
        AnnotationParameter::torque_ctor_AnnotationParameter_ref_8320a(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_fb50 {
    #[inline]
    pub unsafe fn new_bd87(__u1: *const *mut Binding_LocalLabel, __u2: *const *mut Binding_LocalLabel) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5f4b {
    #[inline]
    pub unsafe fn new_b32b(__u1: *mut *mut *mut Block, __u2: *mut *mut *mut Block) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Block_ptr_ptr_Block_ptr_ptr {
    #[inline]
    pub unsafe fn new_Block_ptr_ptr_Block_ptr_ptr_0(__u1: *mut *mut Block, __u2: *mut *mut Block) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ef85 {
    #[inline]
    pub unsafe fn new_047f(__u1: *const *mut Block, __u2: *const *mut Block) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Callable_ptr_usize {
    #[inline]
    pub unsafe fn new_Callable_ptr_ref_usize_ref_0(__u1: *mut Callable, __u2: usize) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9ff0 {
    #[inline]
    pub unsafe fn new_60c0(__u1: *const *mut Declarable, __u2: *const *mut Declarable) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fc89 {
    #[inline]
    pub unsafe fn new_ae47(__u1: *mut *mut Declaration, __u2: *mut *mut Declaration) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a085 {
    #[inline]
    pub unsafe fn new_b1ee(__u1: *const *mut Declaration, __u2: *const *mut Declaration) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_DefinitionLocation_string {
    #[inline]
    pub unsafe fn ctor_DefinitionLocation_ref_string_0(
        this: *mut Self,
        __u1: *const DefinitionLocation,
        __u2: *mut string,
    ) {
        (*this).first = *__u1;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, __u2);
    }
}

impl pair_4ab9 {
    #[inline]
    pub unsafe fn new_7872(__u1: *const *mut Expression, __u2: *const *mut Expression) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Field_ptr_Field_ptr {
    #[inline]
    pub unsafe fn new_Field_ptr_Field_ptr_0(__u1: *mut Field, __u2: *mut Field) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_GenericCallable_ptr_string {
    #[inline]
    pub unsafe fn ctor_c76b(this: *mut Self, __u1: *mut GenericCallable, __u2: *const string) {
        (*this).first = __u1;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }
}

impl pair_6343 {
    #[inline]
    pub unsafe fn new_57b0(__u1: *mut *mut Identifier, __u2: *mut *mut Identifier) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ddbf {
    #[inline]
    pub unsafe fn new_f724(__u1: *const *mut Identifier, __u2: *const *mut Identifier) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Instruction_ptr_Instruction_ptr {
    #[inline]
    pub unsafe fn new_Instruction_ptr_6e5c(__u1: *mut Instruction, __u2: *mut Instruction) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Item_ptr_ptr_bool {
    #[inline]
    pub unsafe fn new_Item_ptr_ptr_ref_bool_0(__u1: *mut *mut Item, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Item_ptr_ptr_bool_0(__u1: *mut *mut Item, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ObjectSlotKind_ptr_bool {
    #[inline]
    pub unsafe fn new_7377(__u1: *mut ObjectSlotKind, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_SourcePosition_SourcePosition {
    #[inline]
    pub unsafe fn new_f021(__u1: *mut SourcePosition, __u2: *mut SourcePosition) -> Self {
        Self { first: *__u1, second: *__u2 }
    }
}

impl pair_f071 {
    #[inline]
    pub unsafe fn new_fb92(__u1: *const *mut Statement, __u2: *const *mut Statement) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8f2c {
    #[inline]
    pub unsafe fn new_3236(__u1: *const *mut Symbol, __u2: *const *mut Symbol) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_TorqueMacro_ptr_SourceId {
    #[inline]
    pub unsafe fn new_a423(__u1: *mut TorqueMacro, __u2: SourceId) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_TypeChecker_ptr_TypeChecker_ptr {
    #[inline]
    pub unsafe fn new_TypeChecker_ptr_42d8(__u1: *mut TypeChecker, __u2: *mut TypeChecker) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7ef4 {
    #[inline]
    pub unsafe fn new_e890(__u1: *const *mut TypeExpression, __u2: *const *mut TypeExpression) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_VisitResult_ptr_VisitResult_ptr {
    #[inline]
    pub unsafe fn new_VisitResult_ptr_71b3(__u1: *mut VisitResult, __u2: *mut VisitResult) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_i32_0c2c {
    #[inline]
    pub unsafe fn new_i32_5174(__p: *mut pair_i32_unique_ptr_InstanceTypeTree) -> Self {
        Self { first: (*__p).first, second: unique_ptr_InstanceTypeTree::new(&raw mut (*__p).second) }
    }
}

impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn ctor_string_JsonValue_0(this: *mut Self, __p: *mut pair_string_JsonValue) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*__p).first);
        JsonValue::ctor_JsonValue_ref(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_usize_usize {
    #[inline]
    pub unsafe fn new_usize_usize_0(__p: pair_usize_usize) -> Self { Self { first: __p.first, second: __p.second } }
}

impl __Cr_pair_const_Declarable_ptr_usize_3b261 {
    #[inline]
    pub unsafe fn new_const_Declarable_ptr_usize_0(__p: __Cr_pair_const_Declarable_ptr_usize_df493) -> Self {
        Self { first: __p.first, second: __p.second }
    }
}

impl pair_const_DefinitionLocation_string {
    #[inline]
    pub unsafe fn ctor_DefinitionLocation_string_0(this: *mut Self, __p: *mut pair_DefinitionLocation_string) {
        (*this).first = (*__p).first;
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl __Cr_pair_const_Field_ptr_usize_6cb85 {
    #[inline]
    pub unsafe fn new_const_Field_ptr_usize_0(__p: __Cr_pair_const_Field_ptr_usize_5a304) -> Self {
        Self { first: __p.first, second: __p.second }
    }
}

impl __Cr_pair_const_Value_ptr_usize_c6b82 {
    #[inline]
    pub unsafe fn new_const_Value_ptr_usize_0(__p: __Cr_pair_const_Value_ptr_usize_4884e) -> Self {
        Self { first: __p.first, second: __p.second }
    }
}

impl pair_56d7 {
    #[inline]
    pub unsafe fn new_6360(__p: pair_0c65) -> Self {
        Self { first: __hash_const_iterator_a7c4::new(__p.first), second: __p.second }
    }
}

impl pair_f75e {
    #[inline]
    pub unsafe fn new_55c4(__p: pair_a6d0) -> Self {
        Self { first: __hash_const_iterator_b533::new(__p.first), second: __p.second }
    }
}

impl pair_9f05 {
    #[inline]
    pub unsafe fn new_a983(__p: pair_737e) -> Self {
        Self { first: __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_iterator___hash_node_string_void_ptr_ptr_ed0bb(__p.first), second: __p.second }
    }
}

impl pair_2ebd {
    #[inline]
    pub unsafe fn new_9b9e(__p: pair_594f) -> Self {
        Self { first: __hash_const_iterator_ed97::new(__p.first), second: __p.second }
    }
}

impl pair_5765 {
    #[inline]
    pub unsafe fn new_35dc(__p: pair_98b4) -> Self {
        Self { first: __hash_const_iterator_3e32::new(__p.first), second: __p.second }
    }
}

impl pair_512a {
    #[inline]
    pub unsafe fn new_650c(__p: pair_3795) -> Self {
        Self { first: __hash_const_iterator_670a::new(__p.first), second: __p.second }
    }
}

impl pair_53d5 {
    #[inline]
    pub unsafe fn new_f33b(__p: pair_e2c0) -> Self {
        Self { first: __hash_map_iterator_6826::new(__p.first), second: __p.second }
    }
}

impl pair_774d {
    #[inline]
    pub unsafe fn new_f1f4(__p: pair_7c13) -> Self {
        Self { first: __hash_map_iterator_7da3::new(__p.first), second: __p.second }
    }
}

impl pair_ff8d {
    #[inline]
    pub unsafe fn new_a040(__p: pair_2f16) -> Self {
        Self { first: __hash_map_iterator_ec17::new(__p.first), second: __p.second }
    }
}

impl pair_c7ea {
    #[inline]
    pub unsafe fn new_46c6(__p: pair_e9ac) -> Self {
        Self { first: __hash_map_iterator_6810::__Cr_new___hash_iterator_3a45_2e67c(__p.first), second: __p.second }
    }
}

impl pair_e235 {
    #[inline]
    pub unsafe fn new_c8a9(__p: pair_00ca) -> Self {
        Self { first: __hash_map_iterator_4d12::new(__p.first), second: __p.second }
    }
}

impl pair_99d0 {
    #[inline]
    pub unsafe fn new_af0c(__p: pair_c608) -> Self {
        Self { first: __map_iterator_34e9::new(__p.first), second: __p.second }
    }
}

impl pair_ddf2 {
    #[inline]
    pub unsafe fn new_4280(__p: pair_3d2f) -> Self {
        Self { first: __map_iterator_1ac8::new(__p.first), second: __p.second }
    }
}

impl pair_36a0 {
    #[inline]
    pub unsafe fn new_1039(__p: pair_4f21) -> Self {
        Self { first: __map_iterator_5ad6::__Cr_new___tree_iterator_98de_b53b4(__p.first), second: __p.second }
    }
}

impl pair_5042 {
    #[inline]
    pub unsafe fn new_5adb(__p: pair_42be) -> Self {
        Self { first: __map_iterator_12ae::new(__p.first), second: __p.second }
    }
}

impl pair_fcb5 {
    #[inline]
    pub unsafe fn new_b660(__p: pair_3c96) -> Self {
        Self { first: __map_iterator_a78b::new(__p.first), second: __p.second }
    }
}

impl pair_c128 {
    #[inline]
    pub unsafe fn new_9af6(__p: pair_3131) -> Self {
        Self { first: __map_iterator_866e::new(__p.first), second: __p.second }
    }
}

impl pair_26ba {
    #[inline]
    pub unsafe fn new_2c9f(__p: pair_d200) -> Self {
        Self { first: __map_iterator_0624::new(__p.first), second: __p.second }
    }
}

impl pair_d6d5 {
    #[inline]
    pub unsafe fn new_4d57(__p: pair_2a40) -> Self {
        Self { first: __map_iterator_264a::new(__p.first), second: __p.second }
    }
}

impl pair_13c7 {
    #[inline]
    pub unsafe fn new_5499(__p: pair_9ba9) -> Self {
        Self { first: __map_iterator_2a5f::new(__p.first), second: __p.second }
    }
}

impl pair_fe2e {
    #[inline]
    pub unsafe fn new_8aac(__p: pair_0de8) -> Self {
        Self { first: __map_iterator_3929::new(__p.first), second: __p.second }
    }
}

impl pair_f945 {
    #[inline]
    pub unsafe fn new_18e5(__p: pair_3732) -> Self {
        Self { first: __tree_const_iterator_const_Item_ptr_8a12::new(__p.first), second: __p.second }
    }
}

impl pair_fd9f {
    #[inline]
    pub unsafe fn new_e91d(__p: pair_4677) -> Self {
        Self { first: __tree_const_iterator_const_Type_ptr_01d5::new(__p.first), second: __p.second }
    }
}

impl pair_3cc8 {
    #[inline]
    pub unsafe fn new_2f02(__p: pair_d238) -> Self {
        Self { first: __tree_const_iterator_78d3::new(__p.first), second: __p.second }
    }
}

impl pair_3654 {
    #[inline]
    pub unsafe fn new_037c(__p: pair_44d5) -> Self {
        Self {
            first: __tree_const_iterator_string_3d7e::__Cr_new___tree_iterator_string_d3f1_49ad2(__p.first),
            second: __p.second,
        }
    }
}

impl pair_00cc {
    #[inline]
    pub unsafe fn new_ba52(__p: pair_1cda) -> Self {
        Self { first: __tree_const_iterator_CppInclude_d6fb::new(__p.first), second: __p.second }
    }
}

impl pair_93e9 {
    #[inline]
    pub unsafe fn new_babe(__p: pair_e04f) -> Self {
        Self { first: __tree_const_iterator_SourceId_0310::new(__p.first), second: __p.second }
    }
}

impl pair_4759 {
    #[inline]
    pub unsafe fn new_7c9f(__p: *mut pair_e64d) -> Self {
        Self { first: (*__p).first, second: unique_ptr_InstanceTypeTree::new(&raw mut (*__p).second) }
    }
}

impl pair_const_Callable_ptr_usize {
    #[inline]
    pub unsafe fn new_Callable_ptr_usize_0(__p: pair_Callable_ptr_usize) -> Self {
        Self { first: __p.first, second: __p.second }
    }
}

impl pair_const_fn_Symbol {
    #[inline]
    pub unsafe fn new_fn_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_fn_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_fn_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_61bd {
    #[inline]
    pub unsafe fn ctor_pair_usize_Symbol_ptr_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_pair_usize_Symbol_ptr_ref,
        __second_args: tuple,
    ) {
        Self::ctor_pair_usize_Symbol_ptr_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_bool {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_61c3 {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_2a2a {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_5287 {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_0af9 {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_83de5(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_f2d26(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_90e46(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_e3fc1(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_7ce9 {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_b4f6 {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_f95f8(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_6ea55(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_Symbol {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_VisitResult {
    #[inline]
    pub unsafe fn ctor_string_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::ctor_string_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_be8e2(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_b9ffe(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_7b13a(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_cecfa(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_b889 {
    #[inline]
    pub unsafe fn ctor_vector_const_Type_ptr_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_vector_const_Type_ptr_ref,
        __second_args: tuple,
    ) {
        Self::ctor_vector_const_Type_ptr_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_f69b {
    #[inline]
    pub unsafe fn ctor_vector_const_Type_ptr_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_vector_const_Type_ptr_ref,
        __second_args: tuple,
    ) {
        Self::ctor_vector_const_Type_ptr_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_0c4a {
    #[inline]
    pub unsafe fn new_ClassType_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_ClassType_ptr_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_ClassType_ptr_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_a1ab {
    #[inline]
    pub unsafe fn __Cr_new_Expression_ptr_ref_piecewise_construct_t_tuple_Expression_ptr_ref__baf5f(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_Expression_ptr_ref_1ab56,
        __second_args: tuple,
    ) -> Self {
        Self::__Cr_new_Expression_ptr_ref_0_piecewise_construct_t_tuple_Expression_ptr_ref__1cad6(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }

    #[inline]
    pub unsafe fn __Cr_new_Expression_ptr_ref_piecewise_construct_t_tuple_Expression_ptr_ref__c62d1(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_Expression_ptr_ref_be346,
        __second_args: tuple,
    ) -> Self {
        Self::__Cr_new_Expression_ptr_ref_0_piecewise_construct_t_tuple_Expression_ptr_ref__16e08(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_ExternMacro_ptr_string {
    #[inline]
    pub unsafe fn ctor_ExternMacro_ptr_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_ExternMacro_ptr_ref,
        __second_args: tuple,
    ) {
        Self::ctor_ExternMacro_ptr_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_SourceId_set_SourceId {
    #[inline]
    pub unsafe fn ctor_SourceId_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_SourceId_ref,
        __second_args: tuple,
    ) {
        Self::ctor_SourceId_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_SourceId_10c5 {
    #[inline]
    pub unsafe fn new_SourceId_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_SourceId_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_SourceId_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_SourceId_0463 {
    #[inline]
    pub unsafe fn new_SourceId_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_SourceId_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_SourceId_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_SourceId_PerFileStreams {
    #[inline]
    pub unsafe fn ctor_SourceId_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_SourceId_ref,
        __second_args: tuple,
    ) {
        Self::ctor_SourceId_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_SourceId_4ea1 {
    #[inline]
    pub unsafe fn ctor_SourceId_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_SourceId_ref,
        __second_args: tuple,
    ) {
        Self::ctor_SourceId_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_i32_i32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_pair_i32_i32_ref_92b4e(this: *mut Self, __p: *const Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_pair_string_string_ref_ae216(this: *mut Self, __p: *mut Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).first, &raw mut (*__p).first);
        string::__Cr_op_assign_string_ref_7549b(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl pair_const_fn_Symbol {
    #[inline]
    pub unsafe fn new_fn_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_fn_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_fn_ref(__first_args), second: Symbol::new() }
    }
}

impl pair_61bd {
    #[inline]
    pub unsafe fn ctor_pair_usize_Symbol_ptr_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_pair_usize_Symbol_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *get_0_pair_usize_Symbol_ptr_ref(__first_args);
        set_const_Item_ptr::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_bool {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead(__first_args),
        );
        (*this).second = false;
    }
}

impl pair_const_string_61c3 {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = std::ptr::null::<AggregateType>();
    }
}

impl pair_const_string_const_ClassType_ptr {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = std::ptr::null::<ClassType>();
    }
}

impl pair_const_string_2a2a {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        map_string_SourcePosition::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_5287 {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = optional_Binding_LocalLabel_ptr::new();
    }
}

impl pair_const_string_0af9 {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = optional_Binding_LocalValue_ptr::new();
    }
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_f2d26(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        string::ctor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_e3fc1(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead(__first_args),
        );
        string::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_7ce9 {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = vector_const_ExternMacro_ptr::new();
    }
}

impl pair_const_string_b4f6 {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = vector_Declarable_ptr::new();
    }
}

impl pair_const_string_usize {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_6ea55(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = 0;
    }
}

impl pair_const_string_Symbol {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = Symbol::new();
    }
}

impl pair_const_string_VisitResult {
    #[inline]
    pub unsafe fn ctor_string_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = VisitResult::new();
    }
}

impl pair_const_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_b9ffe(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_3e9f0,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_366d5(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_a3ccd(__first_args),
        );
        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::ctor(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_cecfa(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(
            &raw mut (*this).first,
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_29ead(__first_args),
        );
        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::ctor(&raw mut (*this).second);
    }
}

impl pair_b889 {
    #[inline]
    pub unsafe fn ctor_vector_const_Type_ptr_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_vector_const_Type_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
            &raw mut (*this).first,
            get_0_vector_const_Type_ptr_ref(__first_args),
        );
        (*this).second = std::ptr::null::<Type>();
    }
}

impl pair_f69b {
    #[inline]
    pub unsafe fn ctor_vector_const_Type_ptr_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_vector_const_Type_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        vector_const_Type_ptr::ctor_vector_const_Type_ptr_ref(
            &raw mut (*this).first,
            get_0_vector_const_Type_ptr_ref(__first_args),
        );
        (*this).second = std::ptr::null_mut::<Callable>();
    }
}

impl pair_0c4a {
    #[inline]
    pub unsafe fn new_ClassType_ptr_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_ClassType_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_ClassType_ptr_ref(__first_args), second: std::ptr::null_mut::<InstanceTypeTree>() }
    }
}

impl pair_a1ab {
    #[inline]
    pub unsafe fn __Cr_new_Expression_ptr_ref_0_piecewise_construct_t_tuple_Expression_ptr_ref__1cad6(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_Expression_ptr_ref_1ab56,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_0c7ed(__first_args),
            second: std::ptr::null::<Identifier>(),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_Expression_ptr_ref_0_piecewise_construct_t_tuple_Expression_ptr_ref__16e08(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_Expression_ptr_ref_be346,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_Expression_ptr_ref_tuple_Expression_ptr_ref_ref_1086_b3884(__first_args),
            second: std::ptr::null::<Identifier>(),
        }
    }
}

impl pair_const_ExternMacro_ptr_string {
    #[inline]
    pub unsafe fn ctor_ExternMacro_ptr_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_ExternMacro_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *get_0_ExternMacro_ptr_ref(__first_args);
        string::ctor(&raw mut (*this).second);
    }
}

impl pair_const_SourceId_set_SourceId {
    #[inline]
    pub unsafe fn ctor_SourceId_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_SourceId_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *get_0_SourceId_ref(__first_args);
        set_SourceId::ctor(&raw mut (*this).second);
    }
}

impl pair_const_SourceId_10c5 {
    #[inline]
    pub unsafe fn new_SourceId_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_SourceId_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_SourceId_ref(__first_args), second: vector_c912::new() }
    }
}

impl pair_const_SourceId_0463 {
    #[inline]
    pub unsafe fn new_SourceId_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_SourceId_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_SourceId_ref(__first_args), second: vector_Declarable_ptr::new() }
    }
}

impl pair_const_SourceId_PerFileStreams {
    #[inline]
    pub unsafe fn ctor_SourceId_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_SourceId_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *get_0_SourceId_ref(__first_args);
        GlobalContext_PerFileStreams::ctor(&raw mut (*this).second);
    }
}

impl pair_const_SourceId_4ea1 {
    #[inline]
    pub unsafe fn ctor_SourceId_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_SourceId_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *get_0_SourceId_ref(__first_args);
        PublishDiagnosticsNotification::ctor(&raw mut (*this).second);
    }
}

#[inline]
pub unsafe fn op_eq_usize_Symbol_ptr_3289(__x: pair_usize_Symbol_ptr, __y: pair_usize_Symbol_ptr) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn op_cmp_TorqueMacro_ptr_8c0f(
    __x: pair_TorqueMacro_ptr_SourceId,
    __y: pair_TorqueMacro_ptr_SourceId,
) -> weak_ordering {
    let c = Lambda::call_TorqueMacro_ptr_TorqueMacro_ptr(__synth_three_way_.p(), __x.first, __y.first);
    if !__Cr_op_eq_strong_ordering__CmpUnspecifiedParam_82742(c, _CmpUnspecifiedParam { _empty: 0 }) {
        return c.__Cr_to_weak_ordering_const_c8a8d();
    }
    Lambda::call_SourceId_SourceId(__synth_three_way_.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn make_pair_Declarable_ptr_ref_usize_ref(
    __t1: *const Declarable,
    __t2: usize,
) -> __Cr_pair_const_Declarable_ptr_usize_df493 {
    __Cr_pair_const_Declarable_ptr_usize_df493::new_Declarable_ptr_ref_usize_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_7d56(
    ret: *mut pair_DefinitionLocation_string,
    __t1: *const DefinitionLocation,
    __t2: *const string,
) {
    pair_DefinitionLocation_string::ctor_beae(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_DefinitionLocation_ref_string(
    ret: *mut pair_DefinitionLocation_string,
    __t1: *const DefinitionLocation,
    __t2: *mut string,
) {
    pair_DefinitionLocation_string::ctor_DefinitionLocation_ref_string_0(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_Field_ptr_ref_usize_ref(
    __t1: *const Field,
    __t2: usize,
) -> __Cr_pair_const_Field_ptr_usize_5a304 {
    __Cr_pair_const_Field_ptr_usize_5a304::new_Field_ptr_ref_usize_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_Value_ptr_ref_usize_ref(
    __t1: *const Value,
    __t2: usize,
) -> __Cr_pair_const_Value_ptr_usize_4884e {
    __Cr_pair_const_Value_ptr_usize_4884e::new_Value_ptr_ref_usize_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i32_ref_i32_ref(__t1: i32, __t2: i32) -> pair_i32_i32 {
    pair_i32_i32::__Cr_new_i32_ref_i32_ref_0_i32_ref_i32_ref_155_b2c55(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_i32_ref_4ce3(
    __t1: i32,
    __t2: *mut unique_ptr_InstanceTypeTree,
) -> pair_i32_unique_ptr_InstanceTypeTree {
    pair_i32_unique_ptr_InstanceTypeTree::new_i32_ref_c9b0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_string_ptr_ref_bool_ref(__t1: *mut string, __t2: bool) -> pair_string_ptr_bool {
    pair_string_ptr_bool::__Cr_new_string_ptr_ref_bool_ref_0_string_ptr_ref_bool_ref_155_96b73(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_string_string(ret: *mut pair_string_string, __t1: *mut string, __t2: *mut string) {
    pair_string_string::__Cr_ctor_string_string_0_string_ref_string_ref_155_5b61c(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_usize_ref_usize_ref(__t1: usize, __t2: usize) -> pair_usize_usize {
    pair_usize_usize::__Cr_new_usize_ref_usize_ref_0_usize_ref_usize_ref_155_7c5d0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_1f63(__t1: *mut InstanceTypeTree, __t2: *mut unique_ptr_InstanceTypeTree) -> pair_e64d {
    pair_e64d::new_d211(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_Callable_ptr_ref_usize_ref(__t1: *mut Callable, __t2: usize) -> pair_Callable_ptr_usize {
    pair_Callable_ptr_usize::new_Callable_ptr_ref_usize_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_bc82(
    ret: *mut pair_GenericCallable_ptr_string,
    __t1: *mut GenericCallable,
    __t2: *const string,
) {
    pair_GenericCallable_ptr_string::ctor_c76b(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_ObjectSlotKind_ptr_ref_bool_ref(
    __t1: *mut ObjectSlotKind,
    __t2: bool,
) -> pair_ObjectSlotKind_ptr_bool {
    pair_ObjectSlotKind_ptr_bool::new_7377(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_TorqueMacro_ptr_ref_SourceId_ref(
    __t1: *mut TorqueMacro,
    __t2: SourceId,
) -> pair_TorqueMacro_ptr_SourceId {
    pair_TorqueMacro_ptr_SourceId::new_a423(__t1, __t2)
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn get_const_string_704e(__p: *mut pair_const_string_7ce9) -> *const string { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_const_string_Symbol(__p: *mut pair_const_string_Symbol) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_const_string_string_pair_const_string_string_ref_558_14a5c(
        __p: *const pair_const_string_string,
    ) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_const_string_JsonValue(__p: *const pair_const_string_JsonValue) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_string_view_const_i8_ptr(__p: *const pair_string_view_const_i8_ptr) -> *const string_view {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_0e0c(__p: *mut pair_99d0) -> *mut __map_iterator_34e9 { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_f308(__p: *mut pair_36a0) -> *mut __map_iterator_5ad6 { &raw mut (*__p).first }

    #[inline]
    pub unsafe fn get_818e(__p: *mut pair_552f) -> *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr {
        &raw mut (*__p).first
    }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_const_string_e1d2(__p: *mut pair_const_string_7ce9) -> *mut vector_const_ExternMacro_ptr {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_string_Symbol(__p: *mut pair_const_string_Symbol) -> *mut Symbol { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn __Cr_get_const_string_string_pair_const_string_string_ref_581_d5d43(
        __p: *const pair_const_string_string,
    ) -> *const string {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_string_JsonValue(__p: *const pair_const_string_JsonValue) -> *const JsonValue {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_string_view_const_i8_ptr(__p: *const pair_string_view_const_i8_ptr) -> *const *const i8 {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_ad12_pair_99d0_ref(__p: *mut pair_99d0) -> *mut bool { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_b788(__p: *mut pair_36a0) -> *mut bool { &raw mut (*__p).second }

    #[inline]
    pub unsafe fn get_3a14(__p: *mut pair_552f) -> *mut *mut __tree_node_base_void_ptr { (*__p).second }
}

#[inline]
pub unsafe fn get_0_const_string_9f06(__p: *mut pair_const_string_7ce9) -> *const string {
    __get_pair_0::get_const_string_704e(__p)
}

#[inline]
pub unsafe fn get_0_const_string_Symbol(__p: *mut pair_const_string_Symbol) -> *const string {
    __get_pair_0::get_const_string_Symbol(__p)
}

#[inline]
pub unsafe fn get_1_const_string_8d76(__p: *mut pair_const_string_7ce9) -> *mut vector_const_ExternMacro_ptr {
    __get_pair_1::get_const_string_e1d2(__p)
}

#[inline]
pub unsafe fn get_1_const_string_Symbol(__p: *mut pair_const_string_Symbol) -> *mut Symbol {
    __get_pair_1::get_const_string_Symbol(__p)
}

#[inline]
pub unsafe fn get_0_const_string_string(__p: *const pair_const_string_string) -> *const string {
    __get_pair_0::__Cr_get_const_string_string_pair_const_string_string_ref_558_14a5c(__p)
}

#[inline]
pub unsafe fn get_0_const_string_JsonValue(__p: *const pair_const_string_JsonValue) -> *const string {
    __get_pair_0::get_const_string_JsonValue(__p)
}

#[inline]
pub unsafe fn get_0_string_view_const_i8_ptr(__p: *const pair_string_view_const_i8_ptr) -> *const string_view {
    __get_pair_0::get_string_view_const_i8_ptr(__p)
}

#[inline]
pub unsafe fn get_1_const_string_string(__p: *const pair_const_string_string) -> *const string {
    __get_pair_1::__Cr_get_const_string_string_pair_const_string_string_ref_581_d5d43(__p)
}

#[inline]
pub unsafe fn get_1_const_string_JsonValue(__p: *const pair_const_string_JsonValue) -> *const JsonValue {
    __get_pair_1::get_const_string_JsonValue(__p)
}

#[inline]
pub unsafe fn get_1_string_view_const_i8_ptr(__p: *const pair_string_view_const_i8_ptr) -> *const *const i8 {
    __get_pair_1::get_string_view_const_i8_ptr(__p)
}

#[inline]
pub unsafe fn get_0_8b5d(__p: *mut pair_99d0) -> *mut __map_iterator_34e9 { __get_pair_0::get_0e0c(__p) }

#[inline]
pub unsafe fn get_0_5a54(__p: *mut pair_36a0) -> *mut __map_iterator_5ad6 { __get_pair_0::get_f308(__p) }

#[inline]
pub unsafe fn get_0_fbfa(__p: *mut pair_552f) -> *mut *mut __tree_end_node___tree_node_base_void_ptr_ptr {
    __get_pair_0::get_818e(__p)
}

#[inline]
pub unsafe fn get_1_cedf(__p: *mut pair_99d0) -> *mut bool { __get_pair_1::get_ad12_pair_99d0_ref(__p) }

#[inline]
pub unsafe fn get_1_ce82(__p: *mut pair_36a0) -> *mut bool { __get_pair_1::get_b788(__p) }

#[inline]
pub unsafe fn get_1_179b(__p: *mut pair_552f) -> *mut *mut __tree_node_base_void_ptr { __get_pair_1::get_3a14(__p) }
