// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/in_out_result.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_5dc6, reverse_iterator___wrap_iter_u32_ptr, reverse_iterator_pair_Slot_Statement_ptr_ptr,
    reverse_iterator_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_Slot_Statement_ptr, pair_string_JsonValue, pair_string_view_i32,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::builder::{JsType, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction, OptionKey,
};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::fast::ast::{
    Expression, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::experimental::redline::generators::api_generators::{ApiGenerator, Param};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_string_view_ptr, __wrap_iter_u32_ptr};
use crate::src::copies::lib::__utility::pair::{pair_string_view_string_view, pair_u32_u32};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Param_ptr_Param_ptr {
    pub __in_: *const Param,
    pub __out_: *mut Param,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3594 {
    pub __in_: *const ApiGenerator,
    pub __out_: *mut ApiGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr {
    pub __in_: *const ArgSpec,
    pub __out_: *mut ArgSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_38b1 {
    pub __in_: *const BuiltinFunction,
    pub __out_: *mut BuiltinFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_599b {
    pub __in_: *const BuiltinGlobal,
    pub __out_: *mut BuiltinGlobal,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c212 {
    pub __in_: *const BuiltinType,
    pub __out_: *mut BuiltinType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3dba {
    pub __in_: *const CaptureTrigger,
    pub __out_: *mut CaptureTrigger,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_9c18 {
    pub __in_: *const *const Component,
    pub __out_: *mut *const Component,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_JsType_ptr_JsType_ptr {
    pub __in_: *const JsType,
    pub __out_: *mut JsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1dc5 {
    pub __in_: *const JsonValue,
    pub __out_: *mut JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_KnownKey_ptr_KnownKey_ptr {
    pub __in_: *const KnownKey,
    pub __out_: *mut KnownKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_47da {
    pub __in_: *const NativeFunction,
    pub __out_: *mut NativeFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b42b {
    pub __in_: *const OptionKey,
    pub __out_: *mut OptionKey,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b079 {
    pub __in_: *const ParamSpec,
    pub __out_: *mut ParamSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_baad {
    pub __in_: *const PrivateName,
    pub __out_: *mut PrivateName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6ef6 {
    pub __in_: *const ShapesGenerator,
    pub __out_: *mut ShapesGenerator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Variable_ptr_ptr_a1bf {
    pub __in_: *mut *const Variable,
    pub __out_: *mut *const Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Variable_ptr_Variable_ptr {
    pub __in_: *const Variable,
    pub __out_: *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_WasmType_ptr_WasmType_ptr {
    pub __in_: *const WasmType,
    pub __out_: *mut WasmType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2bee {
    pub __in_: *const pair_string_JsonValue,
    pub __out_: *mut pair_string_JsonValue,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_1cd5 {
    pub __in_: *const pair_string_string,
    pub __out_: *mut pair_string_string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5458 {
    pub __in_: *const pair_string_view_i32,
    pub __out_: *mut pair_string_view_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f59a {
    pub __in_: *const pair_string_view_string_view,
    pub __out_: *mut pair_string_view_string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6ca4 {
    pub __in_: *const pair_u32_u32,
    pub __out_: *mut pair_u32_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_string_view_ptr_string_ptr {
    pub __in_: *const string_view,
    pub __out_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2325 {
    pub __in_: *const string_view,
    pub __out_: *mut string_view,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_48ea {
    pub __in_: *const *mut FakeComponent,
    pub __out_: *mut *mut FakeComponent,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0c44 {
    pub __in_: *mut BuiltinFunction,
    pub __out_: *mut BuiltinFunction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3967 {
    pub __in_: *const *mut Generator,
    pub __out_: *mut *mut Generator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_JsType_ptr_JsType_ptr {
    pub __in_: *mut JsType,
    pub __out_: *mut JsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b0df {
    pub __in_: *const *mut Mutator,
    pub __out_: *mut *mut Mutator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_PrivateName_ptr_PrivateName_ptr {
    pub __in_: *mut PrivateName,
    pub __out_: *mut PrivateName,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Variable_ptr_Variable_ptr {
    pub __in_: *mut Variable,
    pub __out_: *mut Variable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_WasmType_ptr_WasmType_ptr {
    pub __in_: *mut WasmType,
    pub __out_: *mut WasmType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
    pub __in_: *mut *mut Binding,
    pub __out_: *mut *mut Binding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_44b9 {
    pub __in_: *mut *mut Expression,
    pub __out_: *mut *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2c53 {
    pub __in_: *const *mut Expression,
    pub __out_: *mut *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    pub __in_: *mut *mut Node,
    pub __out_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    pub __in_: *const *mut Node,
    pub __out_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
    pub __in_: *mut *mut Scope,
    pub __out_: *mut *mut Scope,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_97b2 {
    pub __in_: *mut *mut Statement,
    pub __out_: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e07f {
    pub __in_: *const *mut Statement,
    pub __out_: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_d36b {
    pub __in_: *mut *mut SwitchCase,
    pub __out_: *mut *mut SwitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_23b6 {
    pub __in_: *const *mut SwitchCase,
    pub __out_: *mut *mut SwitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_4e10 {
    pub __in_: *const *mut TemplateElement,
    pub __out_: *mut *mut TemplateElement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2a7f {
    pub __in_: *mut *mut VariableDeclarator,
    pub __out_: *mut *mut VariableDeclarator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_bc79 {
    pub __in_: *const *mut VariableDeclarator,
    pub __out_: *mut *mut VariableDeclarator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_8004 {
    pub __in_: __wrap_iter_const_string_ptr,
    pub __out_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_eda2 {
    pub __in_: __wrap_iter_const_string_view_ptr,
    pub __out_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_5c8e {
    pub __in_: __wrap_iter_JsType_ptr,
    pub __out_: *mut JsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_c96b {
    pub __in_: __wrap_iter_WasmType_ptr,
    pub __out_: *mut WasmType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_e960 {
    pub __in_: __wrap_iter_Expression_ptr_ptr,
    pub __out_: *mut *mut Expression,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_f8e2 {
    pub __in_: __wrap_iter_Node_ptr_ptr,
    pub __out_: *mut *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_3233 {
    pub __in_: __wrap_iter_Statement_ptr_ptr,
    pub __out_: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_80e8 {
    pub __in_: __wrap_iter_const_Statement_ptr_ptr,
    pub __out_: *mut *mut Statement,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_34ed {
    pub __in_: __wrap_iter_SwitchCase_ptr_ptr,
    pub __out_: *mut *mut SwitchCase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_0e41 {
    pub __in_: __wrap_iter_VariableDeclarator_ptr_ptr,
    pub __out_: *mut *mut VariableDeclarator,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_95f1 {
    pub __in_: __wrap_iter_string_ptr,
    pub __out_: *mut string,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_b3f3 {
    pub __in_: __wrap_iter_u32_ptr,
    pub __out_: __wrap_iter_u32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_475a {
    pub __in_: __wrap_iter_u32_ptr,
    pub __out_: back_insert_iterator_vector_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result___wrap_iter_u32_ptr_u32_ptr {
    pub __in_: __wrap_iter_u32_ptr,
    pub __out_: *mut u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_6831 {
    pub __in_: *mut pair_Slot_Statement_ptr,
    pub __out_: __wrap_iter_pair_Slot_Statement_ptr_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2ffd {
    pub __in_: *mut pair_Slot_Statement_ptr,
    pub __out_: *mut pair_Slot_Statement_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_deae {
    pub __in_: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    pub __out_: reverse_iterator_5dc6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_91fa {
    pub __in_: reverse_iterator_u32_ptr,
    pub __out_: reverse_iterator___wrap_iter_u32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_2dba {
    pub __in_: *mut *mut vector_ArgSpec,
    pub __out_: *mut *mut vector_ArgSpec,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_u32_ptr___wrap_iter_u32_ptr {
    pub __in_: *mut u32,
    pub __out_: __wrap_iter_u32_ptr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __in_out_result_u32_ptr_bcd9 {
    pub __in_: *mut u32,
    pub __out_: back_insert_iterator_vector_u32,
}
