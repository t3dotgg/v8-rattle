//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_iter.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_5dc6, reverse_iterator___wrap_iter_u32_ptr, reverse_iterator_pair_Slot_Statement_ptr_ptr,
    reverse_iterator_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_Tunable_ptr_ptr_cd559, __wrap_iter_Expression_ptr_ptr, __wrap_iter_Generator_ptr_ptr,
    __wrap_iter_Identifier_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_Tunable_ptr_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __wrap_iter_vector_usize_ptr,
};
use crate::experimental::redline::copies::lib::__memory::pointer_traits::{
    __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9,
    __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_f9a77,
    __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8, __to_address_3742, __to_address_563b,
    __to_address_AmplifyStrategyInfo, __to_address_ApiGenerator, __to_address_ArgSpec, __to_address_Binding_ptr,
    __to_address_BuiltinFunction, __to_address_BuiltinGlobal, __to_address_BuiltinType, __to_address_CaptureTrigger,
    __to_address_Expression_ptr, __to_address_FakeComponent_ptr, __to_address_Generator_ptr, __to_address_JsType,
    __to_address_JsonValue, __to_address_KnownKey, __to_address_Mutator_ptr, __to_address_NativeFunction,
    __to_address_Node_ptr, __to_address_OptionKey, __to_address_Param, __to_address_ParamSpec,
    __to_address_PrivateName, __to_address_ProgramPtr, __to_address_Rule, __to_address_Scope_ptr,
    __to_address_ShapesGenerator, __to_address_Statement_ptr, __to_address_SwitchCase_ptr,
    __to_address_TemplateElement_ptr, __to_address_Variable, __to_address_VariableDeclarator_ptr,
    __to_address_WasmType, __to_address___wrap_iter_Expression_ptr_ptr_0, __to_address___wrap_iter_Generator_ptr_ptr_0,
    __to_address___wrap_iter_Identifier_ptr_ptr_0, __to_address___wrap_iter_JsType_ptr_0,
    __to_address___wrap_iter_Node_ptr_ptr_0, __to_address___wrap_iter_Statement_ptr_ptr_0,
    __to_address___wrap_iter_SwitchCase_ptr_ptr_0, __to_address___wrap_iter_Tunable_ptr_ptr_0,
    __to_address___wrap_iter_WasmType_ptr_0, __to_address___wrap_iter_string_view_ptr_0,
    __to_address___wrap_iter_vector_usize_ptr_0, __to_address_be3d, __to_address_c8ff,
    __to_address_const_AmplifyStrategyInfo, __to_address_const_ApiGenerator, __to_address_const_ArgSpec,
    __to_address_const_BuiltinFunction, __to_address_const_BuiltinGlobal, __to_address_const_BuiltinType,
    __to_address_const_CaptureTrigger, __to_address_const_Expression_ptr, __to_address_const_FakeComponent_ptr,
    __to_address_const_Generator_ptr, __to_address_const_JsType, __to_address_const_JsonValue,
    __to_address_const_KnownKey, __to_address_const_Mutator_ptr, __to_address_const_NativeFunction,
    __to_address_const_Node_ptr, __to_address_const_OptionKey, __to_address_const_Param, __to_address_const_ParamSpec,
    __to_address_const_PrivateName, __to_address_const_ProgramPtr, __to_address_const_Rule,
    __to_address_const_ShapesGenerator, __to_address_const_Statement_ptr, __to_address_const_SwitchCase_ptr,
    __to_address_const_TemplateElement_ptr, __to_address_const_Variable, __to_address_const_VariableDeclarator_ptr,
    __to_address_const_Variable_ptr, __to_address_const_WasmType, __to_address_const_pair_string_JsonValue,
    __to_address_const_pair_string_view_i32, __to_address_const_pair_u32_f64, __to_address_const_pair_u32_u32,
    __to_address_faca, __to_address_pair_Slot_Statement_ptr, __to_address_pair_string_JsonValue,
    __to_address_pair_string_view_i32, __to_address_pair_string_view_string_view, __to_address_pair_u32_f64,
    __to_address_string_ptr, __to_address_vector_ArgSpec_ptr,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_Slot_Statement_ptr, pair_string_JsonValue, pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::builder::{JsType, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction, OptionKey,
};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::core_::tunable::Tunable;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::fast::ast::{
    Expression, Identifier, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::experimental::redline::generators::api_generators::{ApiGenerator, Param};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_impl_const_pair_string_string_ptr_1, __unwrap_iter_impl_string_ptr_ptr_1,
};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::deque::__deque_iterator_string_8526;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__algorithm::unwrap_iter::{__unwrap_iter_impl_5a24, __unwrap_iter_impl___wrap_iter_u32_ptr_1};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_string_view_ptr, __wrap_iter_string_view_ptr, __wrap_iter_u32_ptr,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __to_address_2588, __to_address___wrap_iter_u32_ptr_0, __to_address_const_pair_string_string,
    __to_address_const_string_view,
};
use crate::src::copies::lib::__utility::pair::{pair_string_view_string_view, pair_u32_u32};

// Default case - we can't unwrap anything
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_4149 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_5839 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_6b18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_2647 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_934e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_reverse_iterator_u32_ptr_0 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_5839 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: back_insert_iterator_vector_u32,
        __iter: back_insert_iterator_vector_u32,
    ) -> back_insert_iterator_vector_u32 {
        __iter
    }
}

impl __unwrap_iter_impl_6b18 {
    #[inline]
    pub unsafe fn __rewrap(p1: reverse_iterator_5dc6, __iter: reverse_iterator_5dc6) -> reverse_iterator_5dc6 { __iter }
}

impl __unwrap_iter_impl_2647 {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator___wrap_iter_u32_ptr,
        __iter: reverse_iterator___wrap_iter_u32_ptr,
    ) -> reverse_iterator___wrap_iter_u32_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_934e {
    #[inline]
    pub unsafe fn __rewrap(
        p1: reverse_iterator_pair_Slot_Statement_ptr_ptr,
        __iter: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    ) -> reverse_iterator_pair_Slot_Statement_ptr_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_reverse_iterator_u32_ptr_0 {
    #[inline]
    pub unsafe fn __rewrap(p1: reverse_iterator_u32_ptr, __iter: reverse_iterator_u32_ptr) -> reverse_iterator_u32_ptr {
        __iter
    }
}

impl __unwrap_iter_impl_4149 {
    #[inline]
    pub unsafe fn __unwrap(__i: __deque_iterator_string_8526) -> __deque_iterator_string_8526 { __i }
}

impl __unwrap_iter_impl_5839 {
    #[inline]
    pub unsafe fn __unwrap(__i: back_insert_iterator_vector_u32) -> back_insert_iterator_vector_u32 { __i }
}

impl __unwrap_iter_impl_6b18 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_5dc6) -> reverse_iterator_5dc6 { __i }
}

impl __unwrap_iter_impl_2647 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator___wrap_iter_u32_ptr) -> reverse_iterator___wrap_iter_u32_ptr { __i }
}

impl __unwrap_iter_impl_934e {
    #[inline]
    pub unsafe fn __unwrap(
        __i: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    ) -> reverse_iterator_pair_Slot_Statement_ptr_ptr {
        __i
    }
}

impl __unwrap_iter_impl_reverse_iterator_u32_ptr_0 {
    #[inline]
    pub unsafe fn __unwrap(__i: reverse_iterator_u32_ptr) -> reverse_iterator_u32_ptr { __i }
}

// It's a contiguous iterator, so we can use a raw pointer instead
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Param_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Rule_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_AmplifyStrategyInfo_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ApiGenerator_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ArgSpec_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BuiltinFunction_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BuiltinGlobal_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_BuiltinType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_CaptureTrigger_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Component_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Component_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_JsType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_JsonValue_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_KnownKey_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_NativeFunction_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_OptionKey_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ParamSpec_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_PrivateName_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ShapesGenerator_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Tunable_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Variable_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Variable_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_WasmType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_bd05 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_string_view_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_9f5d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_u32_f64_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_pair_u32_u32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_ProgramPtr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_string_view_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_FakeComponent_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_FakeComponent_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Param_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Rule_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_AmplifyStrategyInfo_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ApiGenerator_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ArgSpec_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BuiltinFunction_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BuiltinGlobal_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_BuiltinType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_CaptureTrigger_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Generator_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Generator_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_JsType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_JsonValue_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_KnownKey_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Mutator_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Mutator_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_NativeFunction_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_OptionKey_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ParamSpec_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_PrivateName_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ShapesGenerator_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Variable_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_WasmType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Binding_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Expression_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Expression_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Scope_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_Statement_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_Statement_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_SwitchCase_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_SwitchCase_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_TemplateElement_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_const_TemplateElement_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_VariableDeclarator_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_cb3b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Tunable_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Generator_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_JsType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1e90 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_WasmType_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Expression_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Identifier_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_Statement_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_eba1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_SwitchCase_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_1da1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_c5f8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_string_view_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl___wrap_iter_vector_usize_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_Slot_Statement_ptr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_string_JsonValue_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_string_view_i32_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_bfcf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_pair_u32_f64_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_ProgramPtr_ptr_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unwrap_iter_impl_vector_ArgSpec_ptr_ptr_1 {
    pub _empty: u8,
}

