//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_const_iterator_6210, __hash_const_iterator_ae57, __hash_const_iterator_b285, __hash_iterator_a5f8,
    __hash_iterator_b4e0, __hash_iterator_cd86, __hash_iterator_e46a, __hash_iterator_e875, __hash_iterator_f035,
    __hash_iterator_fff6,
};
use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_pair_Slot_Statement_ptr_ptr, reverse_iterator_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::__wrap_iter_pair_Slot_Statement_ptr_ptr;
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__tree::{
    __tree_iterator_25f7, __tree_iterator_380e, __tree_iterator_3fdf, __tree_iterator_60b0, __tree_iterator_7a8e,
    __tree_iterator_a2c5, __tree_iterator_a6a2, __tree_iterator_d14f,
};
use crate::experimental::redline::copies::lib::__utility::swap::{swap_Slot, swap_Statement_ptr};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_ArgSpec, vector_Hit};
use crate::experimental::redline::copies::lib::map::{__map_iterator_14c5, __map_iterator_4a6a, __map_iterator_d15d};
use crate::experimental::redline::copies::lib::tuple::{
    get_0_BindingInfo_ref, get_0_Scope_ptr_ref, get_0_string_view_ref, tuple_BindingInfo_ref, tuple_Scope_ptr_ref,
    tuple_string_view_ref,
};
use crate::experimental::redline::copies::lib::unordered_map::__hash_map_iterator_b8ef;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::flat_hash_set::flat_hash_set_string_view_8258;
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::container_memory::{
    map_slot_type_Scope_ptr_c694, map_slot_type_const_Node_ptr_Node_ptr, map_slot_type_string_view_Binding_ptr,
};
use crate::experimental::redline::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    raw_hash_set_3ce2_iterator, raw_hash_set_5e23_iterator, raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator,
    raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator, raw_hash_set_FlatHashSetPolicy_string_view_iterator,
    raw_hash_set_ae75_iterator, raw_hash_set_f1e5_iterator,
};
use crate::experimental::redline::core_::builder::{BindingInfo, Builder_Slot, JsType, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction, OptionKey,
};
use crate::experimental::redline::core_::selection::{
    ParamSpec, SelectorRegistry_Generator_Entry, SelectorRegistry_Mutator_Entry, SelectorRegistry_const_Program_Entry,
};
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::fuzzer::Fuzzer_SignatureInfo;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::fast::ast::{
    Expression, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::experimental::redline::generators::api_generators::{ApiGenerator, Param};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::generators::GenIntlOps_Enum;
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::experimental::redline::mutators::explore::Action;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{
    __get_pair_0, __get_pair_1, pair_const_string_string, pair_const_string_usize, pair_string_ptr_ptr_string_ptr_ptr,
    pair_string_string,
};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::deque::__deque_iterator_string_8526;
use crate::lib::map::map_string_usize;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::tuple::{
    __Cr_tuple_string_ref_3e9f0, __Cr_tuple_string_ref_7c4f5, get_0_string_ref, tuple, tuple_usize_ref,
};
use crate::src::copies::lib::__utility::pair::{
    pair_const_u32_i32, pair_const_usize_vector_usize, pair_string_f64, pair_string_view_string_view, pair_u32_u32,
    pair_u32_u8,
};
use crate::src::copies::lib::tuple::{
    __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51, __Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf,
    __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0, __Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035,
    __Cr_tuple_u32_ref_08377, __Cr_tuple_usize_ref_70780,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9287 {
    pub first: *mut map_slot_type_const_Node_ptr_Node_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ebbf {
    pub first: *mut map_slot_type_Scope_ptr_c694,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9496 {
    pub first: *mut map_slot_type_string_view_Binding_ptr,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_79566 {
    pub first: raw_hash_set_3ce2_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_dc221 {
    pub first: raw_hash_set_ae75_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_0bab1 {
    pub first: raw_hash_set_5e23_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_417eb {
    pub first: raw_hash_set_f1e5_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_4edbe {
    pub first: raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_c777e {
    pub first: raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_iterator_bool_941b1 {
    pub first: raw_hash_set_FlatHashSetPolicy_string_view_iterator,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Param_ptr_const_Param_ptr {
    pub first: *const Param,
    pub second: *const Param,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Rule_ptr_const_Rule_ptr {
    pub first: *const Rule,
    pub second: *const Rule,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b893 {
    pub first: *const AmplifyStrategyInfo,
    pub second: *const AmplifyStrategyInfo,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_649a {
    pub first: *const ApiGenerator,
    pub second: *const ApiGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4a18 {
    pub first: *const ArgSpec,
    pub second: *const ArgSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d659 {
    pub first: *const BuiltinFunction,
    pub second: *const BuiltinFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d135 {
    pub first: *const BuiltinGlobal,
    pub second: *const BuiltinFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_fb4e {
    pub first: *const BuiltinGlobal,
    pub second: *const BuiltinGlobal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c48b {
    pub first: *const BuiltinType,
    pub second: *const BuiltinType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_ab01 {
    pub first: *const CaptureTrigger,
    pub second: *const CaptureTrigger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_573b {
    pub first: *const *const Component,
    pub second: *const *const Component,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_JsType_ptr_edf5 {
    pub first: *const JsType,
    pub second: *const JsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8697 {
    pub first: *const JsonValue,
    pub second: *const JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2702 {
    pub first: *const KnownKey,
    pub second: *const KnownKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c853 {
    pub first: *const NativeFunction,
    pub second: *const NativeFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f020 {
    pub first: *const OptionKey,
    pub second: *const OptionKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6877 {
    pub first: *const ParamSpec,
    pub second: *const ParamSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_4374 {
    pub first: *const PrivateName,
    pub second: *const PrivateName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_722c {
    pub first: *const ShapesGenerator,
    pub second: *const ShapesGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Tunable_ptr_ptr_bool {
    pub first: *mut *const Tunable,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Variable_ptr_ptr_4c11 {
    pub first: *mut *const Variable,
    pub second: *mut *const Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0bcf {
    pub first: *const Variable,
    pub second: *const Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e084 {
    pub first: *const WasmType,
    pub second: *const WasmType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_Binding_ptr_ptr_bool_62493 {
    pub first: *mut *const Binding,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Node_ptr_ptr_bool {
    pub first: *mut *const Node,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Node_ptr_Node_ptr_d12f7 {
    pub first: *const Node,
    pub second: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
    pub first: *const Node,
    pub second: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_69de {
    pub first: *const pair_string_JsonValue,
    pub second: *const pair_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0c97 {
    pub first: *const pair_string_view_i32,
    pub second: *const pair_string_view_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c4c0 {
    pub first: *const pair_string_view_string_view,
    pub second: *const pair_string_view_string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_56dc {
    pub first: *const pair_u32_f64,
    pub second: *const pair_u32_f64,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bd3e {
    pub first: *const pair_u32_u32,
    pub second: *const pair_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_05a0 {
    pub first: *const ProgramPtr,
    pub second: *const ProgramPtr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_Action {
    pub first: string,
    pub second: Action,
}

impl pair_const_string_Action {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Action::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_string_Entry_2a43b {
    pub first: string,
    pub second: SelectorRegistry_const_Program_Entry,
}

impl __Cr_pair_const_string_Entry_2a43b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SelectorRegistry_const_Program_Entry::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_string_Entry_cdd78 {
    pub first: string,
    pub second: SelectorRegistry_Generator_Entry,
}

impl __Cr_pair_const_string_Entry_cdd78 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SelectorRegistry_Generator_Entry::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_const_string_Entry_90ce0 {
    pub first: string,
    pub second: SelectorRegistry_Mutator_Entry,
}

impl __Cr_pair_const_string_Entry_90ce0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        SelectorRegistry_Mutator_Entry::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_map_string_usize {
    pub first: string,
    pub second: map_string_usize,
}

impl pair_const_string_map_string_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        map_string_usize::__Cr_dtor_d3438(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_vector_Hit {
    pub first: string,
    pub second: vector_Hit,
}

impl pair_const_string_vector_Hit {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Hit::dtor(&raw mut (*this).second);
        string::dtor(&raw mut (*this).first);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_view_i32 {
    pub first: string_view,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_view_BindingInfo {
    pub first: string_view,
    pub second: BindingInfo,
}

impl pair_const_string_view_BindingInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { BindingInfo::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_string_view_Binding_ptr {
    pub first: string_view,
    pub second: *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_u32_vector_usize {
    pub first: u32,
    pub second: vector_usize,
}

impl pair_const_u32_vector_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_usize::__Cr_dtor_37e37(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_usize_SignatureInfo {
    pub first: usize,
    pub second: Fuzzer_SignatureInfo,
}

impl pair_const_usize_SignatureInfo {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Fuzzer_SignatureInfo::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6060 {
    pub first: *const *mut FakeComponent,
    pub second: *const *mut FakeComponent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Slot_Statement_ptr {
    pub first: Builder_Slot,
    pub second: *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_96d6 {
    pub first: *mut BuiltinFunction,
    pub second: *mut BuiltinFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_eb0a {
    pub first: *const *mut Generator,
    pub second: *const *mut Generator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_JsType_ptr_JsType_ptr {
    pub first: *mut JsType,
    pub second: *mut JsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_5dbc {
    pub first: *const *mut Mutator,
    pub second: *const *mut Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_PrivateName_ptr_PrivateName_ptr {
    pub first: *mut PrivateName,
    pub second: *mut PrivateName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7cfd {
    pub first: *const *mut Tunable,
    pub second: *const *mut Tunable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Variable_ptr_Variable_ptr {
    pub first: *mut Variable,
    pub second: *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_WasmType_ptr_WasmType_ptr {
    pub first: *mut WasmType,
    pub second: *mut WasmType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr_pair_Binding_ptr_ptr_bool_e87a9 {
    pub first: *mut *mut Binding,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Binding_ptr_ptr_Binding_ptr_ptr {
    pub first: *mut *mut Binding,
    pub second: *mut *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_12c1 {
    pub first: *mut *mut Expression,
    pub second: *mut *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a9ad {
    pub first: *const *mut Expression,
    pub second: *const *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Node_ptr_ptr_Node_ptr_ptr {
    pub first: *mut *mut Node,
    pub second: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bd67 {
    pub first: *const *mut Node,
    pub second: *const *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Scope_ptr_ptr_Scope_ptr_ptr {
    pub first: *mut *mut Scope,
    pub second: *mut *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_Scope_ptr_2fdb {
    pub first: *mut Scope,
    pub second: flat_hash_set_string_view_8258,
}

impl pair_Scope_ptr_2fdb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { flat_hash_set_string_view_8258::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_Scope_ptr_e19f {
    pub first: *mut Scope,
    pub second: flat_hash_set_string_view_8258,
}

impl pair_const_Scope_ptr_e19f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { flat_hash_set_string_view_8258::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c46a {
    pub first: *mut *mut Statement,
    pub second: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1c3c {
    pub first: *const *mut Statement,
    pub second: *const *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3197 {
    pub first: *mut *mut SwitchCase,
    pub second: *mut *mut SwitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d35c {
    pub first: *const *mut SwitchCase,
    pub second: *const *mut SwitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_21bd {
    pub first: *const *mut TemplateElement,
    pub second: *const *mut TemplateElement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6453 {
    pub first: *mut *mut VariableDeclarator,
    pub second: *mut *mut VariableDeclarator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3386 {
    pub first: *const *mut VariableDeclarator,
    pub second: *const *mut VariableDeclarator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_a943 {
    pub first: __deque_iterator_string_8526,
    pub second: __deque_iterator_string_8526,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_13b4 {
    pub first: __hash_const_iterator_ae57,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d110 {
    pub first: __hash_const_iterator_b285,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_f1f1 {
    pub first: __hash_const_iterator_6210,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_cab6 {
    pub first: __hash_iterator_b4e0,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_16c4 {
    pub first: __hash_iterator_fff6,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e91c {
    pub first: __hash_iterator_e46a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_bfe9 {
    pub first: __hash_iterator_a5f8,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_670a {
    pub first: __hash_iterator_f035,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_1b66 {
    pub first: __hash_iterator_cd86,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_7346 {
    pub first: __hash_iterator_e875,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_3a57 {
    pub first: __hash_map_iterator_b8ef,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_9b51 {
    pub first: __map_iterator_d15d,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_b8f6 {
    pub first: __map_iterator_14c5,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_eeb5 {
    pub first: __map_iterator_4a6a,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_30e2 {
    pub first: __tree_iterator_3fdf,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_38d9 {
    pub first: __tree_iterator_d14f,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_0046 {
    pub first: __tree_iterator_25f7,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_8f3a {
    pub first: __tree_iterator_380e,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_2ecd {
    pub first: __tree_iterator_60b0,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_de78 {
    pub first: __tree_iterator_a6a2,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_d699 {
    pub first: __tree_iterator_7a8e,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_c313 {
    pub first: __tree_iterator_a2c5,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_e84d {
    pub first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    pub second: __wrap_iter_pair_Slot_Statement_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_52ad {
    pub first: *mut pair_Slot_Statement_ptr,
    pub second: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_69e3 {
    pub first: *mut pair_Slot_Statement_ptr,
    pub second: *mut pair_Slot_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6ab0 {
    pub first: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    pub second: reverse_iterator_pair_Slot_Statement_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_6708 {
    pub first: reverse_iterator_u32_ptr,
    pub second: reverse_iterator_u32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_JsonValue {
    pub first: string,
    pub second: JsonValue,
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
pub struct pair_string_view_ptr_bool {
    pub first: *mut string_view,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_view_bool {
    pub first: string_view,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_view_i32 {
    pub first: string_view,
    pub second: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_view_Binding_ptr {
    pub first: string_view,
    pub second: *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_string_view_Expression_ptr {
    pub first: string_view,
    pub second: *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_94d7 {
    pub first: *mut *mut vector_ArgSpec,
    pub second: *mut *mut vector_ArgSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_vector_usize_ptr_bool {
    pub first: *mut vector_usize,
    pub second: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_u32_ptr_isize {
    pub first: *mut u32,
    pub second: isize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_u32_f64 {
    pub first: u32,
    pub second: f64,
}

impl pair_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_string_JsonValue_ref_9fda3(this: *mut Self, p1: *const Self) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, &raw const (*p1).first);
        JsonValue::redline_ctor_JsonValue_ref_034e9(&raw mut (*this).second, &raw const (*p1).second);
    }
}

impl pair_Scope_ptr_2fdb {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            first: (*p1).first,
            second: flat_hash_set_string_view_8258::new_flat_hash_set_string_view_8258_ref(&raw mut (*p1).second),
        }
    }
}

impl pair_const_Scope_ptr_e19f {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self {
            first: (*p1).first,
            second: flat_hash_set_string_view_8258::new_flat_hash_set_string_view_8258_ref(&raw mut (*p1).second),
        }
    }
}

impl pair_string_JsonValue {
    #[inline]
    pub unsafe fn __Cr_ctor_pair_string_JsonValue_ref_bed9e(this: *mut Self, p1: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, &raw mut (*p1).first);
        JsonValue::redline_ctor_JsonValue_ref_db0df(&raw mut (*this).second, &raw mut (*p1).second);
    }
}

impl pair_52ad {
    #[inline]
    pub unsafe fn new_c4d3(__t1: *mut pair_Slot_Statement_ptr, __t2: isize) -> Self {
        Self { first: __t1, second: __t2 }
    }
}

impl pair_string_f64 {
    #[inline]
    pub unsafe fn ctor_9b43(this: *mut Self, __t1: *const string, __t2: *const f64) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __t1);
        (*this).second = *__t2;
    }
}

impl pair_u32_ptr_isize {
    #[inline]
    pub unsafe fn new_2f91(__t1: *mut u32, __t2: isize) -> Self { Self { first: __t1, second: __t2 } }
}

impl pair_9287 {
    #[inline]
    pub unsafe fn new_53f9(__u1: *mut map_slot_type_const_Node_ptr_Node_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_0b25(__u1: *mut map_slot_type_const_Node_ptr_Node_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ebbf {
    #[inline]
    pub unsafe fn new_a3c2(__u1: *mut map_slot_type_Scope_ptr_c694, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_506d(__u1: *mut map_slot_type_Scope_ptr_c694, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_9496 {
    #[inline]
    pub unsafe fn new_6cb0(__u1: *mut map_slot_type_string_view_Binding_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_cb84(__u1: *mut map_slot_type_string_view_Binding_ptr, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_79566 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_3ce2_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_dc221 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_ae75_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_0bab1 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_5e23_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_417eb {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(__u1: raw_hash_set_f1e5_iterator, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_4edbe {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(
        __u1: raw_hash_set_FlatHashSetPolicy_const_Node_ptr_iterator,
        __u2: bool,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_c777e {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(
        __u1: raw_hash_set_FlatHashSetPolicy_Binding_ptr_iterator,
        __u2: bool,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_iterator_bool_941b1 {
    #[inline]
    pub unsafe fn new_iterator_bool_ref_0(
        __u1: raw_hash_set_FlatHashSetPolicy_string_view_iterator,
        __u2: bool,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_Param_ptr_const_Param_ptr {
    #[inline]
    pub unsafe fn new_const_Param_ptr_ced4(__u1: *const Param, __u2: *const Param) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_Rule_ptr_const_Rule_ptr {
    #[inline]
    pub unsafe fn new_const_Rule_ptr_const_Rule_ptr_0(__u1: *const Rule, __u2: *const Rule) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_b893 {
    #[inline]
    pub unsafe fn new_aab1(__u1: *const AmplifyStrategyInfo, __u2: *const AmplifyStrategyInfo) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_649a {
    #[inline]
    pub unsafe fn new_f0b2(__u1: *const ApiGenerator, __u2: *const ApiGenerator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4a18 {
    #[inline]
    pub unsafe fn new_e0b6(__u1: *const ArgSpec, __u2: *const ArgSpec) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d659 {
    #[inline]
    pub unsafe fn new_08ab(__u1: *const BuiltinFunction, __u2: *const BuiltinFunction) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d135 {
    #[inline]
    pub unsafe fn new_28c1(__u1: *const BuiltinGlobal, __u2: *const BuiltinFunction) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_fb4e {
    #[inline]
    pub unsafe fn new_5bee(__u1: *const BuiltinGlobal, __u2: *const BuiltinGlobal) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c48b {
    #[inline]
    pub unsafe fn new_7854(__u1: *const BuiltinType, __u2: *const BuiltinType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_ab01 {
    #[inline]
    pub unsafe fn new_4e55(__u1: *const CaptureTrigger, __u2: *const CaptureTrigger) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_573b {
    #[inline]
    pub unsafe fn new_b190(__u1: *const *const Component, __u2: *const *const Component) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_const_JsType_ptr_edf5 {
    #[inline]
    pub unsafe fn new_const_JsType_ptr_75aa(__u1: *const JsType, __u2: *const JsType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_8697 {
    #[inline]
    pub unsafe fn new_ff6e(__u1: *const JsonValue, __u2: *const JsonValue) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_2702 {
    #[inline]
    pub unsafe fn new_2a72(__u1: *const KnownKey, __u2: *const KnownKey) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_c853 {
    #[inline]
    pub unsafe fn new_1e4c(__u1: *const NativeFunction, __u2: *const NativeFunction) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_f020 {
    #[inline]
    pub unsafe fn new_642f(__u1: *const OptionKey, __u2: *const OptionKey) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6877 {
    #[inline]
    pub unsafe fn new_5d75(__u1: *const ParamSpec, __u2: *const ParamSpec) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_4374 {
    #[inline]
    pub unsafe fn new_b283(__u1: *const PrivateName, __u2: *const PrivateName) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_722c {
    #[inline]
    pub unsafe fn new_a2c2(__u1: *const ShapesGenerator, __u2: *const ShapesGenerator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Tunable_ptr_ptr_bool {
    #[inline]
    pub unsafe fn new_Tunable_ptr_ptr_ref_bool_ref_0(__u1: *mut *const Tunable, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Variable_ptr_ptr_4c11 {
    #[inline]
    pub unsafe fn new_Variable_ptr_ptr_9106(__u1: *mut *const Variable, __u2: *mut *const Variable) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0bcf {
    #[inline]
    pub unsafe fn new_f6f5(__u1: *const Variable, __u2: *const Variable) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e084 {
    #[inline]
    pub unsafe fn new_1d7c(__u1: *const WasmType, __u2: *const WasmType) -> Self { Self { first: __u1, second: __u2 } }
}

impl __Cr_pair_Binding_ptr_ptr_bool_62493 {
    #[inline]
    pub unsafe fn new_Binding_ptr_ptr_ref_bool_0(__u1: *mut *const Binding, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Binding_ptr_ptr_bool_0(__u1: *mut *const Binding, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Node_ptr_ptr_bool {
    #[inline]
    pub unsafe fn new_Node_ptr_ptr_ref_bool_0(__u1: *mut *const Node, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Node_ptr_ptr_bool_0(__u1: *mut *const Node, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_Node_ptr_Node_ptr_d12f7 {
    #[inline]
    pub unsafe fn new_Node_ptr_ref_Node_ptr_0(__u1: *mut Node, __u2: *mut Node) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_Node_ptr_Node_ptr_7c215 {
    #[inline]
    pub unsafe fn new_Node_ptr_ref_Node_ptr_0(__u1: *mut Node, __u2: *mut Node) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_69de {
    #[inline]
    pub unsafe fn new_9833(__u1: *const pair_string_JsonValue, __u2: *const pair_string_JsonValue) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_0c97 {
    #[inline]
    pub unsafe fn new_27f7(__u1: *const pair_string_view_i32, __u2: *const pair_string_view_i32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c4c0 {
    #[inline]
    pub unsafe fn new_a404(
        __u1: *const pair_string_view_string_view,
        __u2: *const pair_string_view_string_view,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_56dc {
    #[inline]
    pub unsafe fn new_2e87(__u1: *const pair_u32_f64, __u2: *const pair_u32_f64) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bd3e {
    #[inline]
    pub unsafe fn new_dc6e(__u1: *const pair_u32_u32, __u2: *const pair_u32_u32) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_05a0 {
    #[inline]
    pub unsafe fn new_3e16(__u1: *const ProgramPtr, __u2: *const ProgramPtr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_const_string_Entry_2a43b {
    #[inline]
    pub unsafe fn ctor_string_ref_Entry_0(
        this: *mut Self,
        __u1: *mut string,
        __u2: *mut SelectorRegistry_const_Program_Entry,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        SelectorRegistry_const_Program_Entry::ctor(&raw mut (*this).second, __u2);
    }
}

impl __Cr_pair_const_string_Entry_cdd78 {
    #[inline]
    pub unsafe fn ctor_string_ref_Entry_0(
        this: *mut Self,
        __u1: *mut string,
        __u2: *mut SelectorRegistry_Generator_Entry,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        SelectorRegistry_Generator_Entry::ctor(&raw mut (*this).second, __u2);
    }
}

impl __Cr_pair_const_string_Entry_90ce0 {
    #[inline]
    pub unsafe fn ctor_string_ref_Entry_0(
        this: *mut Self,
        __u1: *mut string,
        __u2: *mut SelectorRegistry_Mutator_Entry,
    ) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        SelectorRegistry_Mutator_Entry::ctor(&raw mut (*this).second, __u2);
    }
}

impl pair_const_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn new_string_view_ref_Binding_ptr_0(__u1: string_view, __u2: *mut Binding) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6060 {
    #[inline]
    pub unsafe fn new_47e7(__u1: *const *mut FakeComponent, __u2: *const *mut FakeComponent) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Slot_Statement_ptr {
    #[inline]
    pub unsafe fn new_Slot_ref_Statement_ptr_ref_0(__u1: *const Builder_Slot, __u2: *mut Statement) -> Self {
        Self { first: *__u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Slot_ref_Statement_ptr_0(__u1: *const Builder_Slot, __u2: *mut Statement) -> Self {
        Self { first: *__u1, second: __u2 }
    }
}

impl pair_96d6 {
    #[inline]
    pub unsafe fn new_843d(__u1: *mut BuiltinFunction, __u2: *mut BuiltinFunction) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_eb0a {
    #[inline]
    pub unsafe fn new_8d45(__u1: *const *mut Generator, __u2: *const *mut Generator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_JsType_ptr_JsType_ptr {
    #[inline]
    pub unsafe fn new_JsType_ptr_JsType_ptr_0(__u1: *mut JsType, __u2: *mut JsType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_5dbc {
    #[inline]
    pub unsafe fn new_0131(__u1: *const *mut Mutator, __u2: *const *mut Mutator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_PrivateName_ptr_PrivateName_ptr {
    #[inline]
    pub unsafe fn new_PrivateName_ptr_2b07(__u1: *mut PrivateName, __u2: *mut PrivateName) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_7cfd {
    #[inline]
    pub unsafe fn new_5a89(__u1: *const *mut Tunable, __u2: *const *mut Tunable) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Variable_ptr_Variable_ptr {
    #[inline]
    pub unsafe fn new_Variable_ptr_Variable_ptr_0(__u1: *mut Variable, __u2: *mut Variable) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_WasmType_ptr_WasmType_ptr {
    #[inline]
    pub unsafe fn new_WasmType_ptr_WasmType_ptr_0(__u1: *mut WasmType, __u2: *mut WasmType) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl __Cr_pair_Binding_ptr_ptr_bool_e87a9 {
    #[inline]
    pub unsafe fn new_Binding_ptr_ptr_ref_bool_0(__u1: *mut *mut Binding, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_Binding_ptr_ptr_bool_0(__u1: *mut *mut Binding, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Binding_ptr_ptr_Binding_ptr_ptr {
    #[inline]
    pub unsafe fn new_Binding_ptr_ptr_d37a(__u1: *mut *mut Binding, __u2: *mut *mut Binding) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_12c1 {
    #[inline]
    pub unsafe fn new_f05b(__u1: *mut *mut Expression, __u2: *mut *mut Expression) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a9ad {
    #[inline]
    pub unsafe fn new_dc3f(__u1: *const *mut Expression, __u2: *const *mut Expression) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Node_ptr_ptr_Node_ptr_ptr {
    #[inline]
    pub unsafe fn new_Node_ptr_ptr_Node_ptr_ptr_0(__u1: *mut *mut Node, __u2: *mut *mut Node) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_bd67 {
    #[inline]
    pub unsafe fn new_4c7a(__u1: *const *mut Node, __u2: *const *mut Node) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_Scope_ptr_ptr_Scope_ptr_ptr {
    #[inline]
    pub unsafe fn new_Scope_ptr_ptr_Scope_ptr_ptr_0(__u1: *mut *mut Scope, __u2: *mut *mut Scope) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_c46a {
    #[inline]
    pub unsafe fn new_ee03(__u1: *mut *mut Statement, __u2: *mut *mut Statement) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_1c3c {
    #[inline]
    pub unsafe fn new_85a4(__u1: *const *mut Statement, __u2: *const *mut Statement) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3197 {
    #[inline]
    pub unsafe fn new_de04(__u1: *mut *mut SwitchCase, __u2: *mut *mut SwitchCase) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_d35c {
    #[inline]
    pub unsafe fn new_d4b8(__u1: *const *mut SwitchCase, __u2: *const *mut SwitchCase) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_21bd {
    #[inline]
    pub unsafe fn new_9b51(__u1: *const *mut TemplateElement, __u2: *const *mut TemplateElement) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6453 {
    #[inline]
    pub unsafe fn new_3f7e(__u1: *mut *mut VariableDeclarator, __u2: *mut *mut VariableDeclarator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_3386 {
    #[inline]
    pub unsafe fn new_d75b(__u1: *const *mut VariableDeclarator, __u2: *const *mut VariableDeclarator) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_a943 {
    #[inline]
    pub unsafe fn new_d718(__u1: __deque_iterator_string_8526, __u2: __deque_iterator_string_8526) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_cab6 {
    #[inline]
    pub unsafe fn new_a820(__u1: __hash_iterator_b4e0, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_16c4 {
    #[inline]
    pub unsafe fn new_fdac(__u1: __hash_iterator_fff6, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e91c {
    #[inline]
    pub unsafe fn new_b70a(__u1: __hash_iterator_e46a, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_bfe9 {
    #[inline]
    pub unsafe fn new_ebb9(__u1: __hash_iterator_a5f8, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_670a {
    #[inline]
    pub unsafe fn new_5caf(__u1: __hash_iterator_f035, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_1b66 {
    #[inline]
    pub unsafe fn new_5c8d(__u1: __hash_iterator_cd86, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_7346 {
    #[inline]
    pub unsafe fn new_29ff(__u1: __hash_iterator_e875, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_30e2 {
    #[inline]
    pub unsafe fn new_7eaf(__u1: __tree_iterator_3fdf, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_38d9 {
    #[inline]
    pub unsafe fn new_8abb(__u1: __tree_iterator_d14f, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_0046 {
    #[inline]
    pub unsafe fn new_d518(__u1: __tree_iterator_25f7, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_8f3a {
    #[inline]
    pub unsafe fn new_a071(__u1: __tree_iterator_380e, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_2ecd {
    #[inline]
    pub unsafe fn new_ee74(__u1: __tree_iterator_60b0, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_de78 {
    #[inline]
    pub unsafe fn new_84ea(__u1: __tree_iterator_a6a2, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_d699 {
    #[inline]
    pub unsafe fn new_4ac7(__u1: __tree_iterator_7a8e, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_c313 {
    #[inline]
    pub unsafe fn new_0021(__u1: __tree_iterator_a2c5, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_e84d {
    #[inline]
    pub unsafe fn new_ae46(
        __u1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
        __u2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_2b85(
        __u1: __wrap_iter_pair_Slot_Statement_ptr_ptr,
        __u2: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_69e3 {
    #[inline]
    pub unsafe fn new_62fb(__u1: *mut pair_Slot_Statement_ptr, __u2: *mut pair_Slot_Statement_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6ab0 {
    #[inline]
    pub unsafe fn new_90c8(
        __u1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
        __u2: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_6708 {
    #[inline]
    pub unsafe fn new_d5eb(__u1: reverse_iterator_u32_ptr, __u2: reverse_iterator_u32_ptr) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_ptr_ptr_string_ptr_ptr {
    #[inline]
    pub unsafe fn __Cr_new_string_ptr_ptr_string_ptr_ptr_0_string_ptr_ptr_ref_string_ptr_ptr_ref_155_c64ae(
        __u1: *mut *mut string,
        __u2: *mut *mut string,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_f64 {
    #[inline]
    pub unsafe fn ctor_string_ref_f64_0(this: *mut Self, __u1: *const string, __u2: *mut f64) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }

    #[inline]
    pub unsafe fn ctor_string_f64_ref_0(this: *mut Self, __u1: *mut string, __u2: *mut f64) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        (*this).second = *__u2;
    }
}

impl pair_string_JsonValue {
    #[inline]
    pub unsafe fn ctor_string_JsonValue_0(this: *mut Self, __u1: *mut string, __u2: *mut JsonValue) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, __u1);
        JsonValue::redline_ctor_JsonValue_ref_db0df(&raw mut (*this).second, __u2);
    }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_96477(
        this: *mut Self,
        __u1: *const [i8; 6],
        __u2: *const [i8; 1],
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::ctor_0(&raw mut (*this).second, __u2 as *const i8, rt::zeroed!(allocator_i8));
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_string_ref_0_i8_array_ref_string_ref_155_a9099(
        this: *mut Self,
        __u1: *const [i8; 7],
        __u2: *const string,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_array_ref_string_ref_0_i8_array_ref_string_ref_155_2ddeb(
        this: *mut Self,
        __u1: *const [i8; 9],
        __u2: *mut string,
    ) {
        string::ctor_0(&raw mut (*this).first, __u1 as *const i8, rt::zeroed!(allocator_i8));
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_string_ref_0(this: *mut Self, __u1: *const string, __u2: *mut string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn ctor_string_ref_string_0(this: *mut Self, __u1: *const string, __u2: *mut string) {
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).first, __u1);
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).second, __u2);
    }
}

impl pair_string_view_ptr_bool {
    #[inline]
    pub unsafe fn new_string_view_ptr_ref_bool_0(__u1: *mut string_view, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn new_string_view_ptr_bool_0(__u1: *mut string_view, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_view_bool {
    #[inline]
    pub unsafe fn new_string_view_ref_bool_ref_0(__u1: string_view, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_view_i32 {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Enum_0_i8_array_ref_Enum_ref_155_f9250(
        __u1: *const [i8; 12],
        __u2: *mut GenIntlOps_Enum,
    ) -> Self {
        Self { first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8), second: *__u2 as i32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Enum_0_i8_array_ref_Enum_ref_155_1ebbf(
        __u1: *const [i8; 14],
        __u2: *mut GenIntlOps_Enum,
    ) -> Self {
        Self { first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8), second: *__u2 as i32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Enum_0_i8_array_ref_Enum_ref_155_299b9(
        __u1: *const [i8; 16],
        __u2: *mut GenIntlOps_Enum,
    ) -> Self {
        Self { first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8), second: *__u2 as i32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Enum_0_i8_array_ref_Enum_ref_155_3d4c9(
        __u1: *const [i8; 19],
        __u2: *mut GenIntlOps_Enum,
    ) -> Self {
        Self { first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8), second: *__u2 as i32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Enum_0_i8_array_ref_Enum_ref_155_6fe9e(
        __u1: *const [i8; 3],
        __u2: *mut GenIntlOps_Enum,
    ) -> Self {
        Self { first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8), second: *__u2 as i32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Enum_0_i8_array_ref_Enum_ref_155_30f62(
        __u1: *const [i8; 7],
        __u2: *mut GenIntlOps_Enum,
    ) -> Self {
        Self { first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8), second: *__u2 as i32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_Enum_0_i8_array_ref_Enum_ref_155_cc4ff(
        __u1: *const [i8; 8],
        __u2: *mut GenIntlOps_Enum,
    ) -> Self {
        Self { first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8), second: *__u2 as i32 }
    }

    #[inline]
    pub unsafe fn __Cr_new_string_view_ref_i32_0_string_view_ref_i32_ref_155_5f569(
        __u1: string_view,
        __u2: i32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }

    #[inline]
    pub unsafe fn __Cr_new_string_view_ref_i32_0_string_view_ref_i32_ref_155_3861e(
        __u1: string_view,
        __u2: i32,
    ) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_view_Binding_ptr {
    #[inline]
    pub unsafe fn new_string_view_ref_Binding_ptr_0(__u1: string_view, __u2: *mut Binding) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_view_Expression_ptr {
    #[inline]
    pub unsafe fn new_string_view_ref_7102(__u1: string_view, __u2: *mut Expression) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_string_view_string_view {
    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_ce40d(
        __u1: *const [i8; 13],
        __u2: *const [i8; 1],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_db321(
        __u1: *const [i8; 2],
        __u2: *const [i8; 1],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_3b14c(
        __u1: *const [i8; 2],
        __u2: *const [i8; 2],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_7b7c5(
        __u1: *const [i8; 3],
        __u2: *const [i8; 2],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_6c06b(
        __u1: *const [i8; 4],
        __u2: *const [i8; 2],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_50ad3(
        __u1: *const [i8; 5],
        __u2: *const [i8; 2],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_e42eb(
        __u1: *const [i8; 6],
        __u2: *const [i8; 2],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_665de(
        __u1: *const [i8; 7],
        __u2: *const [i8; 2],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }

    #[inline]
    pub unsafe fn __Cr_new_i8_array_ref_i8_array_ref_0_i8_array_ref_i8_array_ref_155_aca00(
        __u1: *const [i8; 7],
        __u2: *const [i8; 3],
    ) -> Self {
        Self {
            first: string_view::__Cr_new_i8_ptr_1bb49(__u1 as *const i8),
            second: string_view::__Cr_new_i8_ptr_1bb49(__u2 as *const i8),
        }
    }
}

impl pair_94d7 {
    #[inline]
    pub unsafe fn new_2ecd(__u1: *mut *mut vector_ArgSpec, __u2: *mut *mut vector_ArgSpec) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_vector_usize_ptr_bool {
    #[inline]
    pub unsafe fn new_vector_usize_ptr_ref_bool_ref_0(__u1: *mut vector_usize, __u2: bool) -> Self {
        Self { first: __u1, second: __u2 }
    }
}

impl pair_u32_f64 {
    #[inline]
    pub unsafe fn new_i32_f64_0(__u1: i32, __u2: f64) -> Self { Self { first: __u1 as u32, second: __u2 } }

    #[inline]
    pub unsafe fn new_u32_f64_ref_0(__u1: u32, __u2: f64) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_u32_u8 {
    #[inline]
    pub unsafe fn new_i32_i32_0(__u1: i32, __u2: i32) -> Self { Self { first: __u1 as u32, second: __u2 as u8 } }
}

impl pair_13b4 {
    #[inline]
    pub unsafe fn new_8cca(__p: pair_cab6) -> Self {
        Self { first: __hash_const_iterator_ae57::new(__p.first), second: __p.second }
    }
}

impl pair_d110 {
    #[inline]
    pub unsafe fn new_ccb1(__p: pair_16c4) -> Self {
        Self { first: __hash_const_iterator_b285::new(__p.first), second: __p.second }
    }
}

impl pair_f1f1 {
    #[inline]
    pub unsafe fn new_c600(__p: pair_7346) -> Self {
        Self { first: __hash_const_iterator_6210::new(__p.first), second: __p.second }
    }
}

impl pair_3a57 {
    #[inline]
    pub unsafe fn new_1dbe(__p: pair_bfe9) -> Self {
        Self { first: __hash_map_iterator_b8ef::new(__p.first), second: __p.second }
    }
}

impl pair_9b51 {
    #[inline]
    pub unsafe fn new_452c(__p: pair_30e2) -> Self {
        Self { first: __map_iterator_d15d::new(__p.first), second: __p.second }
    }
}

impl pair_b8f6 {
    #[inline]
    pub unsafe fn new_6f63(__p: pair_38d9) -> Self {
        Self { first: __map_iterator_14c5::new(__p.first), second: __p.second }
    }
}

impl pair_eeb5 {
    #[inline]
    pub unsafe fn new_ef83(__p: pair_0046) -> Self {
        Self { first: __map_iterator_4a6a::new(__p.first), second: __p.second }
    }
}

impl pair_const_string_Action {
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

impl pair_const_string_map_string_usize {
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
    pub unsafe fn __Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_ee84e(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
    ) {
        Self::__Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_87669(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_string_vector_Hit {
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

impl pair_const_string_view_i32 {
    #[inline]
    pub unsafe fn new_string_view_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_string_view_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_string_view_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_string_view_BindingInfo {
    #[inline]
    pub unsafe fn new_string_view_ref_BindingInfo_ref(
        __pc: piecewise_construct_t,
        mut __first_args: crate::src::copies::lib::tuple::tuple_string_view_ref,
        mut __second_args: tuple_BindingInfo_ref,
    ) -> Self {
        Self::new_string_view_ref_b0db(
            __pc,
            &raw mut __first_args,
            &raw mut __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize_0),
        )
    }
}

impl pair_const_u32_i32 {
    #[inline]
    pub unsafe fn new_u32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_u32_ref_08377,
        __second_args: tuple,
    ) -> Self {
        Self::new_u32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_u32_vector_usize {
    #[inline]
    pub unsafe fn new_u32_ref(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_u32_ref_08377,
        __second_args: tuple,
    ) -> Self {
        Self::new_u32_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_usize_SignatureInfo {
    #[inline]
    pub unsafe fn ctor_usize_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_usize_ref,
        __second_args: tuple,
    ) {
        Self::ctor_usize_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }
}

impl pair_const_usize_vector_usize {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_piecewise_construct_t_tuple_usize_ref_tuple_213_20a4a(
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_usize_ref_70780,
        __second_args: tuple,
    ) -> Self {
        Self::__Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_afb26(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_Scope_ptr_2fdb {
    #[inline]
    pub unsafe fn new_Scope_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_Scope_ptr_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_Scope_ptr_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_const_Scope_ptr_e19f {
    #[inline]
    pub unsafe fn new_Scope_ptr_ref(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_Scope_ptr_ref,
        __second_args: tuple,
    ) -> Self {
        Self::new_Scope_ptr_ref_0(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        )
    }
}

impl pair_string_JsonValue {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *const Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).first, &raw const (*__p).first);
        JsonValue::redline_op_assign_JsonValue_ref_4cc56(&raw mut (*this).second, &raw const (*__p).second);
        this
    }
}

impl pair_string_string {
    #[inline]
    pub unsafe fn __Cr_op_assign_pair_string_string_ref_21d8c(this: *mut Self, __p: *const Self) -> *mut Self {
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).first, &raw const (*__p).first);
        string::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).second, &raw const (*__p).second);
        this
    }
}

impl pair_string_view_i32 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *const Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair_string_view_string_view {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *const Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair_u32_u32 {
    #[inline]
    pub unsafe fn __Cr_op_assign_pair_u32_u32_ref_49d35(this: *mut Self, __p: *const Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }
}

impl pair_Slot_Statement_ptr {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __p: *mut Self) -> *mut Self {
        (*this).first = (*__p).first;
        (*this).second = (*__p).second;
        this
    }

    #[inline]
    pub unsafe fn swap(this: *mut Self, __p: *mut Self) {
        swap_Slot(&raw mut (*this).first, &raw mut (*__p).first);
        swap_Statement_ptr(&raw mut (*this).second, &raw mut (*__p).second);
    }
}

impl pair_const_string_Action {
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
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        Action::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_map_string_usize {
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
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        map_string_usize::__Cr_ctor_b1dd9(&raw mut (*this).second);
    }
}

impl pair_const_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_string_ref_0_piecewise_construct_t_tuple_string_ref_ref_tupl_87669(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_string_ref_7c4f5,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        string::__Cr_ctor_string_ref_c350e(&raw mut (*this).first, get_0_string_ref(__first_args));
        string::ctor(&raw mut (*this).second);
    }
}

impl pair_const_string_vector_Hit {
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
            __Cr_get_0_string_ref_tuple_string_ref_ref_1086_3be51(__first_args),
        );
        (*this).second = vector_Hit::new();
    }
}

impl pair_const_string_view_i32 {
    #[inline]
    pub unsafe fn new_string_view_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_string_view_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_string_view_ref(__first_args), second: 0 }
    }
}

impl pair_const_string_view_BindingInfo {
    #[inline]
    pub unsafe fn new_string_view_ref_b0db(
        p1: piecewise_construct_t,
        __first_args: *mut crate::src::copies::lib::tuple::tuple_string_view_ref,
        __second_args: *mut tuple_BindingInfo_ref,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize_0,
    ) -> Self {
        Self {
            first: *crate::src::copies::lib::tuple::get_0_string_view_ref(__first_args),
            second: BindingInfo::new_BindingInfo_ref(get_0_BindingInfo_ref(__second_args)),
        }
    }
}

impl pair_const_u32_i32 {
    #[inline]
    pub unsafe fn new_u32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_u32_ref_08377,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *__Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf(__first_args), second: 0 }
    }
}

impl pair_const_u32_vector_usize {
    #[inline]
    pub unsafe fn new_u32_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_u32_ref_08377,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf(__first_args),
            second: vector_usize::__Cr_new_ed013(),
        }
    }
}

impl pair_const_usize_SignatureInfo {
    #[inline]
    pub unsafe fn ctor_usize_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_usize_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_95035(__first_args);
        Fuzzer_SignatureInfo::ctor(&raw mut (*this).second);
    }
}

impl pair_const_usize_vector_usize {
    #[inline]
    pub unsafe fn __Cr_new_usize_ref_0_piecewise_construct_t_tuple_usize_ref_ref_tuple_afb26(
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_usize_ref_70780,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self {
            first: *__Cr_get_0_usize_ref_tuple_usize_ref_ref_1086_089b0(__first_args),
            second: vector_usize::__Cr_new_ed013(),
        }
    }
}

impl pair_Scope_ptr_2fdb {
    #[inline]
    pub unsafe fn new_Scope_ptr_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_Scope_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_Scope_ptr_ref(__first_args), second: flat_hash_set_string_view_8258::new() }
    }
}

impl pair_const_Scope_ptr_e19f {
    #[inline]
    pub unsafe fn new_Scope_ptr_ref_0(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_Scope_ptr_ref,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) -> Self {
        Self { first: *get_0_Scope_ptr_ref(__first_args), second: flat_hash_set_string_view_8258::new() }
    }
}

#[inline]
pub unsafe fn swap_Slot_Statement_ptr_0(__x: *mut pair_Slot_Statement_ptr, __y: *mut pair_Slot_Statement_ptr) {
    pair_Slot_Statement_ptr::swap(__x, __y);
}

#[inline]
pub unsafe fn make_pair_Tunable_ptr_ptr_ref_bool_ref(
    __t1: *mut *const Tunable,
    __t2: bool,
) -> pair_Tunable_ptr_ptr_bool {
    pair_Tunable_ptr_ptr_bool::new_Tunable_ptr_ptr_ref_bool_ref_0(__t1, __t2)
}

#[inline]
pub unsafe fn make_pair_vector_usize_ptr_ref_bool_ref(
    __t1: *mut vector_usize,
    __t2: bool,
) -> pair_vector_usize_ptr_bool {
    pair_vector_usize_ptr_bool::new_vector_usize_ptr_ref_bool_ref_0(__t1, __t2)
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn get_const_usize_vector_usize(__p: *mut pair_const_usize_vector_usize) -> *const usize {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_Slot_Statement_ptr(__p: *mut pair_Slot_Statement_ptr) -> *mut Builder_Slot {
        &raw mut (*__p).first
    }

    #[inline]
    pub unsafe fn get_744c(__p: *const pair_d135) -> *const *const BuiltinGlobal { &raw const (*__p).first }

    #[inline]
    pub unsafe fn __Cr_get_const_string_Entry_pair_const_string_Entry_ref_558_2a515(
        __p: *const __Cr_pair_const_string_Entry_2a43b,
    ) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_const_string_Entry_pair_const_string_Entry_ref_558_f0f59(
        __p: *const __Cr_pair_const_string_Entry_cdd78,
    ) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn __Cr_get_const_string_Entry_pair_const_string_Entry_ref_558_6a5f9(
        __p: *const __Cr_pair_const_string_Entry_90ce0,
    ) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_const_string_map_string_usize(__p: *const pair_const_string_map_string_usize) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_const_string_usize(__p: *const pair_const_string_usize) -> *const string {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_const_usize_SignatureInfo(__p: *const pair_const_usize_SignatureInfo) -> *const usize {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_string_f64(__p: *const pair_string_f64) -> *const string { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_string_JsonValue(__p: *const pair_string_JsonValue) -> *const string { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_string_view_Expression_ptr(__p: *const pair_string_view_Expression_ptr) -> *const string_view {
        &raw const (*__p).first
    }

    #[inline]
    pub unsafe fn get_u32_f64(__p: *const pair_u32_f64) -> *const u32 { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_u32_u8(__p: *const pair_u32_u8) -> *const u32 { &raw const (*__p).first }

    #[inline]
    pub unsafe fn get_u32_u32(__p: *const pair_u32_u32) -> *const u32 { &raw const (*__p).first }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_const_usize_vector_usize(__p: *mut pair_const_usize_vector_usize) -> *mut vector_usize {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_Slot_Statement_ptr(__p: *mut pair_Slot_Statement_ptr) -> *mut *mut Statement {
        &raw mut (*__p).second
    }

    #[inline]
    pub unsafe fn get_ce3d(__p: *const pair_d135) -> *const *const BuiltinFunction { &raw const (*__p).second }

    #[inline]
    pub unsafe fn __Cr_get_const_string_Entry_pair_const_string_Entry_ref_581_14f12(
        __p: *const __Cr_pair_const_string_Entry_2a43b,
    ) -> *const SelectorRegistry_const_Program_Entry {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_const_string_Entry_pair_const_string_Entry_ref_581_fbffd(
        __p: *const __Cr_pair_const_string_Entry_cdd78,
    ) -> *const SelectorRegistry_Generator_Entry {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn __Cr_get_const_string_Entry_pair_const_string_Entry_ref_581_b49c9(
        __p: *const __Cr_pair_const_string_Entry_90ce0,
    ) -> *const SelectorRegistry_Mutator_Entry {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_string_map_string_usize(
        __p: *const pair_const_string_map_string_usize,
    ) -> *const map_string_usize {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_string_usize(__p: *const pair_const_string_usize) -> *const usize {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_const_usize_SignatureInfo(
        __p: *const pair_const_usize_SignatureInfo,
    ) -> *const Fuzzer_SignatureInfo {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_string_f64(__p: *const pair_string_f64) -> *const f64 { &raw const (*__p).second }

    #[inline]
    pub unsafe fn get_string_JsonValue(__p: *const pair_string_JsonValue) -> *const JsonValue {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_string_view_Expression_ptr(
        __p: *const pair_string_view_Expression_ptr,
    ) -> *const *mut Expression {
        &raw const (*__p).second
    }

    #[inline]
    pub unsafe fn get_u32_f64(__p: *const pair_u32_f64) -> *const f64 { &raw const (*__p).second }

    #[inline]
    pub unsafe fn get_u32_u8(__p: *const pair_u32_u8) -> *const u8 { &raw const (*__p).second }

    #[inline]
    pub unsafe fn get_u32_u32(__p: *const pair_u32_u32) -> *const u32 { &raw const (*__p).second }
}

#[inline]
pub unsafe fn get_0_const_usize_vector_usize(__p: *mut pair_const_usize_vector_usize) -> *const usize {
    __get_pair_0::get_const_usize_vector_usize(__p)
}

#[inline]
pub unsafe fn get_0_Slot_Statement_ptr(__p: *mut pair_Slot_Statement_ptr) -> *mut Builder_Slot {
    __get_pair_0::get_Slot_Statement_ptr(__p)
}

#[inline]
pub unsafe fn get_1_const_usize_vector_usize(__p: *mut pair_const_usize_vector_usize) -> *mut vector_usize {
    __get_pair_1::get_const_usize_vector_usize(__p)
}

#[inline]
pub unsafe fn get_1_Slot_Statement_ptr(__p: *mut pair_Slot_Statement_ptr) -> *mut *mut Statement {
    __get_pair_1::get_Slot_Statement_ptr(__p)
}

#[inline]
pub unsafe fn get_0_66ef(__p: *const pair_d135) -> *const *const BuiltinGlobal { __get_pair_0::get_744c(__p) }

#[inline]
pub unsafe fn __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_6adb5(
    __p: *const __Cr_pair_const_string_Entry_2a43b,
) -> *const string {
    __get_pair_0::__Cr_get_const_string_Entry_pair_const_string_Entry_ref_558_2a515(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_77c53(
    __p: *const __Cr_pair_const_string_Entry_cdd78,
) -> *const string {
    __get_pair_0::__Cr_get_const_string_Entry_pair_const_string_Entry_ref_558_f0f59(__p)
}

#[inline]
pub unsafe fn __Cr_get_0_const_string_Entry_pair_const_string_Entry_ref_604_a3e08(
    __p: *const __Cr_pair_const_string_Entry_90ce0,
) -> *const string {
    __get_pair_0::__Cr_get_const_string_Entry_pair_const_string_Entry_ref_558_6a5f9(__p)
}

#[inline]
pub unsafe fn get_0_const_string_map_string_usize(__p: *const pair_const_string_map_string_usize) -> *const string {
    __get_pair_0::get_const_string_map_string_usize(__p)
}

#[inline]
pub unsafe fn get_0_const_string_usize(__p: *const pair_const_string_usize) -> *const string {
    __get_pair_0::get_const_string_usize(__p)
}

#[inline]
pub unsafe fn get_0_const_usize_SignatureInfo(__p: *const pair_const_usize_SignatureInfo) -> *const usize {
    __get_pair_0::get_const_usize_SignatureInfo(__p)
}

#[inline]
pub unsafe fn get_0_string_f64(__p: *const pair_string_f64) -> *const string { __get_pair_0::get_string_f64(__p) }

#[inline]
pub unsafe fn get_0_string_JsonValue(__p: *const pair_string_JsonValue) -> *const string {
    __get_pair_0::get_string_JsonValue(__p)
}

#[inline]
pub unsafe fn get_0_string_view_Expression_ptr(__p: *const pair_string_view_Expression_ptr) -> *const string_view {
    __get_pair_0::get_string_view_Expression_ptr(__p)
}

#[inline]
pub unsafe fn get_0_u32_f64(__p: *const pair_u32_f64) -> *const u32 { __get_pair_0::get_u32_f64(__p) }

#[inline]
pub unsafe fn get_0_u32_u8(__p: *const pair_u32_u8) -> *const u32 { __get_pair_0::get_u32_u8(__p) }

#[inline]
pub unsafe fn get_0_u32_u32(__p: *const pair_u32_u32) -> *const u32 { __get_pair_0::get_u32_u32(__p) }

#[inline]
pub unsafe fn get_1_c1cc(__p: *const pair_d135) -> *const *const BuiltinFunction { __get_pair_1::get_ce3d(__p) }

#[inline]
pub unsafe fn __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_574b2(
    __p: *const __Cr_pair_const_string_Entry_2a43b,
) -> *const SelectorRegistry_const_Program_Entry {
    __get_pair_1::__Cr_get_const_string_Entry_pair_const_string_Entry_ref_581_14f12(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_f30b9(
    __p: *const __Cr_pair_const_string_Entry_cdd78,
) -> *const SelectorRegistry_Generator_Entry {
    __get_pair_1::__Cr_get_const_string_Entry_pair_const_string_Entry_ref_581_fbffd(__p)
}

#[inline]
pub unsafe fn __Cr_get_1_const_string_Entry_pair_const_string_Entry_ref_604_9b946(
    __p: *const __Cr_pair_const_string_Entry_90ce0,
) -> *const SelectorRegistry_Mutator_Entry {
    __get_pair_1::__Cr_get_const_string_Entry_pair_const_string_Entry_ref_581_b49c9(__p)
}

#[inline]
pub unsafe fn get_1_const_string_map_string_usize(
    __p: *const pair_const_string_map_string_usize,
) -> *const map_string_usize {
    __get_pair_1::get_const_string_map_string_usize(__p)
}

#[inline]
pub unsafe fn get_1_const_string_usize(__p: *const pair_const_string_usize) -> *const usize {
    __get_pair_1::get_const_string_usize(__p)
}

#[inline]
pub unsafe fn get_1_const_usize_SignatureInfo(
    __p: *const pair_const_usize_SignatureInfo,
) -> *const Fuzzer_SignatureInfo {
    __get_pair_1::get_const_usize_SignatureInfo(__p)
}

#[inline]
pub unsafe fn get_1_string_f64(__p: *const pair_string_f64) -> *const f64 { __get_pair_1::get_string_f64(__p) }

#[inline]
pub unsafe fn get_1_string_JsonValue(__p: *const pair_string_JsonValue) -> *const JsonValue {
    __get_pair_1::get_string_JsonValue(__p)
}

#[inline]
pub unsafe fn get_1_string_view_Expression_ptr(__p: *const pair_string_view_Expression_ptr) -> *const *mut Expression {
    __get_pair_1::get_string_view_Expression_ptr(__p)
}

#[inline]
pub unsafe fn get_1_u32_f64(__p: *const pair_u32_f64) -> *const f64 { __get_pair_1::get_u32_f64(__p) }

#[inline]
pub unsafe fn get_1_u32_u8(__p: *const pair_u32_u8) -> *const u8 { __get_pair_1::get_u32_u8(__p) }

#[inline]
pub unsafe fn get_1_u32_u32(__p: *const pair_u32_u32) -> *const u32 { __get_pair_1::get_u32_u32(__p) }
