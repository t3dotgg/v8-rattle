//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/unwrap_range.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_002b, __rewrap_iter_0926, __rewrap_iter_2570, __rewrap_iter_258f, __rewrap_iter_26ac,
    __rewrap_iter_2a09, __rewrap_iter_2d83, __rewrap_iter_2fa6, __rewrap_iter_38a5, __rewrap_iter_474f,
    __rewrap_iter_4902, __rewrap_iter_5285, __rewrap_iter_52eb, __rewrap_iter_58c3, __rewrap_iter_59a5,
    __rewrap_iter_5ac3, __rewrap_iter_6a78, __rewrap_iter_6ba9, __rewrap_iter_6c4d, __rewrap_iter_6fa1,
    __rewrap_iter_744f, __rewrap_iter_754b, __rewrap_iter_761c, __rewrap_iter_76f1, __rewrap_iter_77fd,
    __rewrap_iter_78d6, __rewrap_iter_7bbb, __rewrap_iter_7db2, __rewrap_iter_842f, __rewrap_iter_8586,
    __rewrap_iter_8703, __rewrap_iter_Binding_ptr_ptr_44c7, __rewrap_iter_JsType_ptr_7477,
    __rewrap_iter_Node_ptr_ptr_abae, __rewrap_iter_PrivateName_ptr_45e8, __rewrap_iter_Scope_ptr_ptr_1199,
    __rewrap_iter_Variable_ptr_3100, __rewrap_iter_Variable_ptr_ptr_e5eb, __rewrap_iter_WasmType_ptr_e9d5,
    __rewrap_iter_a7da, __rewrap_iter_a907, __rewrap_iter_b0fe, __rewrap_iter_b27c, __rewrap_iter_b65e,
    __rewrap_iter_bb81, __rewrap_iter_c970, __rewrap_iter_cdf7, __rewrap_iter_ce06,
    __rewrap_iter_const_JsType_ptr_6729, __rewrap_iter_const_Param_ptr_47e4, __rewrap_iter_d245, __rewrap_iter_d5dc,
    __rewrap_iter_d9f8, __rewrap_iter_dfff, __rewrap_iter_e4e0, __rewrap_iter_e9cc, __rewrap_iter_edba,
    __rewrap_iter_f51c, __rewrap_iter_f970, __rewrap_iter_f9c5, __rewrap_iter_string_ptr_ptr_35f1, __unwrap_iter_1636,
    __unwrap_iter_17e0, __unwrap_iter_1941, __unwrap_iter_2210, __unwrap_iter_2607, __unwrap_iter_35c3,
    __unwrap_iter_383c, __unwrap_iter_3898, __unwrap_iter_3ac7, __unwrap_iter_4046, __unwrap_iter_454b,
    __unwrap_iter_4816, __unwrap_iter_48d3, __unwrap_iter_4a66, __unwrap_iter_4d0d, __unwrap_iter_4f5b,
    __unwrap_iter_55bc, __unwrap_iter_5823, __unwrap_iter_6626, __unwrap_iter_67aa, __unwrap_iter_6b6e,
    __unwrap_iter_6d32, __unwrap_iter_6dcb, __unwrap_iter_6fbc, __unwrap_iter_7b4e, __unwrap_iter_7c52,
    __unwrap_iter_8a4b, __unwrap_iter_8d5c, __unwrap_iter_8e74, __unwrap_iter_9066, __unwrap_iter_9506,
    __unwrap_iter_955a, __unwrap_iter_9888, __unwrap_iter_9bd9, __unwrap_iter_9ea9, __unwrap_iter_Binding_ptr_ptr_471c,
    __unwrap_iter_JsType_ptr_9738, __unwrap_iter_Node_ptr_ptr_ed9b, __unwrap_iter_PrivateName_ptr_c39b,
    __unwrap_iter_Scope_ptr_ptr_0fcc, __unwrap_iter_Variable_ptr_94a6, __unwrap_iter_Variable_ptr_ptr_e3ef,
    __unwrap_iter_WasmType_ptr_d98c, __unwrap_iter_a3d7, __unwrap_iter_a73c, __unwrap_iter_ace0, __unwrap_iter_acfe,
    __unwrap_iter_ad5b, __unwrap_iter_b1cf, __unwrap_iter_b9df, __unwrap_iter_baa2, __unwrap_iter_ce73,
    __unwrap_iter_const_JsType_ptr_e230, __unwrap_iter_const_Param_ptr_bb23, __unwrap_iter_const_Rule_ptr_5faf,
    __unwrap_iter_d88a, __unwrap_iter_e6e4, __unwrap_iter_e93d, __unwrap_iter_ea94, __unwrap_iter_eae1,
    __unwrap_iter_ec26, __unwrap_iter_ed84, __unwrap_iter_f517, __unwrap_iter_string_ptr_ptr_052e,
};
use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_pair_Slot_Statement_ptr_ptr, reverse_iterator_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_Tunable_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__memory::shared_ptr::ProgramPtr;
use crate::experimental::redline::copies::lib::__utility::pair::{
    pair_05a0, pair_0bcf, pair_0c97, pair_12c1, pair_1c3c, pair_21bd, pair_2702, pair_3197, pair_3386, pair_4374,
    pair_4a18, pair_56dc, pair_573b, pair_5dbc, pair_6060, pair_6453, pair_649a, pair_6708, pair_6877, pair_69de,
    pair_69e3, pair_6ab0, pair_722c, pair_7cfd, pair_8697, pair_94d7, pair_96d6, pair_Binding_ptr_ptr_Binding_ptr_ptr,
    pair_JsType_ptr_JsType_ptr, pair_Node_ptr_ptr_Node_ptr_ptr, pair_PrivateName_ptr_PrivateName_ptr,
    pair_Scope_ptr_ptr_Scope_ptr_ptr, pair_Slot_Statement_ptr, pair_Variable_ptr_Variable_ptr,
    pair_Variable_ptr_ptr_4c11, pair_WasmType_ptr_WasmType_ptr, pair_a943, pair_a9ad, pair_ab01, pair_b893, pair_bd3e,
    pair_bd67, pair_c46a, pair_c48b, pair_c4c0, pair_c853, pair_const_JsType_ptr_edf5,
    pair_const_Param_ptr_const_Param_ptr, pair_const_Rule_ptr_const_Rule_ptr, pair_d35c, pair_d659, pair_e084,
    pair_eb0a, pair_f020, pair_fb4e, pair_string_JsonValue, pair_string_view_i32, pair_u32_f64,
};
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::builder::{JsType, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction, OptionKey,
};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::amplifier::{AmplifyStrategyInfo, Rule};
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
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_string_ptr;
use crate::lib::__utility::pair::{pair_string_ptr_ptr_string_ptr_ptr, pair_string_string};
use crate::lib::deque::__deque_iterator_string_8526;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__algorithm::unwrap_iter::{__rewrap_iter_a1d4, __unwrap_iter_7b97};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_string_view_ptr, __wrap_iter_u32_ptr};
use crate::src::copies::lib::__utility::pair::{
    pair_5f16, pair_string_view_string_view, pair_u32_ptr_u32_ptr, pair_u32_u32,
};