impl __unwrap_iter_impl_const_Param_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const Param, __unwrapped_iter: *const Param) -> *const Param {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Param(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ApiGenerator_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ApiGenerator,
        __unwrapped_iter: *const ApiGenerator,
    ) -> *const ApiGenerator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ApiGenerator(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ArgSpec_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const ArgSpec, __unwrapped_iter: *const ArgSpec) -> *const ArgSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ArgSpec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_BuiltinFunction_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const BuiltinFunction,
        __unwrapped_iter: *const BuiltinFunction,
    ) -> *const BuiltinFunction {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_BuiltinFunction(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_BuiltinGlobal_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const BuiltinGlobal,
        __unwrapped_iter: *const BuiltinGlobal,
    ) -> *const BuiltinGlobal {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_BuiltinGlobal(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_BuiltinType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const BuiltinType,
        __unwrapped_iter: *const BuiltinType,
    ) -> *const BuiltinType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_BuiltinType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_CaptureTrigger_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const CaptureTrigger,
        __unwrapped_iter: *const CaptureTrigger,
    ) -> *const CaptureTrigger {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_CaptureTrigger(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Component_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *const Component,
        __unwrapped_iter: *mut *const Component,
    ) -> *mut *const Component {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_const_Component_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *const Component,
        __unwrapped_iter: *const *const Component,
    ) -> *const *const Component {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_f9a77(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_const_JsType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const JsType, __unwrapped_iter: *const JsType) -> *const JsType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_JsType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_JsonValue_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const JsonValue, __unwrapped_iter: *const JsonValue) -> *const JsonValue {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_JsonValue(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_KnownKey_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const KnownKey, __unwrapped_iter: *const KnownKey) -> *const KnownKey {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_KnownKey(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_NativeFunction_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const NativeFunction,
        __unwrapped_iter: *const NativeFunction,
    ) -> *const NativeFunction {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_NativeFunction(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_OptionKey_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const OptionKey, __unwrapped_iter: *const OptionKey) -> *const OptionKey {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_OptionKey(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ParamSpec_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const ParamSpec, __unwrapped_iter: *const ParamSpec) -> *const ParamSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ParamSpec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_PrivateName_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const PrivateName,
        __unwrapped_iter: *const PrivateName,
    ) -> *const PrivateName {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_PrivateName(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_ShapesGenerator_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const ShapesGenerator,
        __unwrapped_iter: *const ShapesGenerator,
    ) -> *const ShapesGenerator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_ShapesGenerator(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Tunable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *const Tunable,
        __unwrapped_iter: *mut *const Tunable,
    ) -> *mut *const Tunable {
        __orig_iter.offset(rt::ptr_diff(
            __unwrapped_iter,
            __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8(__orig_iter),
        ))
    }
}

impl __unwrap_iter_impl_Variable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *const Variable,
        __unwrapped_iter: *mut *const Variable,
    ) -> *mut *const Variable {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Variable_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Variable_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const Variable, __unwrapped_iter: *const Variable) -> *const Variable {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Variable(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_WasmType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const WasmType, __unwrapped_iter: *const WasmType) -> *const WasmType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_WasmType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_bd05 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const pair_string_JsonValue,
        __unwrapped_iter: *const pair_string_JsonValue,
    ) -> *const pair_string_JsonValue {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_pair_string_JsonValue(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_pair_string_string_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const pair_string_string,
        __unwrapped_iter: *const pair_string_string,
    ) -> *const pair_string_string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_pair_string_string(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_pair_string_view_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const pair_string_view_i32,
        __unwrapped_iter: *const pair_string_view_i32,
    ) -> *const pair_string_view_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_pair_string_view_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_9f5d {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const pair_string_view_string_view,
        __unwrapped_iter: *const pair_string_view_string_view,
    ) -> *const pair_string_view_string_view {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_563b(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_pair_u32_u32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const pair_u32_u32,
        __unwrapped_iter: *const pair_u32_u32,
    ) -> *const pair_u32_u32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_pair_u32_u32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_string_view_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const string_view,
        __unwrapped_iter: *const string_view,
    ) -> *const string_view {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_string_view(__orig_iter)))
    }
}

impl __unwrap_iter_impl_FakeComponent_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut FakeComponent,
        __unwrapped_iter: *mut *mut FakeComponent,
    ) -> *mut *mut FakeComponent {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_FakeComponent_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_FakeComponent_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut FakeComponent,
        __unwrapped_iter: *const *mut FakeComponent,
    ) -> *const *mut FakeComponent {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_FakeComponent_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Param_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Param, __unwrapped_iter: *mut Param) -> *mut Param {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Param(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Rule_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Rule, __unwrapped_iter: *mut Rule) -> *mut Rule {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Rule(__orig_iter)))
    }
}

impl __unwrap_iter_impl_AmplifyStrategyInfo_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut AmplifyStrategyInfo,
        __unwrapped_iter: *mut AmplifyStrategyInfo,
    ) -> *mut AmplifyStrategyInfo {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_AmplifyStrategyInfo(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ApiGenerator_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ApiGenerator, __unwrapped_iter: *mut ApiGenerator) -> *mut ApiGenerator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ApiGenerator(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ArgSpec_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ArgSpec, __unwrapped_iter: *mut ArgSpec) -> *mut ArgSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ArgSpec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BuiltinFunction_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut BuiltinFunction,
        __unwrapped_iter: *mut BuiltinFunction,
    ) -> *mut BuiltinFunction {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BuiltinFunction(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BuiltinGlobal_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut BuiltinGlobal,
        __unwrapped_iter: *mut BuiltinGlobal,
    ) -> *mut BuiltinGlobal {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BuiltinGlobal(__orig_iter)))
    }
}

impl __unwrap_iter_impl_BuiltinType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut BuiltinType, __unwrapped_iter: *mut BuiltinType) -> *mut BuiltinType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_BuiltinType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_CaptureTrigger_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut CaptureTrigger,
        __unwrapped_iter: *mut CaptureTrigger,
    ) -> *mut CaptureTrigger {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_CaptureTrigger(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Generator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Generator,
        __unwrapped_iter: *mut *mut Generator,
    ) -> *mut *mut Generator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Generator_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Generator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Generator,
        __unwrapped_iter: *const *mut Generator,
    ) -> *const *mut Generator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Generator_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_JsType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut JsType, __unwrapped_iter: *mut JsType) -> *mut JsType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_JsType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_JsonValue_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut JsonValue, __unwrapped_iter: *mut JsonValue) -> *mut JsonValue {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_JsonValue(__orig_iter)))
    }
}

impl __unwrap_iter_impl_KnownKey_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut KnownKey, __unwrapped_iter: *mut KnownKey) -> *mut KnownKey {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_KnownKey(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Mutator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Mutator, __unwrapped_iter: *mut *mut Mutator) -> *mut *mut Mutator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Mutator_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Mutator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Mutator,
        __unwrapped_iter: *const *mut Mutator,
    ) -> *const *mut Mutator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Mutator_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_NativeFunction_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut NativeFunction,
        __unwrapped_iter: *mut NativeFunction,
    ) -> *mut NativeFunction {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_NativeFunction(__orig_iter)))
    }
}

impl __unwrap_iter_impl_OptionKey_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut OptionKey, __unwrapped_iter: *mut OptionKey) -> *mut OptionKey {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_OptionKey(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ParamSpec_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ParamSpec, __unwrapped_iter: *mut ParamSpec) -> *mut ParamSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ParamSpec(__orig_iter)))
    }
}

impl __unwrap_iter_impl_PrivateName_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut PrivateName, __unwrapped_iter: *mut PrivateName) -> *mut PrivateName {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_PrivateName(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ShapesGenerator_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut ShapesGenerator,
        __unwrapped_iter: *mut ShapesGenerator,
    ) -> *mut ShapesGenerator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ShapesGenerator(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Variable_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut Variable, __unwrapped_iter: *mut Variable) -> *mut Variable {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Variable(__orig_iter)))
    }
}

impl __unwrap_iter_impl_WasmType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut WasmType, __unwrapped_iter: *mut WasmType) -> *mut WasmType {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_WasmType(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Binding_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Binding, __unwrapped_iter: *mut *mut Binding) -> *mut *mut Binding {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Binding_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Expression,
        __unwrapped_iter: *mut *mut Expression,
    ) -> *mut *mut Expression {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Expression_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Expression,
        __unwrapped_iter: *const *mut Expression,
    ) -> *const *mut Expression {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Expression_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Node, __unwrapped_iter: *mut *mut Node) -> *mut *mut Node {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Node_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *const *mut Node, __unwrapped_iter: *const *mut Node) -> *const *mut Node {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Node_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Scope_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut *mut Scope, __unwrapped_iter: *mut *mut Scope) -> *mut *mut Scope {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Scope_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut Statement,
        __unwrapped_iter: *mut *mut Statement,
    ) -> *mut *mut Statement {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_Statement_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut Statement,
        __unwrapped_iter: *const *mut Statement,
    ) -> *const *mut Statement {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_Statement_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_SwitchCase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut SwitchCase,
        __unwrapped_iter: *mut *mut SwitchCase,
    ) -> *mut *mut SwitchCase {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_SwitchCase_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_SwitchCase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut SwitchCase,
        __unwrapped_iter: *const *mut SwitchCase,
    ) -> *const *mut SwitchCase {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_SwitchCase_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_TemplateElement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut TemplateElement,
        __unwrapped_iter: *mut *mut TemplateElement,
    ) -> *mut *mut TemplateElement {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_TemplateElement_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_TemplateElement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut TemplateElement,
        __unwrapped_iter: *const *mut TemplateElement,
    ) -> *const *mut TemplateElement {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_TemplateElement_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_VariableDeclarator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut VariableDeclarator,
        __unwrapped_iter: *mut *mut VariableDeclarator,
    ) -> *mut *mut VariableDeclarator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_VariableDeclarator_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_cb3b {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *const *mut VariableDeclarator,
        __unwrapped_iter: *const *mut VariableDeclarator,
    ) -> *const *mut VariableDeclarator {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_const_VariableDeclarator_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_5a24 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_string_view_ptr,
        __unwrapped_iter: *const string_view,
    ) -> __wrap_iter_const_string_view_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_2588(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Generator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Generator_ptr_ptr,
        __unwrapped_iter: *mut *mut Generator,
    ) -> __wrap_iter_Generator_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Generator_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_JsType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_JsType_ptr,
        __unwrapped_iter: *mut JsType,
    ) -> __wrap_iter_JsType_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_JsType_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_WasmType_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_WasmType_ptr,
        __unwrapped_iter: *mut WasmType,
    ) -> __wrap_iter_WasmType_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_WasmType_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Expression_ptr_ptr,
        __unwrapped_iter: *mut *mut Expression,
    ) -> __wrap_iter_Expression_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Expression_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Identifier_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Identifier_ptr_ptr,
        __unwrapped_iter: *mut *mut Identifier,
    ) -> __wrap_iter_Identifier_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Identifier_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Node_ptr_ptr,
        __unwrapped_iter: *mut *mut Node,
    ) -> __wrap_iter_Node_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Node_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_Statement_ptr_ptr,
        __unwrapped_iter: *mut *mut Statement,
    ) -> __wrap_iter_Statement_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_Statement_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_eba1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_const_Statement_ptr_ptr,
        __unwrapped_iter: *const *mut Statement,
    ) -> __wrap_iter_const_Statement_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_3742(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_SwitchCase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_SwitchCase_ptr_ptr,
        __unwrapped_iter: *mut *mut SwitchCase,
    ) -> __wrap_iter_SwitchCase_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_SwitchCase_ptr_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_1da1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_VariableDeclarator_ptr_ptr,
        __unwrapped_iter: *mut *mut VariableDeclarator,
    ) -> __wrap_iter_VariableDeclarator_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_c8ff(__orig_iter)))
    }
}

impl __unwrap_iter_impl_c5f8 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_pair_Slot_Statement_ptr_ptr,
        __unwrapped_iter: *mut pair_Slot_Statement_ptr,
    ) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address_be3d(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_string_view_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: __wrap_iter_string_view_ptr,
        __unwrapped_iter: *mut string_view,
    ) -> __wrap_iter_string_view_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_string_view_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl___wrap_iter_u32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: __wrap_iter_u32_ptr, __unwrapped_iter: *mut u32) -> __wrap_iter_u32_ptr {
        __orig_iter.op_add(rt::ptr_diff(__unwrapped_iter, __to_address___wrap_iter_u32_ptr_0(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_Slot_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_Slot_Statement_ptr,
        __unwrapped_iter: *mut pair_Slot_Statement_ptr,
    ) -> *mut pair_Slot_Statement_ptr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_Slot_Statement_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_string_JsonValue_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_string_JsonValue,
        __unwrapped_iter: *mut pair_string_JsonValue,
    ) -> *mut pair_string_JsonValue {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_string_JsonValue(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_string_view_i32_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_string_view_i32,
        __unwrapped_iter: *mut pair_string_view_i32,
    ) -> *mut pair_string_view_i32 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_string_view_i32(__orig_iter)))
    }
}

impl __unwrap_iter_impl_bfcf {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut pair_string_view_string_view,
        __unwrapped_iter: *mut pair_string_view_string_view,
    ) -> *mut pair_string_view_string_view {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_string_view_string_view(__orig_iter)))
    }
}

impl __unwrap_iter_impl_pair_u32_f64_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut pair_u32_f64, __unwrapped_iter: *mut pair_u32_f64) -> *mut pair_u32_f64 {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_pair_u32_f64(__orig_iter)))
    }
}

impl __unwrap_iter_impl_ProgramPtr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(__orig_iter: *mut ProgramPtr, __unwrapped_iter: *mut ProgramPtr) -> *mut ProgramPtr {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_ProgramPtr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_string_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___rewrap_string_ptr_ptr_string_ptr_ptr_ed5fe(
        __orig_iter: *mut *mut string,
        __unwrapped_iter: *mut *mut string,
    ) -> *mut *mut string {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_string_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_vector_ArgSpec_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __rewrap(
        __orig_iter: *mut *mut vector_ArgSpec,
        __unwrapped_iter: *mut *mut vector_ArgSpec,
    ) -> *mut *mut vector_ArgSpec {
        __orig_iter.offset(rt::ptr_diff(__unwrapped_iter, __to_address_vector_ArgSpec_ptr(__orig_iter)))
    }
}

impl __unwrap_iter_impl_const_Param_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Param) -> *const Param { __to_address_const_Param(__i) }
}

impl __unwrap_iter_impl_const_Rule_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Rule) -> *const Rule { __to_address_const_Rule(__i) }
}

impl __unwrap_iter_impl_const_AmplifyStrategyInfo_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const AmplifyStrategyInfo) -> *const AmplifyStrategyInfo {
        __to_address_const_AmplifyStrategyInfo(__i)
    }
}

impl __unwrap_iter_impl_const_ApiGenerator_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ApiGenerator) -> *const ApiGenerator { __to_address_const_ApiGenerator(__i) }
}

impl __unwrap_iter_impl_const_ArgSpec_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ArgSpec) -> *const ArgSpec { __to_address_const_ArgSpec(__i) }
}

impl __unwrap_iter_impl_const_BuiltinFunction_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const BuiltinFunction) -> *const BuiltinFunction {
        __to_address_const_BuiltinFunction(__i)
    }
}

impl __unwrap_iter_impl_const_BuiltinGlobal_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const BuiltinGlobal) -> *const BuiltinGlobal { __to_address_const_BuiltinGlobal(__i) }
}

impl __unwrap_iter_impl_const_BuiltinType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const BuiltinType) -> *const BuiltinType { __to_address_const_BuiltinType(__i) }
}

impl __unwrap_iter_impl_const_CaptureTrigger_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const CaptureTrigger) -> *const CaptureTrigger {
        __to_address_const_CaptureTrigger(__i)
    }
}

impl __unwrap_iter_impl_Component_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const Component) -> *mut *const Component {
        __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_1e8b9(__i)
    }
}

impl __unwrap_iter_impl_const_Component_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *const Component) -> *const *const Component {
        __Cr___to_address_const_Component_ptr_Component_ptr_ptr_141_f9a77(__i)
    }
}

impl __unwrap_iter_impl_const_JsType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const JsType) -> *const JsType { __to_address_const_JsType(__i) }
}

impl __unwrap_iter_impl_const_JsonValue_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const JsonValue) -> *const JsonValue { __to_address_const_JsonValue(__i) }
}

impl __unwrap_iter_impl_const_KnownKey_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const KnownKey) -> *const KnownKey { __to_address_const_KnownKey(__i) }
}

impl __unwrap_iter_impl_const_NativeFunction_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const NativeFunction) -> *const NativeFunction {
        __to_address_const_NativeFunction(__i)
    }
}

impl __unwrap_iter_impl_const_OptionKey_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const OptionKey) -> *const OptionKey { __to_address_const_OptionKey(__i) }
}

impl __unwrap_iter_impl_const_ParamSpec_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ParamSpec) -> *const ParamSpec { __to_address_const_ParamSpec(__i) }
}

impl __unwrap_iter_impl_const_PrivateName_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const PrivateName) -> *const PrivateName { __to_address_const_PrivateName(__i) }
}