#[inline]
pub unsafe fn __unwrap_range_const_Param_ptr_const_Param_ptr(
    __first: *const Param,
    __last: *const Param,
) -> pair_const_Param_ptr_const_Param_ptr {
    pair_const_Param_ptr_const_Param_ptr::new_const_Param_ptr_ced4(
        __unwrap_iter_const_Param_ptr_bb23(__first),
        __unwrap_iter_const_Param_ptr_bb23(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_const_Rule_ptr_const_Rule_ptr(
    __first: *const Rule,
    __last: *const Rule,
) -> pair_const_Rule_ptr_const_Rule_ptr {
    pair_const_Rule_ptr_const_Rule_ptr::new_const_Rule_ptr_const_Rule_ptr_0(
        __unwrap_iter_const_Rule_ptr_5faf(__first),
        __unwrap_iter_const_Rule_ptr_5faf(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_670e(
    __first: *const AmplifyStrategyInfo,
    __last: *const AmplifyStrategyInfo,
) -> pair_b893 {
    pair_b893::new_aab1(__unwrap_iter_3898(__first), __unwrap_iter_3898(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f24c(__first: *const ApiGenerator, __last: *const ApiGenerator) -> pair_649a {
    pair_649a::new_f0b2(__unwrap_iter_2607(__first), __unwrap_iter_2607(__last))
}

#[inline]
pub unsafe fn __unwrap_range_63e4(__first: *const ArgSpec, __last: *const ArgSpec) -> pair_4a18 {
    pair_4a18::new_e0b6(__unwrap_iter_4a66(__first), __unwrap_iter_4a66(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3b8c(__first: *const BuiltinFunction, __last: *const BuiltinFunction) -> pair_d659 {
    pair_d659::new_08ab(__unwrap_iter_6d32(__first), __unwrap_iter_6d32(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5c3d(__first: *const BuiltinGlobal, __last: *const BuiltinGlobal) -> pair_fb4e {
    pair_fb4e::new_5bee(__unwrap_iter_4816(__first), __unwrap_iter_4816(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8579(__first: *const BuiltinType, __last: *const BuiltinType) -> pair_c48b {
    pair_c48b::new_7854(__unwrap_iter_1636(__first), __unwrap_iter_1636(__last))
}

#[inline]
pub unsafe fn __unwrap_range_862b(__first: *const CaptureTrigger, __last: *const CaptureTrigger) -> pair_ab01 {
    pair_ab01::new_4e55(__unwrap_iter_6b6e(__first), __unwrap_iter_6b6e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_7715(__first: *const *const Component, __last: *const *const Component) -> pair_573b {
    pair_573b::new_b190(__unwrap_iter_7b4e(__first), __unwrap_iter_7b4e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_const_JsType_ptr_4db4(
    __first: *const JsType,
    __last: *const JsType,
) -> pair_const_JsType_ptr_edf5 {
    pair_const_JsType_ptr_edf5::new_const_JsType_ptr_75aa(
        __unwrap_iter_const_JsType_ptr_e230(__first),
        __unwrap_iter_const_JsType_ptr_e230(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_ad81(__first: *const JsonValue, __last: *const JsonValue) -> pair_8697 {
    pair_8697::new_ff6e(__unwrap_iter_ad5b(__first), __unwrap_iter_ad5b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2262(__first: *const KnownKey, __last: *const KnownKey) -> pair_2702 {
    pair_2702::new_2a72(__unwrap_iter_f517(__first), __unwrap_iter_f517(__last))
}

#[inline]
pub unsafe fn __unwrap_range_9efb(__first: *const NativeFunction, __last: *const NativeFunction) -> pair_c853 {
    pair_c853::new_1e4c(__unwrap_iter_4f5b(__first), __unwrap_iter_4f5b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_fd12(__first: *const OptionKey, __last: *const OptionKey) -> pair_f020 {
    pair_f020::new_642f(__unwrap_iter_a73c(__first), __unwrap_iter_a73c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c9b2(__first: *const ParamSpec, __last: *const ParamSpec) -> pair_6877 {
    pair_6877::new_5d75(__unwrap_iter_9506(__first), __unwrap_iter_9506(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1b86(__first: *const PrivateName, __last: *const PrivateName) -> pair_4374 {
    pair_4374::new_b283(__unwrap_iter_4046(__first), __unwrap_iter_4046(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8b82(__first: *const ShapesGenerator, __last: *const ShapesGenerator) -> pair_722c {
    pair_722c::new_a2c2(__unwrap_iter_9bd9(__first), __unwrap_iter_9bd9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Variable_ptr_ptr_871b(
    __first: *mut *const Variable,
    __last: *mut *const Variable,
) -> pair_Variable_ptr_ptr_4c11 {
    pair_Variable_ptr_ptr_4c11::new_Variable_ptr_ptr_9106(
        __unwrap_iter_Variable_ptr_ptr_e3ef(__first),
        __unwrap_iter_Variable_ptr_ptr_e3ef(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_cb2a(__first: *const Variable, __last: *const Variable) -> pair_0bcf {
    pair_0bcf::new_f6f5(__unwrap_iter_a3d7(__first), __unwrap_iter_a3d7(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5b56(__first: *const WasmType, __last: *const WasmType) -> pair_e084 {
    pair_e084::new_1d7c(__unwrap_iter_8a4b(__first), __unwrap_iter_8a4b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_a76a(
    __first: *const pair_string_JsonValue,
    __last: *const pair_string_JsonValue,
) -> pair_69de {
    pair_69de::new_9833(__unwrap_iter_ec26(__first), __unwrap_iter_ec26(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4d92(
    __first: *const pair_string_view_i32,
    __last: *const pair_string_view_i32,
) -> pair_0c97 {
    pair_0c97::new_27f7(__unwrap_iter_eae1(__first), __unwrap_iter_eae1(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d3b2(
    __first: *const pair_string_view_string_view,
    __last: *const pair_string_view_string_view,
) -> pair_c4c0 {
    pair_c4c0::new_a404(__unwrap_iter_8e74(__first), __unwrap_iter_8e74(__last))
}

#[inline]
pub unsafe fn __unwrap_range_13f3(__first: *const pair_u32_f64, __last: *const pair_u32_f64) -> pair_56dc {
    pair_56dc::new_2e87(__unwrap_iter_8d5c(__first), __unwrap_iter_8d5c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_62df(__first: *const pair_u32_u32, __last: *const pair_u32_u32) -> pair_bd3e {
    pair_bd3e::new_dc6e(__unwrap_iter_55bc(__first), __unwrap_iter_55bc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_c268(__first: *const ProgramPtr, __last: *const ProgramPtr) -> pair_05a0 {
    pair_05a0::new_3e16(__unwrap_iter_2210(__first), __unwrap_iter_2210(__last))
}

#[inline]
pub unsafe fn __unwrap_range_2aad(__first: *const string_view, __last: *const string_view) -> pair_5f16 {
    pair_5f16::new_5035(__unwrap_iter_ed84(__first), __unwrap_iter_ed84(__last))
}

#[inline]
pub unsafe fn __unwrap_range_0b78(__first: *const *mut FakeComponent, __last: *const *mut FakeComponent) -> pair_6060 {
    pair_6060::new_47e7(__unwrap_iter_955a(__first), __unwrap_iter_955a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f53a(__first: *mut BuiltinFunction, __last: *mut BuiltinFunction) -> pair_96d6 {
    pair_96d6::new_843d(__unwrap_iter_d88a(__first), __unwrap_iter_d88a(__last))
}

#[inline]
pub unsafe fn __unwrap_range_aac3(__first: *const *mut Generator, __last: *const *mut Generator) -> pair_eb0a {
    pair_eb0a::new_8d45(__unwrap_iter_e93d(__first), __unwrap_iter_e93d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_JsType_ptr_JsType_ptr(
    __first: *mut JsType,
    __last: *mut JsType,
) -> pair_JsType_ptr_JsType_ptr {
    pair_JsType_ptr_JsType_ptr::new_JsType_ptr_JsType_ptr_0(
        __unwrap_iter_JsType_ptr_9738(__first),
        __unwrap_iter_JsType_ptr_9738(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_f354(__first: *const *mut Mutator, __last: *const *mut Mutator) -> pair_5dbc {
    pair_5dbc::new_0131(__unwrap_iter_383c(__first), __unwrap_iter_383c(__last))
}

#[inline]
pub unsafe fn __unwrap_range_PrivateName_ptr_PrivateName_ptr(
    __first: *mut PrivateName,
    __last: *mut PrivateName,
) -> pair_PrivateName_ptr_PrivateName_ptr {
    pair_PrivateName_ptr_PrivateName_ptr::new_PrivateName_ptr_2b07(
        __unwrap_iter_PrivateName_ptr_c39b(__first),
        __unwrap_iter_PrivateName_ptr_c39b(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_Variable_ptr_Variable_ptr(
    __first: *mut Variable,
    __last: *mut Variable,
) -> pair_Variable_ptr_Variable_ptr {
    pair_Variable_ptr_Variable_ptr::new_Variable_ptr_Variable_ptr_0(
        __unwrap_iter_Variable_ptr_94a6(__first),
        __unwrap_iter_Variable_ptr_94a6(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_WasmType_ptr_WasmType_ptr(
    __first: *mut WasmType,
    __last: *mut WasmType,
) -> pair_WasmType_ptr_WasmType_ptr {
    pair_WasmType_ptr_WasmType_ptr::new_WasmType_ptr_WasmType_ptr_0(
        __unwrap_iter_WasmType_ptr_d98c(__first),
        __unwrap_iter_WasmType_ptr_d98c(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_Binding_ptr_ptr_Binding_ptr_ptr(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
) -> pair_Binding_ptr_ptr_Binding_ptr_ptr {
    pair_Binding_ptr_ptr_Binding_ptr_ptr::new_Binding_ptr_ptr_d37a(
        __unwrap_iter_Binding_ptr_ptr_471c(__first),
        __unwrap_iter_Binding_ptr_ptr_471c(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_aebb(__first: *mut *mut Expression, __last: *mut *mut Expression) -> pair_12c1 {
    pair_12c1::new_f05b(__unwrap_iter_9888(__first), __unwrap_iter_9888(__last))
}

#[inline]
pub unsafe fn __unwrap_range_1369(__first: *const *mut Expression, __last: *const *mut Expression) -> pair_a9ad {
    pair_a9ad::new_dc3f(__unwrap_iter_acfe(__first), __unwrap_iter_acfe(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
) -> pair_Node_ptr_ptr_Node_ptr_ptr {
    pair_Node_ptr_ptr_Node_ptr_ptr::new_Node_ptr_ptr_Node_ptr_ptr_0(
        __unwrap_iter_Node_ptr_ptr_ed9b(__first),
        __unwrap_iter_Node_ptr_ptr_ed9b(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_d325(__first: *const *mut Node, __last: *const *mut Node) -> pair_bd67 {
    pair_bd67::new_4c7a(__unwrap_iter_6626(__first), __unwrap_iter_6626(__last))
}

#[inline]
pub unsafe fn __unwrap_range_Scope_ptr_ptr_Scope_ptr_ptr(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
) -> pair_Scope_ptr_ptr_Scope_ptr_ptr {
    pair_Scope_ptr_ptr_Scope_ptr_ptr::new_Scope_ptr_ptr_Scope_ptr_ptr_0(
        __unwrap_iter_Scope_ptr_ptr_0fcc(__first),
        __unwrap_iter_Scope_ptr_ptr_0fcc(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_6c2a(__first: *mut *mut Statement, __last: *mut *mut Statement) -> pair_c46a {
    pair_c46a::new_ee03(__unwrap_iter_baa2(__first), __unwrap_iter_baa2(__last))
}

#[inline]
pub unsafe fn __unwrap_range_38b7(__first: *const *mut Statement, __last: *const *mut Statement) -> pair_1c3c {
    pair_1c3c::new_85a4(__unwrap_iter_9ea9(__first), __unwrap_iter_9ea9(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3881(__first: *mut *mut SwitchCase, __last: *mut *mut SwitchCase) -> pair_3197 {
    pair_3197::new_de04(__unwrap_iter_9066(__first), __unwrap_iter_9066(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f710(__first: *const *mut SwitchCase, __last: *const *mut SwitchCase) -> pair_d35c {
    pair_d35c::new_d4b8(__unwrap_iter_6fbc(__first), __unwrap_iter_6fbc(__last))
}

#[inline]
pub unsafe fn __unwrap_range_3de8(
    __first: *const *mut TemplateElement,
    __last: *const *mut TemplateElement,
) -> pair_21bd {
    pair_21bd::new_9b51(__unwrap_iter_67aa(__first), __unwrap_iter_67aa(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ffba(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
) -> pair_6453 {
    pair_6453::new_3f7e(__unwrap_iter_7c52(__first), __unwrap_iter_7c52(__last))
}

#[inline]
pub unsafe fn __unwrap_range_78b9(
    __first: *const *mut VariableDeclarator,
    __last: *const *mut VariableDeclarator,
) -> pair_3386 {
    pair_3386::new_d75b(__unwrap_iter_b1cf(__first), __unwrap_iter_b1cf(__last))
}

#[inline]
pub unsafe fn __unwrap_range_8161(
    __first: __deque_iterator_string_8526,
    __last: __deque_iterator_string_8526,
) -> pair_a943 {
    pair_a943::new_d718(__unwrap_iter_1941(__first), __unwrap_iter_1941(__last))
}

#[inline]
pub unsafe fn __unwrap_range_84dd(
    __first: __wrap_iter_JsType_ptr,
    __last: __wrap_iter_JsType_ptr,
) -> pair_JsType_ptr_JsType_ptr {
    pair_JsType_ptr_JsType_ptr::new_JsType_ptr_JsType_ptr_0(__unwrap_iter_ce73(__first), __unwrap_iter_ce73(__last))
}

#[inline]
pub unsafe fn __unwrap_range_f2f6(
    __first: __wrap_iter_const_Tunable_ptr_ptr,
    __last: __wrap_iter_const_Tunable_ptr_ptr,
) -> pair_7cfd {
    pair_7cfd::new_5a89(__unwrap_iter_ea94(__first), __unwrap_iter_ea94(__last))
}

#[inline]
pub unsafe fn __unwrap_range_22e9(
    __first: __wrap_iter_WasmType_ptr,
    __last: __wrap_iter_WasmType_ptr,
) -> pair_WasmType_ptr_WasmType_ptr {
    pair_WasmType_ptr_WasmType_ptr::new_WasmType_ptr_WasmType_ptr_0(
        __unwrap_iter_b9df(__first),
        __unwrap_iter_b9df(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_456b(
    __first: __wrap_iter_Expression_ptr_ptr,
    __last: __wrap_iter_Expression_ptr_ptr,
) -> pair_12c1 {
    pair_12c1::new_f05b(__unwrap_iter_454b(__first), __unwrap_iter_454b(__last))
}

#[inline]
pub unsafe fn __unwrap_range_6393(
    __first: __wrap_iter_Node_ptr_ptr,
    __last: __wrap_iter_Node_ptr_ptr,
) -> pair_Node_ptr_ptr_Node_ptr_ptr {
    pair_Node_ptr_ptr_Node_ptr_ptr::new_Node_ptr_ptr_Node_ptr_ptr_0(
        __unwrap_iter_3ac7(__first),
        __unwrap_iter_3ac7(__last),
    )
}

#[inline]
pub unsafe fn __unwrap_range_333e(
    __first: __wrap_iter_Statement_ptr_ptr,
    __last: __wrap_iter_Statement_ptr_ptr,
) -> pair_c46a {
    pair_c46a::new_ee03(__unwrap_iter_17e0(__first), __unwrap_iter_17e0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_e013(
    __first: __wrap_iter_const_Statement_ptr_ptr,
    __last: __wrap_iter_const_Statement_ptr_ptr,
) -> pair_1c3c {
    pair_1c3c::new_85a4(__unwrap_iter_35c3(__first), __unwrap_iter_35c3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_ef93(
    __first: __wrap_iter_SwitchCase_ptr_ptr,
    __last: __wrap_iter_SwitchCase_ptr_ptr,
) -> pair_3197 {
    pair_3197::new_de04(__unwrap_iter_48d3(__first), __unwrap_iter_48d3(__last))
}

#[inline]
pub unsafe fn __unwrap_range_d2be(
    __first: __wrap_iter_VariableDeclarator_ptr_ptr,
    __last: __wrap_iter_VariableDeclarator_ptr_ptr,
) -> pair_6453 {
    pair_6453::new_3f7e(__unwrap_iter_e6e4(__first), __unwrap_iter_e6e4(__last))
}

#[inline]
pub unsafe fn __unwrap_range_5390(__first: __wrap_iter_u32_ptr, __last: __wrap_iter_u32_ptr) -> pair_u32_ptr_u32_ptr {
    pair_u32_ptr_u32_ptr::new_u32_ptr_u32_ptr_0(__unwrap_iter_7b97(__first), __unwrap_iter_7b97(__last))
}

#[inline]
pub unsafe fn __unwrap_range_b811(
    __first: *mut pair_Slot_Statement_ptr,
    __last: *mut pair_Slot_Statement_ptr,
) -> pair_69e3 {
    pair_69e3::new_62fb(__unwrap_iter_4d0d(__first), __unwrap_iter_4d0d(__last))
}

#[inline]
pub unsafe fn __unwrap_range_4417(
    __first: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __last: reverse_iterator_pair_Slot_Statement_ptr_ptr,
) -> pair_6ab0 {
    pair_6ab0::new_90c8(__unwrap_iter_6dcb(__first), __unwrap_iter_6dcb(__last))
}

#[inline]
pub unsafe fn __unwrap_range_82f8(__first: reverse_iterator_u32_ptr, __last: reverse_iterator_u32_ptr) -> pair_6708 {
    pair_6708::new_d5eb(__unwrap_iter_ace0(__first), __unwrap_iter_ace0(__last))
}

#[inline]
pub unsafe fn __unwrap_range_string_ptr_ptr_string_ptr_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
) -> pair_string_ptr_ptr_string_ptr_ptr {
    pair_string_ptr_ptr_string_ptr_ptr::__Cr_new_string_ptr_ptr_string_ptr_ptr_0_string_ptr_ptr_ref_string_ptr_ptr_ref_155_c64ae(__unwrap_iter_string_ptr_ptr_052e(__first), __unwrap_iter_string_ptr_ptr_052e(__last))
}

#[inline]
pub unsafe fn __unwrap_range_752f(__first: *mut *mut vector_ArgSpec, __last: *mut *mut vector_ArgSpec) -> pair_94d7 {
    pair_94d7::new_2ecd(__unwrap_iter_5823(__first), __unwrap_iter_5823(__last))
}

#[inline]
pub unsafe fn __rewrap_range_const_Param_ptr_eae5(__orig_iter: *const Param, __iter: *const Param) -> *const Param {
    __rewrap_iter_const_Param_ptr_47e4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_189f(
    __orig_iter: *const ApiGenerator,
    __iter: *const ApiGenerator,
) -> *const ApiGenerator {
    __rewrap_iter_842f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_085a(__orig_iter: *const ArgSpec, __iter: *const ArgSpec) -> *const ArgSpec {
    __rewrap_iter_52eb(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_3b96(
    __orig_iter: *const BuiltinFunction,
    __iter: *const BuiltinFunction,
) -> *const BuiltinFunction {
    __rewrap_iter_2a09(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_63d5(
    __orig_iter: *const BuiltinGlobal,
    __iter: *const BuiltinGlobal,
) -> *const BuiltinGlobal {
    __rewrap_iter_761c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_7410(__orig_iter: *const BuiltinType, __iter: *const BuiltinType) -> *const BuiltinType {
    __rewrap_iter_78d6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_76bd(
    __orig_iter: *const CaptureTrigger,
    __iter: *const CaptureTrigger,
) -> *const CaptureTrigger {
    __rewrap_iter_ce06(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_9278(
    __orig_iter: *const *const Component,
    __iter: *const *const Component,
) -> *const *const Component {
    __rewrap_iter_754b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_const_JsType_ptr_4dc3(__orig_iter: *const JsType, __iter: *const JsType) -> *const JsType {
    __rewrap_iter_const_JsType_ptr_6729(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_005e(__orig_iter: *const JsonValue, __iter: *const JsonValue) -> *const JsonValue {
    __rewrap_iter_a907(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_16d2(__orig_iter: *const KnownKey, __iter: *const KnownKey) -> *const KnownKey {
    __rewrap_iter_b65e(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d985(
    __orig_iter: *const NativeFunction,
    __iter: *const NativeFunction,
) -> *const NativeFunction {
    __rewrap_iter_6ba9(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_aa65(__orig_iter: *const OptionKey, __iter: *const OptionKey) -> *const OptionKey {
    __rewrap_iter_bb81(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_569e(__orig_iter: *const ParamSpec, __iter: *const ParamSpec) -> *const ParamSpec {
    __rewrap_iter_2d83(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_fd3d(__orig_iter: *const PrivateName, __iter: *const PrivateName) -> *const PrivateName {
    __rewrap_iter_d9f8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e425(
    __orig_iter: *const ShapesGenerator,
    __iter: *const ShapesGenerator,
) -> *const ShapesGenerator {
    __rewrap_iter_b27c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Variable_ptr_ptr_8127(
    __orig_iter: *mut *const Variable,
    __iter: *mut *const Variable,
) -> *mut *const Variable {
    __rewrap_iter_Variable_ptr_ptr_e5eb(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ec94(__orig_iter: *const Variable, __iter: *const Variable) -> *const Variable {
    __rewrap_iter_edba(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_7b42(__orig_iter: *const WasmType, __iter: *const WasmType) -> *const WasmType {
    __rewrap_iter_258f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_07d1(
    __orig_iter: *const pair_string_JsonValue,
    __iter: *const pair_string_JsonValue,
) -> *const pair_string_JsonValue {
    __rewrap_iter_5285(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_e398(
    __orig_iter: *const pair_string_string,
    __iter: *const pair_string_string,
) -> *const pair_string_string {
    __rewrap_iter_6fa1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_281b(
    __orig_iter: *const pair_string_view_i32,
    __iter: *const pair_string_view_i32,
) -> *const pair_string_view_i32 {
    __rewrap_iter_cdf7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ac98(
    __orig_iter: *const pair_string_view_string_view,
    __iter: *const pair_string_view_string_view,
) -> *const pair_string_view_string_view {
    __rewrap_iter_e9cc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2b9d(
    __orig_iter: *const pair_u32_u32,
    __iter: *const pair_u32_u32,
) -> *const pair_u32_u32 {
    __rewrap_iter_474f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_0952(__orig_iter: *const string_view, __iter: *const string_view) -> *const string_view {
    __rewrap_iter_d5dc(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ad84(
    __orig_iter: *const *mut FakeComponent,
    __iter: *const *mut FakeComponent,
) -> *const *mut FakeComponent {
    __rewrap_iter_59a5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_c857(
    __orig_iter: *mut BuiltinFunction,
    __iter: *mut BuiltinFunction,
) -> *mut BuiltinFunction {
    __rewrap_iter_002b(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_010f(
    __orig_iter: *const *mut Generator,
    __iter: *const *mut Generator,
) -> *const *mut Generator {
    __rewrap_iter_f9c5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_JsType_ptr_JsType_ptr_JsType_ptr(
    __orig_iter: *mut JsType,
    __iter: *mut JsType,
) -> *mut JsType {
    __rewrap_iter_JsType_ptr_7477(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_8c92(
    __orig_iter: *const *mut Mutator,
    __iter: *const *mut Mutator,
) -> *const *mut Mutator {
    __rewrap_iter_2fa6(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_PrivateName_ptr_359d(
    __orig_iter: *mut PrivateName,
    __iter: *mut PrivateName,
) -> *mut PrivateName {
    __rewrap_iter_PrivateName_ptr_45e8(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Variable_ptr_4f63(__orig_iter: *mut Variable, __iter: *mut Variable) -> *mut Variable {
    __rewrap_iter_Variable_ptr_3100(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_WasmType_ptr_3bcb(__orig_iter: *mut WasmType, __iter: *mut WasmType) -> *mut WasmType {
    __rewrap_iter_WasmType_ptr_e9d5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Binding_ptr_ptr_72f7(
    __orig_iter: *mut *mut Binding,
    __iter: *mut *mut Binding,
) -> *mut *mut Binding {
    __rewrap_iter_Binding_ptr_ptr_44c7(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d772(
    __orig_iter: *mut *mut Expression,
    __iter: *mut *mut Expression,
) -> *mut *mut Expression {
    __rewrap_iter_d245(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_62d8(
    __orig_iter: *const *mut Expression,
    __iter: *const *mut Expression,
) -> *const *mut Expression {
    __rewrap_iter_0926(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Node_ptr_ptr_e2d4(__orig_iter: *mut *mut Node, __iter: *mut *mut Node) -> *mut *mut Node {
    __rewrap_iter_Node_ptr_ptr_abae(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_40e7(__orig_iter: *const *mut Node, __iter: *const *mut Node) -> *const *mut Node {
    __rewrap_iter_c970(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_Scope_ptr_ptr_d8b5(
    __orig_iter: *mut *mut Scope,
    __iter: *mut *mut Scope,
) -> *mut *mut Scope {
    __rewrap_iter_Scope_ptr_ptr_1199(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_2404(
    __orig_iter: *mut *mut Statement,
    __iter: *mut *mut Statement,
) -> *mut *mut Statement {
    __rewrap_iter_f51c(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_7c45(
    __orig_iter: *const *mut Statement,
    __iter: *const *mut Statement,
) -> *const *mut Statement {
    __rewrap_iter_e4e0(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_24d7(
    __orig_iter: *mut *mut SwitchCase,
    __iter: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    __rewrap_iter_58c3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_baf2(
    __orig_iter: *const *mut SwitchCase,
    __iter: *const *mut SwitchCase,
) -> *const *mut SwitchCase {
    __rewrap_iter_26ac(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d040(
    __orig_iter: *const *mut TemplateElement,
    __iter: *const *mut TemplateElement,
) -> *const *mut TemplateElement {
    __rewrap_iter_7db2(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_ca39(
    __orig_iter: *mut *mut VariableDeclarator,
    __iter: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    __rewrap_iter_6c4d(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_bb86(
    __orig_iter: *const *mut VariableDeclarator,
    __iter: *const *mut VariableDeclarator,
) -> *const *mut VariableDeclarator {
    __rewrap_iter_744f(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a436(
    __orig_iter: __wrap_iter_const_string_ptr,
    __iter: *const string,
) -> __wrap_iter_const_string_ptr {
    __rewrap_iter_a1d4(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_34f2(
    __orig_iter: __wrap_iter_const_string_view_ptr,
    __iter: *const string_view,
) -> __wrap_iter_const_string_view_ptr {
    __rewrap_iter_2570(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_aa23(__orig_iter: __wrap_iter_JsType_ptr, __iter: *mut JsType) -> __wrap_iter_JsType_ptr {
    __rewrap_iter_dfff(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_a3c6(
    __orig_iter: __wrap_iter_WasmType_ptr,
    __iter: *mut WasmType,
) -> __wrap_iter_WasmType_ptr {
    __rewrap_iter_4902(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_6c11(
    __orig_iter: __wrap_iter_Expression_ptr_ptr,
    __iter: *mut *mut Expression,
) -> __wrap_iter_Expression_ptr_ptr {
    __rewrap_iter_8703(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_d833(
    __orig_iter: __wrap_iter_Node_ptr_ptr,
    __iter: *mut *mut Node,
) -> __wrap_iter_Node_ptr_ptr {
    __rewrap_iter_f970(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_bd82(
    __orig_iter: __wrap_iter_Statement_ptr_ptr,
    __iter: *mut *mut Statement,
) -> __wrap_iter_Statement_ptr_ptr {
    __rewrap_iter_a7da(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_05ff(
    __orig_iter: __wrap_iter_const_Statement_ptr_ptr,
    __iter: *const *mut Statement,
) -> __wrap_iter_const_Statement_ptr_ptr {
    __rewrap_iter_b0fe(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_4e69(
    __orig_iter: __wrap_iter_SwitchCase_ptr_ptr,
    __iter: *mut *mut SwitchCase,
) -> __wrap_iter_SwitchCase_ptr_ptr {
    __rewrap_iter_76f1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_58c8(
    __orig_iter: __wrap_iter_VariableDeclarator_ptr_ptr,
    __iter: *mut *mut VariableDeclarator,
) -> __wrap_iter_VariableDeclarator_ptr_ptr {
    __rewrap_iter_77fd(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1624(__orig_iter: __wrap_iter_u32_ptr, __iter: *mut u32) -> __wrap_iter_u32_ptr {
    __rewrap_iter_38a5(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_5f5e(
    __orig_iter: *mut pair_Slot_Statement_ptr,
    __iter: *mut pair_Slot_Statement_ptr,
) -> *mut pair_Slot_Statement_ptr {
    __rewrap_iter_5ac3(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_97c9(
    __orig_iter: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __iter: reverse_iterator_pair_Slot_Statement_ptr_ptr,
) -> reverse_iterator_pair_Slot_Statement_ptr_ptr {
    __rewrap_iter_7bbb(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_1c70(
    __orig_iter: reverse_iterator_u32_ptr,
    __iter: reverse_iterator_u32_ptr,
) -> reverse_iterator_u32_ptr {
    __rewrap_iter_8586(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_string_ptr_ptr_e81e(
    __orig_iter: *mut *mut string,
    __iter: *mut *mut string,
) -> *mut *mut string {
    __rewrap_iter_string_ptr_ptr_35f1(__orig_iter, __iter)
}

#[inline]
pub unsafe fn __rewrap_range_da6f(
    __orig_iter: *mut *mut vector_ArgSpec,
    __iter: *mut *mut vector_ArgSpec,
) -> *mut *mut vector_ArgSpec {
    __rewrap_iter_6a78(__orig_iter, __iter)
}