impl __unwrap_iter_impl_const_ShapesGenerator_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ShapesGenerator) -> *const ShapesGenerator {
        __to_address_const_ShapesGenerator(__i)
    }
}

impl __unwrap_iter_impl_Tunable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const Tunable) -> *mut *const Tunable {
        __Cr___to_address_const_Tunable_ptr_Tunable_ptr_ptr_141_824f8(__i)
    }
}

impl __unwrap_iter_impl_Variable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *const Variable) -> *mut *const Variable { __to_address_const_Variable_ptr(__i) }
}

impl __unwrap_iter_impl_const_Variable_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const Variable) -> *const Variable { __to_address_const_Variable(__i) }
}

impl __unwrap_iter_impl_const_WasmType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const WasmType) -> *const WasmType { __to_address_const_WasmType(__i) }
}

impl __unwrap_iter_impl_bd05 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_string_JsonValue) -> *const pair_string_JsonValue {
        __to_address_const_pair_string_JsonValue(__i)
    }
}

impl __unwrap_iter_impl_const_pair_string_view_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_string_view_i32) -> *const pair_string_view_i32 {
        __to_address_const_pair_string_view_i32(__i)
    }
}

impl __unwrap_iter_impl_9f5d {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_string_view_string_view) -> *const pair_string_view_string_view {
        __to_address_563b(__i)
    }
}

impl __unwrap_iter_impl_const_pair_u32_f64_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_u32_f64) -> *const pair_u32_f64 { __to_address_const_pair_u32_f64(__i) }
}

impl __unwrap_iter_impl_const_pair_u32_u32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const pair_u32_u32) -> *const pair_u32_u32 { __to_address_const_pair_u32_u32(__i) }
}

impl __unwrap_iter_impl_const_ProgramPtr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const ProgramPtr) -> *const ProgramPtr { __to_address_const_ProgramPtr(__i) }
}

impl __unwrap_iter_impl_const_string_view_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const string_view) -> *const string_view { __to_address_const_string_view(__i) }
}

impl __unwrap_iter_impl_FakeComponent_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut FakeComponent) -> *mut *mut FakeComponent {
        __to_address_FakeComponent_ptr(__i)
    }
}

impl __unwrap_iter_impl_const_FakeComponent_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut FakeComponent) -> *const *mut FakeComponent {
        __to_address_const_FakeComponent_ptr(__i)
    }
}

impl __unwrap_iter_impl_Param_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Param) -> *mut Param { __to_address_Param(__i) }
}

impl __unwrap_iter_impl_Rule_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Rule) -> *mut Rule { __to_address_Rule(__i) }
}

impl __unwrap_iter_impl_AmplifyStrategyInfo_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut AmplifyStrategyInfo) -> *mut AmplifyStrategyInfo {
        __to_address_AmplifyStrategyInfo(__i)
    }
}

impl __unwrap_iter_impl_ApiGenerator_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ApiGenerator) -> *mut ApiGenerator { __to_address_ApiGenerator(__i) }
}

impl __unwrap_iter_impl_ArgSpec_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ArgSpec) -> *mut ArgSpec { __to_address_ArgSpec(__i) }
}

impl __unwrap_iter_impl_BuiltinFunction_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BuiltinFunction) -> *mut BuiltinFunction { __to_address_BuiltinFunction(__i) }
}

impl __unwrap_iter_impl_BuiltinGlobal_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BuiltinGlobal) -> *mut BuiltinGlobal { __to_address_BuiltinGlobal(__i) }
}

impl __unwrap_iter_impl_BuiltinType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut BuiltinType) -> *mut BuiltinType { __to_address_BuiltinType(__i) }
}

impl __unwrap_iter_impl_CaptureTrigger_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut CaptureTrigger) -> *mut CaptureTrigger { __to_address_CaptureTrigger(__i) }
}

impl __unwrap_iter_impl_Generator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Generator) -> *mut *mut Generator { __to_address_Generator_ptr(__i) }
}

impl __unwrap_iter_impl_const_Generator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Generator) -> *const *mut Generator {
        __to_address_const_Generator_ptr(__i)
    }
}

impl __unwrap_iter_impl_JsType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut JsType) -> *mut JsType { __to_address_JsType(__i) }
}

impl __unwrap_iter_impl_JsonValue_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut JsonValue) -> *mut JsonValue { __to_address_JsonValue(__i) }
}

impl __unwrap_iter_impl_KnownKey_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut KnownKey) -> *mut KnownKey { __to_address_KnownKey(__i) }
}

impl __unwrap_iter_impl_Mutator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Mutator) -> *mut *mut Mutator { __to_address_Mutator_ptr(__i) }
}

impl __unwrap_iter_impl_const_Mutator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Mutator) -> *const *mut Mutator { __to_address_const_Mutator_ptr(__i) }
}

impl __unwrap_iter_impl_NativeFunction_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut NativeFunction) -> *mut NativeFunction { __to_address_NativeFunction(__i) }
}

impl __unwrap_iter_impl_OptionKey_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut OptionKey) -> *mut OptionKey { __to_address_OptionKey(__i) }
}

impl __unwrap_iter_impl_ParamSpec_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ParamSpec) -> *mut ParamSpec { __to_address_ParamSpec(__i) }
}

impl __unwrap_iter_impl_PrivateName_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut PrivateName) -> *mut PrivateName { __to_address_PrivateName(__i) }
}

impl __unwrap_iter_impl_ShapesGenerator_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ShapesGenerator) -> *mut ShapesGenerator { __to_address_ShapesGenerator(__i) }
}

impl __unwrap_iter_impl_Variable_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut Variable) -> *mut Variable { __to_address_Variable(__i) }
}

impl __unwrap_iter_impl_WasmType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut WasmType) -> *mut WasmType { __to_address_WasmType(__i) }
}

impl __unwrap_iter_impl_Binding_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Binding) -> *mut *mut Binding { __to_address_Binding_ptr(__i) }
}

impl __unwrap_iter_impl_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Expression) -> *mut *mut Expression { __to_address_Expression_ptr(__i) }
}

impl __unwrap_iter_impl_const_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Expression) -> *const *mut Expression {
        __to_address_const_Expression_ptr(__i)
    }
}

impl __unwrap_iter_impl_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Node) -> *mut *mut Node { __to_address_Node_ptr(__i) }
}

impl __unwrap_iter_impl_const_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Node) -> *const *mut Node { __to_address_const_Node_ptr(__i) }
}

impl __unwrap_iter_impl_Scope_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Scope) -> *mut *mut Scope { __to_address_Scope_ptr(__i) }
}

impl __unwrap_iter_impl_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut Statement) -> *mut *mut Statement { __to_address_Statement_ptr(__i) }
}

impl __unwrap_iter_impl_const_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut Statement) -> *const *mut Statement {
        __to_address_const_Statement_ptr(__i)
    }
}

impl __unwrap_iter_impl_SwitchCase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut SwitchCase) -> *mut *mut SwitchCase { __to_address_SwitchCase_ptr(__i) }
}

impl __unwrap_iter_impl_const_SwitchCase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut SwitchCase) -> *const *mut SwitchCase {
        __to_address_const_SwitchCase_ptr(__i)
    }
}

impl __unwrap_iter_impl_TemplateElement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut TemplateElement) -> *mut *mut TemplateElement {
        __to_address_TemplateElement_ptr(__i)
    }
}

impl __unwrap_iter_impl_const_TemplateElement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut TemplateElement) -> *const *mut TemplateElement {
        __to_address_const_TemplateElement_ptr(__i)
    }
}

impl __unwrap_iter_impl_VariableDeclarator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut VariableDeclarator) -> *mut *mut VariableDeclarator {
        __to_address_VariableDeclarator_ptr(__i)
    }
}

impl __unwrap_iter_impl_cb3b {
    #[inline]
    pub unsafe fn __unwrap(__i: *const *mut VariableDeclarator) -> *const *mut VariableDeclarator {
        __to_address_const_VariableDeclarator_ptr(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Tunable_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __Cr___wrap_iter_Tunable_ptr_ptr_cd559) -> *mut *const Tunable {
        __to_address___wrap_iter_Tunable_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Generator_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Generator_ptr_ptr) -> *mut *mut Generator {
        __to_address___wrap_iter_Generator_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_JsType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_JsType_ptr) -> *mut JsType { __to_address___wrap_iter_JsType_ptr_0(__i) }
}

impl __unwrap_iter_impl_1e90 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_Tunable_ptr_ptr) -> *const *mut Tunable { __to_address_faca(__i) }
}

impl __unwrap_iter_impl___wrap_iter_WasmType_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_WasmType_ptr) -> *mut WasmType {
        __to_address___wrap_iter_WasmType_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Expression_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Expression_ptr_ptr) -> *mut *mut Expression {
        __to_address___wrap_iter_Expression_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Identifier_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Identifier_ptr_ptr) -> *mut *mut Identifier {
        __to_address___wrap_iter_Identifier_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Node_ptr_ptr) -> *mut *mut Node {
        __to_address___wrap_iter_Node_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_Statement_ptr_ptr) -> *mut *mut Statement {
        __to_address___wrap_iter_Statement_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_eba1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_const_Statement_ptr_ptr) -> *const *mut Statement { __to_address_3742(__i) }
}

impl __unwrap_iter_impl___wrap_iter_SwitchCase_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_SwitchCase_ptr_ptr) -> *mut *mut SwitchCase {
        __to_address___wrap_iter_SwitchCase_ptr_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_1da1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_VariableDeclarator_ptr_ptr) -> *mut *mut VariableDeclarator {
        __to_address_c8ff(__i)
    }
}

impl __unwrap_iter_impl_c5f8 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_pair_Slot_Statement_ptr_ptr) -> *mut pair_Slot_Statement_ptr {
        __to_address_be3d(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_string_view_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_string_view_ptr) -> *mut string_view {
        __to_address___wrap_iter_string_view_ptr_0(__i)
    }
}

impl __unwrap_iter_impl___wrap_iter_vector_usize_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: __wrap_iter_vector_usize_ptr) -> *mut vector_usize {
        __to_address___wrap_iter_vector_usize_ptr_0(__i)
    }
}

impl __unwrap_iter_impl_pair_Slot_Statement_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_Slot_Statement_ptr) -> *mut pair_Slot_Statement_ptr {
        __to_address_pair_Slot_Statement_ptr(__i)
    }
}

impl __unwrap_iter_impl_pair_string_JsonValue_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_string_JsonValue) -> *mut pair_string_JsonValue {
        __to_address_pair_string_JsonValue(__i)
    }
}

impl __unwrap_iter_impl_pair_string_view_i32_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_string_view_i32) -> *mut pair_string_view_i32 {
        __to_address_pair_string_view_i32(__i)
    }
}

impl __unwrap_iter_impl_bfcf {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_string_view_string_view) -> *mut pair_string_view_string_view {
        __to_address_pair_string_view_string_view(__i)
    }
}

impl __unwrap_iter_impl_pair_u32_f64_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut pair_u32_f64) -> *mut pair_u32_f64 { __to_address_pair_u32_f64(__i) }
}

impl __unwrap_iter_impl_ProgramPtr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut ProgramPtr) -> *mut ProgramPtr { __to_address_ProgramPtr(__i) }
}

impl __unwrap_iter_impl_string_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __Cr___unwrap_string_ptr_ptr_e643f(__i: *mut *mut string) -> *mut *mut string {
        __to_address_string_ptr(__i)
    }
}

impl __unwrap_iter_impl_vector_ArgSpec_ptr_ptr_1 {
    #[inline]
    pub unsafe fn __unwrap(__i: *mut *mut vector_ArgSpec) -> *mut *mut vector_ArgSpec {
        __to_address_vector_ArgSpec_ptr(__i)
    }
}

#[inline]
pub unsafe fn __unwrap_iter_const_Param_ptr_bb23(__i: *const Param) -> *const Param {
    __unwrap_iter_impl_const_Param_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_Rule_ptr_5faf(__i: *const Rule) -> *const Rule {
    __unwrap_iter_impl_const_Rule_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3898(__i: *const AmplifyStrategyInfo) -> *const AmplifyStrategyInfo {
    __unwrap_iter_impl_const_AmplifyStrategyInfo_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2607(__i: *const ApiGenerator) -> *const ApiGenerator {
    __unwrap_iter_impl_const_ApiGenerator_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4a66(__i: *const ArgSpec) -> *const ArgSpec {
    __unwrap_iter_impl_const_ArgSpec_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6d32(__i: *const BuiltinFunction) -> *const BuiltinFunction {
    __unwrap_iter_impl_const_BuiltinFunction_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4816(__i: *const BuiltinGlobal) -> *const BuiltinGlobal {
    __unwrap_iter_impl_const_BuiltinGlobal_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1636(__i: *const BuiltinType) -> *const BuiltinType {
    __unwrap_iter_impl_const_BuiltinType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6b6e(__i: *const CaptureTrigger) -> *const CaptureTrigger {
    __unwrap_iter_impl_const_CaptureTrigger_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5047(__i: *mut *const Component) -> *mut *const Component {
    __unwrap_iter_impl_Component_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7b4e(__i: *const *const Component) -> *const *const Component {
    __unwrap_iter_impl_const_Component_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_const_JsType_ptr_e230(__i: *const JsType) -> *const JsType {
    __unwrap_iter_impl_const_JsType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ad5b(__i: *const JsonValue) -> *const JsonValue {
    __unwrap_iter_impl_const_JsonValue_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f517(__i: *const KnownKey) -> *const KnownKey {
    __unwrap_iter_impl_const_KnownKey_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4f5b(__i: *const NativeFunction) -> *const NativeFunction {
    __unwrap_iter_impl_const_NativeFunction_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a73c(__i: *const OptionKey) -> *const OptionKey {
    __unwrap_iter_impl_const_OptionKey_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9506(__i: *const ParamSpec) -> *const ParamSpec {
    __unwrap_iter_impl_const_ParamSpec_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4046(__i: *const PrivateName) -> *const PrivateName {
    __unwrap_iter_impl_const_PrivateName_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9bd9(__i: *const ShapesGenerator) -> *const ShapesGenerator {
    __unwrap_iter_impl_const_ShapesGenerator_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Tunable_ptr_ptr_7d88(__i: *mut *const Tunable) -> *mut *const Tunable {
    __unwrap_iter_impl_Tunable_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Variable_ptr_ptr_e3ef(__i: *mut *const Variable) -> *mut *const Variable {
    __unwrap_iter_impl_Variable_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_a3d7(__i: *const Variable) -> *const Variable {
    __unwrap_iter_impl_const_Variable_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8a4b(__i: *const WasmType) -> *const WasmType {
    __unwrap_iter_impl_const_WasmType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ec26(__i: *const pair_string_JsonValue) -> *const pair_string_JsonValue {
    __unwrap_iter_impl_bd05::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_eae1(__i: *const pair_string_view_i32) -> *const pair_string_view_i32 {
    __unwrap_iter_impl_const_pair_string_view_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8e74(__i: *const pair_string_view_string_view) -> *const pair_string_view_string_view {
    __unwrap_iter_impl_9f5d::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8d5c(__i: *const pair_u32_f64) -> *const pair_u32_f64 {
    __unwrap_iter_impl_const_pair_u32_f64_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_55bc(__i: *const pair_u32_u32) -> *const pair_u32_u32 {
    __unwrap_iter_impl_const_pair_u32_u32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2210(__i: *const ProgramPtr) -> *const ProgramPtr {
    __unwrap_iter_impl_const_ProgramPtr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ed84(__i: *const string_view) -> *const string_view {
    __unwrap_iter_impl_const_string_view_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_85f0(__i: *mut *mut FakeComponent) -> *mut *mut FakeComponent {
    __unwrap_iter_impl_FakeComponent_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_955a(__i: *const *mut FakeComponent) -> *const *mut FakeComponent {
    __unwrap_iter_impl_const_FakeComponent_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Param_ptr_ed30(__i: *mut Param) -> *mut Param {
    __unwrap_iter_impl_Param_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Rule_ptr_9c4a(__i: *mut Rule) -> *mut Rule { __unwrap_iter_impl_Rule_ptr_1::__unwrap(__i) }

#[inline]
pub unsafe fn __unwrap_iter_e346(__i: *mut AmplifyStrategyInfo) -> *mut AmplifyStrategyInfo {
    __unwrap_iter_impl_AmplifyStrategyInfo_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ApiGenerator_ptr_20c9(__i: *mut ApiGenerator) -> *mut ApiGenerator {
    __unwrap_iter_impl_ApiGenerator_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ArgSpec_ptr_622d(__i: *mut ArgSpec) -> *mut ArgSpec {
    __unwrap_iter_impl_ArgSpec_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_d88a(__i: *mut BuiltinFunction) -> *mut BuiltinFunction {
    __unwrap_iter_impl_BuiltinFunction_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5751(__i: *mut BuiltinGlobal) -> *mut BuiltinGlobal {
    __unwrap_iter_impl_BuiltinGlobal_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_BuiltinType_ptr_d9e3(__i: *mut BuiltinType) -> *mut BuiltinType {
    __unwrap_iter_impl_BuiltinType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_339c(__i: *mut CaptureTrigger) -> *mut CaptureTrigger {
    __unwrap_iter_impl_CaptureTrigger_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ce1e(__i: *mut *mut Generator) -> *mut *mut Generator {
    __unwrap_iter_impl_Generator_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e93d(__i: *const *mut Generator) -> *const *mut Generator {
    __unwrap_iter_impl_const_Generator_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_JsType_ptr_9738(__i: *mut JsType) -> *mut JsType {
    __unwrap_iter_impl_JsType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_JsonValue_ptr_0d17(__i: *mut JsonValue) -> *mut JsonValue {
    __unwrap_iter_impl_JsonValue_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_KnownKey_ptr_5828(__i: *mut KnownKey) -> *mut KnownKey {
    __unwrap_iter_impl_KnownKey_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Mutator_ptr_ptr_4a8c(__i: *mut *mut Mutator) -> *mut *mut Mutator {
    __unwrap_iter_impl_Mutator_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_383c(__i: *const *mut Mutator) -> *const *mut Mutator {
    __unwrap_iter_impl_const_Mutator_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_f5b3(__i: *mut NativeFunction) -> *mut NativeFunction {
    __unwrap_iter_impl_NativeFunction_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_OptionKey_ptr_c8ac(__i: *mut OptionKey) -> *mut OptionKey {
    __unwrap_iter_impl_OptionKey_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ParamSpec_ptr_c3d5(__i: *mut ParamSpec) -> *mut ParamSpec {
    __unwrap_iter_impl_ParamSpec_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_PrivateName_ptr_c39b(__i: *mut PrivateName) -> *mut PrivateName {
    __unwrap_iter_impl_PrivateName_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e8c3(__i: *mut ShapesGenerator) -> *mut ShapesGenerator {
    __unwrap_iter_impl_ShapesGenerator_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Variable_ptr_94a6(__i: *mut Variable) -> *mut Variable {
    __unwrap_iter_impl_Variable_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_WasmType_ptr_d98c(__i: *mut WasmType) -> *mut WasmType {
    __unwrap_iter_impl_WasmType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Binding_ptr_ptr_471c(__i: *mut *mut Binding) -> *mut *mut Binding {
    __unwrap_iter_impl_Binding_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9888(__i: *mut *mut Expression) -> *mut *mut Expression {
    __unwrap_iter_impl_Expression_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_acfe(__i: *const *mut Expression) -> *const *mut Expression {
    __unwrap_iter_impl_const_Expression_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Node_ptr_ptr_ed9b(__i: *mut *mut Node) -> *mut *mut Node {
    __unwrap_iter_impl_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6626(__i: *const *mut Node) -> *const *mut Node {
    __unwrap_iter_impl_const_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_Scope_ptr_ptr_0fcc(__i: *mut *mut Scope) -> *mut *mut Scope {
    __unwrap_iter_impl_Scope_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_baa2(__i: *mut *mut Statement) -> *mut *mut Statement {
    __unwrap_iter_impl_Statement_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9ea9(__i: *const *mut Statement) -> *const *mut Statement {
    __unwrap_iter_impl_const_Statement_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_9066(__i: *mut *mut SwitchCase) -> *mut *mut SwitchCase {
    __unwrap_iter_impl_SwitchCase_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6fbc(__i: *const *mut SwitchCase) -> *const *mut SwitchCase {
    __unwrap_iter_impl_const_SwitchCase_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_17bd(__i: *mut *mut TemplateElement) -> *mut *mut TemplateElement {
    __unwrap_iter_impl_TemplateElement_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_67aa(__i: *const *mut TemplateElement) -> *const *mut TemplateElement {
    __unwrap_iter_impl_const_TemplateElement_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7c52(__i: *mut *mut VariableDeclarator) -> *mut *mut VariableDeclarator {
    __unwrap_iter_impl_VariableDeclarator_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b1cf(__i: *const *mut VariableDeclarator) -> *const *mut VariableDeclarator {
    __unwrap_iter_impl_cb3b::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_1941(__i: __deque_iterator_string_8526) -> __deque_iterator_string_8526 {
    __unwrap_iter_impl_4149::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_8391(__i: __Cr___wrap_iter_Tunable_ptr_ptr_cd559) -> *mut *const Tunable {
    __unwrap_iter_impl___wrap_iter_Tunable_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_7938(__i: __wrap_iter_Generator_ptr_ptr) -> *mut *mut Generator {
    __unwrap_iter_impl___wrap_iter_Generator_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ce73(__i: __wrap_iter_JsType_ptr) -> *mut JsType {
    __unwrap_iter_impl___wrap_iter_JsType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ea94(__i: __wrap_iter_const_Tunable_ptr_ptr) -> *const *mut Tunable {
    __unwrap_iter_impl_1e90::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_b9df(__i: __wrap_iter_WasmType_ptr) -> *mut WasmType {
    __unwrap_iter_impl___wrap_iter_WasmType_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_454b(__i: __wrap_iter_Expression_ptr_ptr) -> *mut *mut Expression {
    __unwrap_iter_impl___wrap_iter_Expression_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5bfc(__i: __wrap_iter_Identifier_ptr_ptr) -> *mut *mut Identifier {
    __unwrap_iter_impl___wrap_iter_Identifier_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_3ac7(__i: __wrap_iter_Node_ptr_ptr) -> *mut *mut Node {
    __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_17e0(__i: __wrap_iter_Statement_ptr_ptr) -> *mut *mut Statement {
    __unwrap_iter_impl___wrap_iter_Statement_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_35c3(__i: __wrap_iter_const_Statement_ptr_ptr) -> *const *mut Statement {
    __unwrap_iter_impl_eba1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_48d3(__i: __wrap_iter_SwitchCase_ptr_ptr) -> *mut *mut SwitchCase {
    __unwrap_iter_impl___wrap_iter_SwitchCase_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_e6e4(__i: __wrap_iter_VariableDeclarator_ptr_ptr) -> *mut *mut VariableDeclarator {
    __unwrap_iter_impl_1da1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6a8b(__i: __wrap_iter_pair_Slot_Statement_ptr_ptr) -> *mut pair_Slot_Statement_ptr {
    __unwrap_iter_impl_c5f8::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6ff0(__i: __wrap_iter_string_view_ptr) -> *mut string_view {
    __unwrap_iter_impl___wrap_iter_string_view_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_54b4(__i: __wrap_iter_vector_usize_ptr) -> *mut vector_usize {
    __unwrap_iter_impl___wrap_iter_vector_usize_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_273d(__i: back_insert_iterator_vector_u32) -> back_insert_iterator_vector_u32 {
    __unwrap_iter_impl_5839::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_4d0d(__i: *mut pair_Slot_Statement_ptr) -> *mut pair_Slot_Statement_ptr {
    __unwrap_iter_impl_pair_Slot_Statement_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_2cfe(__i: *mut pair_string_JsonValue) -> *mut pair_string_JsonValue {
    __unwrap_iter_impl_pair_string_JsonValue_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_16e6(__i: *mut pair_string_view_i32) -> *mut pair_string_view_i32 {
    __unwrap_iter_impl_pair_string_view_i32_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_321f(__i: *mut pair_string_view_string_view) -> *mut pair_string_view_string_view {
    __unwrap_iter_impl_bfcf::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_pair_u32_f64_ptr_d7e7(__i: *mut pair_u32_f64) -> *mut pair_u32_f64 {
    __unwrap_iter_impl_pair_u32_f64_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6c1b(__i: reverse_iterator_5dc6) -> reverse_iterator_5dc6 {
    __unwrap_iter_impl_6b18::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ff77(__i: reverse_iterator___wrap_iter_u32_ptr) -> reverse_iterator___wrap_iter_u32_ptr {
    __unwrap_iter_impl_2647::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_6dcb(
    __i: reverse_iterator_pair_Slot_Statement_ptr_ptr,
) -> reverse_iterator_pair_Slot_Statement_ptr_ptr {
    __unwrap_iter_impl_934e::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ace0(__i: reverse_iterator_u32_ptr) -> reverse_iterator_u32_ptr {
    __unwrap_iter_impl_reverse_iterator_u32_ptr_0::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_ProgramPtr_ptr_ce46(__i: *mut ProgramPtr) -> *mut ProgramPtr {
    __unwrap_iter_impl_ProgramPtr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_string_ptr_ptr_052e(__i: *mut *mut string) -> *mut *mut string {
    __unwrap_iter_impl_string_ptr_ptr_1::__Cr___unwrap_string_ptr_ptr_e643f(__i)
}

#[inline]
pub unsafe fn __unwrap_iter_5823(__i: *mut *mut vector_ArgSpec) -> *mut *mut vector_ArgSpec {
    __unwrap_iter_impl_vector_ArgSpec_ptr_ptr_1::__unwrap(__i)
}

#[inline]
pub unsafe fn __rewrap_iter_const_Param_ptr_47e4(__orig_iter: *const Param, __iter: *const Param) -> *const Param {
    __unwrap_iter_impl_const_Param_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_842f(__orig_iter: *const ApiGenerator, __iter: *const ApiGenerator) -> *const ApiGenerator {
    __unwrap_iter_impl_const_ApiGenerator_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_52eb(__orig_iter: *const ArgSpec, __iter: *const ArgSpec) -> *const ArgSpec {
    __unwrap_iter_impl_const_ArgSpec_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2a09(
    __orig_iter: *const BuiltinFunction,
    __iter: *const BuiltinFunction,
) -> *const BuiltinFunction {
    __unwrap_iter_impl_const_BuiltinFunction_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_761c(
    __orig_iter: *const BuiltinGlobal,
    __iter: *const BuiltinGlobal,
) -> *const BuiltinGlobal {
    __unwrap_iter_impl_const_BuiltinGlobal_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_78d6(__orig_iter: *const BuiltinType, __iter: *const BuiltinType) -> *const BuiltinType {
    __unwrap_iter_impl_const_BuiltinType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ce06(
    __orig_iter: *const CaptureTrigger,
    __iter: *const CaptureTrigger,
) -> *const CaptureTrigger {
    __unwrap_iter_impl_const_CaptureTrigger_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_30fe(
    __orig_iter: *mut *const Component,
    __iter: *mut *const Component,
) -> *mut *const Component {
    __unwrap_iter_impl_Component_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_754b(
    __orig_iter: *const *const Component,
    __iter: *const *const Component,
) -> *const *const Component {
    __unwrap_iter_impl_const_Component_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_const_JsType_ptr_6729(__orig_iter: *const JsType, __iter: *const JsType) -> *const JsType {
    __unwrap_iter_impl_const_JsType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a907(__orig_iter: *const JsonValue, __iter: *const JsonValue) -> *const JsonValue {
    __unwrap_iter_impl_const_JsonValue_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b65e(__orig_iter: *const KnownKey, __iter: *const KnownKey) -> *const KnownKey {
    __unwrap_iter_impl_const_KnownKey_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6ba9(
    __orig_iter: *const NativeFunction,
    __iter: *const NativeFunction,
) -> *const NativeFunction {
    __unwrap_iter_impl_const_NativeFunction_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_bb81(__orig_iter: *const OptionKey, __iter: *const OptionKey) -> *const OptionKey {
    __unwrap_iter_impl_const_OptionKey_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2d83(__orig_iter: *const ParamSpec, __iter: *const ParamSpec) -> *const ParamSpec {
    __unwrap_iter_impl_const_ParamSpec_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d9f8(__orig_iter: *const PrivateName, __iter: *const PrivateName) -> *const PrivateName {
    __unwrap_iter_impl_const_PrivateName_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b27c(
    __orig_iter: *const ShapesGenerator,
    __iter: *const ShapesGenerator,
) -> *const ShapesGenerator {
    __unwrap_iter_impl_const_ShapesGenerator_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Tunable_ptr_ptr_0e0d(
    __orig_iter: *mut *const Tunable,
    __iter: *mut *const Tunable,
) -> *mut *const Tunable {
    __unwrap_iter_impl_Tunable_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Variable_ptr_ptr_e5eb(
    __orig_iter: *mut *const Variable,
    __iter: *mut *const Variable,
) -> *mut *const Variable {
    __unwrap_iter_impl_Variable_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_edba(__orig_iter: *const Variable, __iter: *const Variable) -> *const Variable {
    __unwrap_iter_impl_const_Variable_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_258f(__orig_iter: *const WasmType, __iter: *const WasmType) -> *const WasmType {
    __unwrap_iter_impl_const_WasmType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5285(
    __orig_iter: *const pair_string_JsonValue,
    __iter: *const pair_string_JsonValue,
) -> *const pair_string_JsonValue {
    __unwrap_iter_impl_bd05::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6fa1(
    __orig_iter: *const pair_string_string,
    __iter: *const pair_string_string,
) -> *const pair_string_string {
    __unwrap_iter_impl_const_pair_string_string_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_cdf7(
    __orig_iter: *const pair_string_view_i32,
    __iter: *const pair_string_view_i32,
) -> *const pair_string_view_i32 {
    __unwrap_iter_impl_const_pair_string_view_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e9cc(
    __orig_iter: *const pair_string_view_string_view,
    __iter: *const pair_string_view_string_view,
) -> *const pair_string_view_string_view {
    __unwrap_iter_impl_9f5d::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_474f(__orig_iter: *const pair_u32_u32, __iter: *const pair_u32_u32) -> *const pair_u32_u32 {
    __unwrap_iter_impl_const_pair_u32_u32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d5dc(__orig_iter: *const string_view, __iter: *const string_view) -> *const string_view {
    __unwrap_iter_impl_const_string_view_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3d4b(
    __orig_iter: *mut *mut FakeComponent,
    __iter: *mut *mut FakeComponent,
) -> *mut *mut FakeComponent {
    __unwrap_iter_impl_FakeComponent_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_59a5(
    __orig_iter: *const *mut FakeComponent,
    __iter: *const *mut FakeComponent,
) -> *const *mut FakeComponent {
    __unwrap_iter_impl_const_FakeComponent_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Param_ptr_f467(__orig_iter: *mut Param, __iter: *mut Param) -> *mut Param {
    __unwrap_iter_impl_Param_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Rule_ptr_fa27(__orig_iter: *mut Rule, __iter: *mut Rule) -> *mut Rule {
    __unwrap_iter_impl_Rule_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_fc53(
    __orig_iter: *mut AmplifyStrategyInfo,
    __iter: *mut AmplifyStrategyInfo,
) -> *mut AmplifyStrategyInfo {
    __unwrap_iter_impl_AmplifyStrategyInfo_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ApiGenerator_ptr_b637(
    __orig_iter: *mut ApiGenerator,
    __iter: *mut ApiGenerator,
) -> *mut ApiGenerator {
    __unwrap_iter_impl_ApiGenerator_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ArgSpec_ptr_335f(__orig_iter: *mut ArgSpec, __iter: *mut ArgSpec) -> *mut ArgSpec {
    __unwrap_iter_impl_ArgSpec_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_002b(
    __orig_iter: *mut BuiltinFunction,
    __iter: *mut BuiltinFunction,
) -> *mut BuiltinFunction {
    __unwrap_iter_impl_BuiltinFunction_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d306(__orig_iter: *mut BuiltinGlobal, __iter: *mut BuiltinGlobal) -> *mut BuiltinGlobal {
    __unwrap_iter_impl_BuiltinGlobal_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_BuiltinType_ptr_62d9(
    __orig_iter: *mut BuiltinType,
    __iter: *mut BuiltinType,
) -> *mut BuiltinType {
    __unwrap_iter_impl_BuiltinType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_783c(__orig_iter: *mut CaptureTrigger, __iter: *mut CaptureTrigger) -> *mut CaptureTrigger {
    __unwrap_iter_impl_CaptureTrigger_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_624e(__orig_iter: *mut *mut Generator, __iter: *mut *mut Generator) -> *mut *mut Generator {
    __unwrap_iter_impl_Generator_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f9c5(
    __orig_iter: *const *mut Generator,
    __iter: *const *mut Generator,
) -> *const *mut Generator {
    __unwrap_iter_impl_const_Generator_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_JsType_ptr_7477(__orig_iter: *mut JsType, __iter: *mut JsType) -> *mut JsType {
    __unwrap_iter_impl_JsType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_JsonValue_ptr_6d98(__orig_iter: *mut JsonValue, __iter: *mut JsonValue) -> *mut JsonValue {
    __unwrap_iter_impl_JsonValue_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_KnownKey_ptr_d776(__orig_iter: *mut KnownKey, __iter: *mut KnownKey) -> *mut KnownKey {
    __unwrap_iter_impl_KnownKey_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Mutator_ptr_ptr_c608(
    __orig_iter: *mut *mut Mutator,
    __iter: *mut *mut Mutator,
) -> *mut *mut Mutator {
    __unwrap_iter_impl_Mutator_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2fa6(__orig_iter: *const *mut Mutator, __iter: *const *mut Mutator) -> *const *mut Mutator {
    __unwrap_iter_impl_const_Mutator_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4a51(__orig_iter: *mut NativeFunction, __iter: *mut NativeFunction) -> *mut NativeFunction {
    __unwrap_iter_impl_NativeFunction_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_OptionKey_ptr_3507(__orig_iter: *mut OptionKey, __iter: *mut OptionKey) -> *mut OptionKey {
    __unwrap_iter_impl_OptionKey_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ParamSpec_ptr_9eab(__orig_iter: *mut ParamSpec, __iter: *mut ParamSpec) -> *mut ParamSpec {
    __unwrap_iter_impl_ParamSpec_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_PrivateName_ptr_45e8(
    __orig_iter: *mut PrivateName,
    __iter: *mut PrivateName,
) -> *mut PrivateName {
    __unwrap_iter_impl_PrivateName_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3e70(
    __orig_iter: *mut ShapesGenerator,
    __iter: *mut ShapesGenerator,
) -> *mut ShapesGenerator {
    __unwrap_iter_impl_ShapesGenerator_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Variable_ptr_3100(__orig_iter: *mut Variable, __iter: *mut Variable) -> *mut Variable {
    __unwrap_iter_impl_Variable_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_WasmType_ptr_e9d5(__orig_iter: *mut WasmType, __iter: *mut WasmType) -> *mut WasmType {
    __unwrap_iter_impl_WasmType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Binding_ptr_ptr_44c7(
    __orig_iter: *mut *mut Binding,
    __iter: *mut *mut Binding,
) -> *mut *mut Binding {
    __unwrap_iter_impl_Binding_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_d245(
    __orig_iter: *mut *mut Expression,
    __iter: *mut *mut Expression,
) -> *mut *mut Expression {
    __unwrap_iter_impl_Expression_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_0926(
    __orig_iter: *const *mut Expression,
    __iter: *const *mut Expression,
) -> *const *mut Expression {
    __unwrap_iter_impl_const_Expression_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Node_ptr_ptr_abae(__orig_iter: *mut *mut Node, __iter: *mut *mut Node) -> *mut *mut Node {
    __unwrap_iter_impl_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_c970(__orig_iter: *const *mut Node, __iter: *const *mut Node) -> *const *mut Node {
    __unwrap_iter_impl_const_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_Scope_ptr_ptr_1199(
    __orig_iter: *mut *mut Scope,
    __iter: *mut *mut Scope,
) -> *mut *mut Scope {
    __unwrap_iter_impl_Scope_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f51c(__orig_iter: *mut *mut Statement, __iter: *mut *mut Statement) -> *mut *mut Statement {
    __unwrap_iter_impl_Statement_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_e4e0(
    __orig_iter: *const *mut Statement,
    __iter: *const *mut Statement,
) -> *const *mut Statement {
    __unwrap_iter_impl_const_Statement_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_58c3(
    __orig_iter: *mut *mut SwitchCase,
    __iter: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    __unwrap_iter_impl_SwitchCase_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_26ac(
    __orig_iter: *const *mut SwitchCase,
    __iter: *const *mut SwitchCase,
) -> *const *mut SwitchCase {
    __unwrap_iter_impl_const_SwitchCase_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_660e(
    __orig_iter: *mut *mut TemplateElement,
    __iter: *mut *mut TemplateElement,
) -> *mut *mut TemplateElement {
    __unwrap_iter_impl_TemplateElement_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7db2(
    __orig_iter: *const *mut TemplateElement,
    __iter: *const *mut TemplateElement,
) -> *const *mut TemplateElement {
    __unwrap_iter_impl_const_TemplateElement_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6c4d(
    __orig_iter: *mut *mut VariableDeclarator,
    __iter: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    __unwrap_iter_impl_VariableDeclarator_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_744f(
    __orig_iter: *const *mut VariableDeclarator,
    __iter: *const *mut VariableDeclarator,
) -> *const *mut VariableDeclarator {
    __unwrap_iter_impl_cb3b::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2570(
    __orig_iter: __wrap_iter_const_string_view_ptr,
    __iter: *const string_view,
) -> __wrap_iter_const_string_view_ptr {
    __unwrap_iter_impl_5a24::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dc61(
    __orig_iter: __wrap_iter_Generator_ptr_ptr,
    __iter: *mut *mut Generator,
) -> __wrap_iter_Generator_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Generator_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_dfff(__orig_iter: __wrap_iter_JsType_ptr, __iter: *mut JsType) -> __wrap_iter_JsType_ptr {
    __unwrap_iter_impl___wrap_iter_JsType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_4902(
    __orig_iter: __wrap_iter_WasmType_ptr,
    __iter: *mut WasmType,
) -> __wrap_iter_WasmType_ptr {
    __unwrap_iter_impl___wrap_iter_WasmType_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8703(
    __orig_iter: __wrap_iter_Expression_ptr_ptr,
    __iter: *mut *mut Expression,
) -> __wrap_iter_Expression_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Expression_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b177(
    __orig_iter: __wrap_iter_Identifier_ptr_ptr,
    __iter: *mut *mut Identifier,
) -> __wrap_iter_Identifier_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Identifier_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_f970(
    __orig_iter: __wrap_iter_Node_ptr_ptr,
    __iter: *mut *mut Node,
) -> __wrap_iter_Node_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Node_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_a7da(
    __orig_iter: __wrap_iter_Statement_ptr_ptr,
    __iter: *mut *mut Statement,
) -> __wrap_iter_Statement_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_Statement_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_b0fe(
    __orig_iter: __wrap_iter_const_Statement_ptr_ptr,
    __iter: *const *mut Statement,
) -> __wrap_iter_const_Statement_ptr_ptr {
    __unwrap_iter_impl_eba1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_76f1(
    __orig_iter: __wrap_iter_SwitchCase_ptr_ptr,
    __iter: *mut *mut SwitchCase,
) -> __wrap_iter_SwitchCase_ptr_ptr {
    __unwrap_iter_impl___wrap_iter_SwitchCase_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_77fd(
    __orig_iter: __wrap_iter_VariableDeclarator_ptr_ptr,
    __iter: *mut *mut VariableDeclarator,
) -> __wrap_iter_VariableDeclarator_ptr_ptr {
    __unwrap_iter_impl_1da1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_57cc(
    __orig_iter: __wrap_iter_pair_Slot_Statement_ptr_ptr,
    __iter: *mut pair_Slot_Statement_ptr,
) -> __wrap_iter_pair_Slot_Statement_ptr_ptr {
    __unwrap_iter_impl_c5f8::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_3b1c(
    __orig_iter: __wrap_iter_string_view_ptr,
    __iter: *mut string_view,
) -> __wrap_iter_string_view_ptr {
    __unwrap_iter_impl___wrap_iter_string_view_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_38a5(__orig_iter: __wrap_iter_u32_ptr, __iter: *mut u32) -> __wrap_iter_u32_ptr {
    __unwrap_iter_impl___wrap_iter_u32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_82e2(
    __orig_iter: back_insert_iterator_vector_u32,
    __iter: back_insert_iterator_vector_u32,
) -> back_insert_iterator_vector_u32 {
    __unwrap_iter_impl_5839::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5ac3(
    __orig_iter: *mut pair_Slot_Statement_ptr,
    __iter: *mut pair_Slot_Statement_ptr,
) -> *mut pair_Slot_Statement_ptr {
    __unwrap_iter_impl_pair_Slot_Statement_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_5760(
    __orig_iter: *mut pair_string_JsonValue,
    __iter: *mut pair_string_JsonValue,
) -> *mut pair_string_JsonValue {
    __unwrap_iter_impl_pair_string_JsonValue_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_9e74(
    __orig_iter: *mut pair_string_view_i32,
    __iter: *mut pair_string_view_i32,
) -> *mut pair_string_view_i32 {
    __unwrap_iter_impl_pair_string_view_i32_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6094(
    __orig_iter: *mut pair_string_view_string_view,
    __iter: *mut pair_string_view_string_view,
) -> *mut pair_string_view_string_view {
    __unwrap_iter_impl_bfcf::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_pair_u32_f64_ptr_1418(
    __orig_iter: *mut pair_u32_f64,
    __iter: *mut pair_u32_f64,
) -> *mut pair_u32_f64 {
    __unwrap_iter_impl_pair_u32_f64_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_2c55(
    __orig_iter: reverse_iterator_5dc6,
    __iter: reverse_iterator_5dc6,
) -> reverse_iterator_5dc6 {
    __unwrap_iter_impl_6b18::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_01db(
    __orig_iter: reverse_iterator___wrap_iter_u32_ptr,
    __iter: reverse_iterator___wrap_iter_u32_ptr,
) -> reverse_iterator___wrap_iter_u32_ptr {
    __unwrap_iter_impl_2647::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_7bbb(
    __orig_iter: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __iter: reverse_iterator_pair_Slot_Statement_ptr_ptr,
) -> reverse_iterator_pair_Slot_Statement_ptr_ptr {
    __unwrap_iter_impl_934e::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_8586(
    __orig_iter: reverse_iterator_u32_ptr,
    __iter: reverse_iterator_u32_ptr,
) -> reverse_iterator_u32_ptr {
    __unwrap_iter_impl_reverse_iterator_u32_ptr_0::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_ProgramPtr_ptr_492e(
    __orig_iter: *mut ProgramPtr,
    __iter: *mut ProgramPtr,
) -> *mut ProgramPtr {
    __unwrap_iter_impl_ProgramPtr_ptr_1::__rewrap(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_string_ptr_ptr_35f1(
    __orig_iter: *mut *mut string,
    __iter: *mut *mut string,
) -> *mut *mut string {
    __unwrap_iter_impl_string_ptr_ptr_1::__Cr___rewrap_string_ptr_ptr_string_ptr_ptr_ed5fe(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_iter_6a78(
    __orig_iter: *mut *mut vector_ArgSpec,
    __iter: *mut *mut vector_ArgSpec,
) -> *mut *mut vector_ArgSpec {
    __unwrap_iter_impl_vector_ArgSpec_ptr_ptr_1::__rewrap(__orig_iter, __iter)
}
