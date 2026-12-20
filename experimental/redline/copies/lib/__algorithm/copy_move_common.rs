//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_move_common.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0c44, __in_out_result_0e41, __in_out_result_1cd5, __in_out_result_1dc5, __in_out_result_2325,
    __in_out_result_23b6, __in_out_result_2a7f, __in_out_result_2bee, __in_out_result_2c53, __in_out_result_2dba,
    __in_out_result_2ffd, __in_out_result_3233, __in_out_result_34ed, __in_out_result_3594, __in_out_result_38b1,
    __in_out_result_3967, __in_out_result_3dba, __in_out_result_44b9, __in_out_result_475a, __in_out_result_47da,
    __in_out_result_48ea, __in_out_result_4e10, __in_out_result_5458, __in_out_result_599b, __in_out_result_5c8e,
    __in_out_result_6831, __in_out_result_6ca4, __in_out_result_6ef6, __in_out_result_8004, __in_out_result_80e8,
    __in_out_result_91fa, __in_out_result_95f1, __in_out_result_97b2, __in_out_result_9c18,
    __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr, __in_out_result_JsType_ptr_JsType_ptr,
    __in_out_result_Node_ptr_ptr_Node_ptr_ptr, __in_out_result_PrivateName_ptr_PrivateName_ptr,
    __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr, __in_out_result_Variable_ptr_Variable_ptr,
    __in_out_result_Variable_ptr_ptr_a1bf, __in_out_result_WasmType_ptr_WasmType_ptr,
    __in_out_result___wrap_iter_u32_ptr_u32_ptr, __in_out_result_b079, __in_out_result_b0df, __in_out_result_b3f3,
    __in_out_result_b42b, __in_out_result_baad, __in_out_result_bc79, __in_out_result_c212, __in_out_result_c96b,
    __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr, __in_out_result_const_JsType_ptr_JsType_ptr,
    __in_out_result_const_KnownKey_ptr_KnownKey_ptr, __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr,
    __in_out_result_const_Param_ptr_Param_ptr, __in_out_result_const_Variable_ptr_Variable_ptr,
    __in_out_result_const_WasmType_ptr_WasmType_ptr, __in_out_result_const_string_view_ptr_string_ptr,
    __in_out_result_d36b, __in_out_result_deae, __in_out_result_e07f, __in_out_result_e960, __in_out_result_eda2,
    __in_out_result_f59a, __in_out_result_f8e2, __in_out_result_u32_ptr___wrap_iter_u32_ptr,
    __in_out_result_u32_ptr_bcd9,
};
use crate::experimental::redline::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_002b, __rewrap_iter_01db, __rewrap_iter_2c55, __rewrap_iter_30fe, __rewrap_iter_38a5,
    __rewrap_iter_3d4b, __rewrap_iter_3e70, __rewrap_iter_4a51, __rewrap_iter_5760, __rewrap_iter_57cc,
    __rewrap_iter_58c3, __rewrap_iter_6094, __rewrap_iter_624e, __rewrap_iter_660e, __rewrap_iter_6a78,
    __rewrap_iter_6c4d, __rewrap_iter_783c, __rewrap_iter_82e2, __rewrap_iter_9e74,
    __rewrap_iter_ApiGenerator_ptr_b637, __rewrap_iter_ArgSpec_ptr_335f, __rewrap_iter_Binding_ptr_ptr_44c7,
    __rewrap_iter_BuiltinType_ptr_62d9, __rewrap_iter_JsType_ptr_7477, __rewrap_iter_JsonValue_ptr_6d98,
    __rewrap_iter_KnownKey_ptr_d776, __rewrap_iter_Mutator_ptr_ptr_c608, __rewrap_iter_Node_ptr_ptr_abae,
    __rewrap_iter_OptionKey_ptr_3507, __rewrap_iter_ParamSpec_ptr_9eab, __rewrap_iter_Param_ptr_f467,
    __rewrap_iter_PrivateName_ptr_45e8, __rewrap_iter_Scope_ptr_ptr_1199, __rewrap_iter_Variable_ptr_3100,
    __rewrap_iter_Variable_ptr_ptr_e5eb, __rewrap_iter_WasmType_ptr_e9d5, __rewrap_iter_d245, __rewrap_iter_d306,
    __rewrap_iter_f51c, __rewrap_iter_string_ptr_ptr_35f1, __unwrap_iter_16e6, __unwrap_iter_17bd, __unwrap_iter_273d,
    __unwrap_iter_2cfe, __unwrap_iter_321f, __unwrap_iter_339c, __unwrap_iter_5047, __unwrap_iter_5751,
    __unwrap_iter_5823, __unwrap_iter_6a8b, __unwrap_iter_6c1b, __unwrap_iter_7c52, __unwrap_iter_85f0,
    __unwrap_iter_9066, __unwrap_iter_9888, __unwrap_iter_ApiGenerator_ptr_20c9, __unwrap_iter_ArgSpec_ptr_622d,
    __unwrap_iter_Binding_ptr_ptr_471c, __unwrap_iter_BuiltinType_ptr_d9e3, __unwrap_iter_JsType_ptr_9738,
    __unwrap_iter_JsonValue_ptr_0d17, __unwrap_iter_KnownKey_ptr_5828, __unwrap_iter_Mutator_ptr_ptr_4a8c,
    __unwrap_iter_Node_ptr_ptr_ed9b, __unwrap_iter_OptionKey_ptr_c8ac, __unwrap_iter_ParamSpec_ptr_c3d5,
    __unwrap_iter_Param_ptr_ed30, __unwrap_iter_PrivateName_ptr_c39b, __unwrap_iter_Scope_ptr_ptr_0fcc,
    __unwrap_iter_Variable_ptr_94a6, __unwrap_iter_Variable_ptr_ptr_e3ef, __unwrap_iter_WasmType_ptr_d98c,
    __unwrap_iter_baa2, __unwrap_iter_ce1e, __unwrap_iter_d88a, __unwrap_iter_e8c3, __unwrap_iter_f5b3,
    __unwrap_iter_ff77, __unwrap_iter_string_ptr_ptr_052e,
};
use crate::experimental::redline::copies::lib::__algorithm::unwrap_range::{
    __rewrap_range_005e, __rewrap_range_010f, __rewrap_range_05ff, __rewrap_range_07d1, __rewrap_range_085a,
    __rewrap_range_0952, __rewrap_range_1624, __rewrap_range_16d2, __rewrap_range_189f, __rewrap_range_1c70,
    __rewrap_range_2404, __rewrap_range_24d7, __rewrap_range_281b, __rewrap_range_2b9d, __rewrap_range_34f2,
    __rewrap_range_3b96, __rewrap_range_40e7, __rewrap_range_4e69, __rewrap_range_569e, __rewrap_range_58c8,
    __rewrap_range_5f5e, __rewrap_range_62d8, __rewrap_range_63d5, __rewrap_range_6c11, __rewrap_range_7410,
    __rewrap_range_76bd, __rewrap_range_7b42, __rewrap_range_7c45, __rewrap_range_8c92, __rewrap_range_9278,
    __rewrap_range_97c9, __rewrap_range_Binding_ptr_ptr_72f7, __rewrap_range_JsType_ptr_JsType_ptr_JsType_ptr,
    __rewrap_range_Node_ptr_ptr_e2d4, __rewrap_range_PrivateName_ptr_359d, __rewrap_range_Scope_ptr_ptr_d8b5,
    __rewrap_range_Variable_ptr_4f63, __rewrap_range_Variable_ptr_ptr_8127, __rewrap_range_WasmType_ptr_3bcb,
    __rewrap_range_a3c6, __rewrap_range_a436, __rewrap_range_aa23, __rewrap_range_aa65, __rewrap_range_ac98,
    __rewrap_range_ad84, __rewrap_range_baf2, __rewrap_range_bb86, __rewrap_range_bd82, __rewrap_range_c857,
    __rewrap_range_ca39, __rewrap_range_const_JsType_ptr_4dc3, __rewrap_range_const_Param_ptr_eae5,
    __rewrap_range_d040, __rewrap_range_d772, __rewrap_range_d833, __rewrap_range_d985, __rewrap_range_da6f,
    __rewrap_range_e398, __rewrap_range_e425, __rewrap_range_ec94, __rewrap_range_fd3d,
    __rewrap_range_string_ptr_ptr_e81e, __unwrap_range_0b78, __unwrap_range_1369, __unwrap_range_1b86,
    __unwrap_range_2262, __unwrap_range_22e9, __unwrap_range_2aad, __unwrap_range_333e, __unwrap_range_3881,
    __unwrap_range_38b7, __unwrap_range_3b8c, __unwrap_range_3de8, __unwrap_range_4417, __unwrap_range_456b,
    __unwrap_range_4d92, __unwrap_range_5390, __unwrap_range_5b56, __unwrap_range_5c3d, __unwrap_range_62df,
    __unwrap_range_6393, __unwrap_range_63e4, __unwrap_range_6c2a, __unwrap_range_752f, __unwrap_range_7715,
    __unwrap_range_78b9, __unwrap_range_82f8, __unwrap_range_84dd, __unwrap_range_8579, __unwrap_range_862b,
    __unwrap_range_8b82, __unwrap_range_9efb, __unwrap_range_Binding_ptr_ptr_Binding_ptr_ptr,
    __unwrap_range_JsType_ptr_JsType_ptr, __unwrap_range_Node_ptr_ptr_Node_ptr_ptr,
    __unwrap_range_PrivateName_ptr_PrivateName_ptr, __unwrap_range_Scope_ptr_ptr_Scope_ptr_ptr,
    __unwrap_range_Variable_ptr_Variable_ptr, __unwrap_range_Variable_ptr_ptr_871b,
    __unwrap_range_WasmType_ptr_WasmType_ptr, __unwrap_range_a76a, __unwrap_range_aac3, __unwrap_range_ad81,
    __unwrap_range_aebb, __unwrap_range_b811, __unwrap_range_c9b2, __unwrap_range_cb2a,
    __unwrap_range_const_JsType_ptr_4db4, __unwrap_range_const_Param_ptr_const_Param_ptr, __unwrap_range_d2be,
    __unwrap_range_d325, __unwrap_range_d3b2, __unwrap_range_e013, __unwrap_range_ef93, __unwrap_range_f24c,
    __unwrap_range_f354, __unwrap_range_f53a, __unwrap_range_f710, __unwrap_range_fd12, __unwrap_range_ffba,
    __unwrap_range_string_ptr_ptr_string_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::reverse_iterator::{
    reverse_iterator_5dc6, reverse_iterator___wrap_iter_u32_ptr, reverse_iterator_pair_Slot_Statement_ptr_ptr,
    reverse_iterator_u32_ptr,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_pair_Slot_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__string::constexpr_c_functions::{
    __constexpr_memmove_47b3, __constexpr_memmove_8b23, __constexpr_memmove_ApiGenerator_const_ApiGenerator,
    __constexpr_memmove_ArgSpec_const_ArgSpec, __constexpr_memmove_Binding_ptr_Binding_ptr,
    __constexpr_memmove_BuiltinFunction_5062, __constexpr_memmove_BuiltinFunction_BuiltinFunction,
    __constexpr_memmove_CaptureTrigger_fbdc, __constexpr_memmove_Expression_ptr_Expression_ptr,
    __constexpr_memmove_Expression_ptr_a108, __constexpr_memmove_Generator_ptr_71dd, __constexpr_memmove_JsType_JsType,
    __constexpr_memmove_JsType_const_JsType, __constexpr_memmove_KnownKey_const_KnownKey,
    __constexpr_memmove_Mutator_ptr_const_Mutator_ptr, __constexpr_memmove_NativeFunction_c8d4,
    __constexpr_memmove_Node_ptr_Node_ptr, __constexpr_memmove_Node_ptr_const_Node_ptr,
    __constexpr_memmove_OptionKey_const_OptionKey, __constexpr_memmove_ParamSpec_const_ParamSpec,
    __constexpr_memmove_Param_const_Param, __constexpr_memmove_PrivateName_PrivateName,
    __constexpr_memmove_PrivateName_const_PrivateName, __constexpr_memmove_Scope_ptr_Scope_ptr,
    __constexpr_memmove_ShapesGenerator_99a0, __constexpr_memmove_Statement_ptr_1b5b,
    __constexpr_memmove_Statement_ptr_Statement_ptr, __constexpr_memmove_SwitchCase_ptr_0013,
    __constexpr_memmove_SwitchCase_ptr_SwitchCase_ptr, __constexpr_memmove_Variable_Variable,
    __constexpr_memmove_Variable_const_Variable, __constexpr_memmove_WasmType_WasmType,
    __constexpr_memmove_WasmType_const_WasmType, __constexpr_memmove_a0a9, __constexpr_memmove_c06f,
    __constexpr_memmove_db23, __constexpr_memmove_ddb1, __constexpr_memmove_ea80,
    __constexpr_memmove_string_ptr_string_ptr, __constexpr_memmove_string_view_const_string_view,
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
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result_const_string_ptr_string_ptr, __in_out_result_string_ptr_ptr_string_ptr_ptr,
    __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__algorithm::move_::__move_impl__ClassicAlgPolicy;
use crate::lib::__algorithm::move_backward::__move_backward_impl__ClassicAlgPolicy;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_u32_ptr_u32_ptr;
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __rewrap_iter_00cf, __rewrap_iter_pair_u32_u32_ptr_61b1, __rewrap_iter_string_ptr_6f15,
    __rewrap_iter_string_view_ptr_4283, __rewrap_iter_u32_ptr_u32_ptr_7e41, __unwrap_iter_7b97, __unwrap_iter_bf74,
    __unwrap_iter_pair_u32_u32_ptr_3ad3, __unwrap_iter_string_ptr_a0a5, __unwrap_iter_string_view_ptr_1136,
    __unwrap_iter_u32_ptr_9efb,
};
use crate::src::copies::lib::__algorithm::unwrap_range::{
    __rewrap_range_0401, __rewrap_range_u32_ptr_u32_ptr_u32_ptr, __unwrap_range_5e81, __unwrap_range_6b0a,
    __unwrap_range_7f66, __unwrap_range_af7c, __unwrap_range_u32_ptr_u32_ptr,
};
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_string_view_ptr, __wrap_iter_u32_ptr};
use crate::src::copies::lib::__utility::pair::{pair_string_view_string_view, pair_u32_u32};

#[inline]
pub unsafe fn __copy_trivial_impl_const_Param_Param(
    __first: *const Param,
    __last: *const Param,
    __result: *mut Param,
) -> __in_out_result_const_Param_ptr_Param_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Param_const_Param(__result, __first, n);
    __in_out_result_const_Param_ptr_Param_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ApiGenerator_ApiGenerator(
    __first: *const ApiGenerator,
    __last: *const ApiGenerator,
    __result: *mut ApiGenerator,
) -> __in_out_result_3594 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ApiGenerator_const_ApiGenerator(__result, __first, n);
    __in_out_result_3594 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ArgSpec_ArgSpec(
    __first: *const ArgSpec,
    __last: *const ArgSpec,
    __result: *mut ArgSpec,
) -> __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ArgSpec_const_ArgSpec(__result, __first, n);
    __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_29ac(
    __first: *const BuiltinFunction,
    __last: *const BuiltinFunction,
    __result: *mut BuiltinFunction,
) -> __in_out_result_38b1 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_BuiltinFunction_5062(__result, __first, n);
    __in_out_result_38b1 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_ce41(
    __first: *const CaptureTrigger,
    __last: *const CaptureTrigger,
    __result: *mut CaptureTrigger,
) -> __in_out_result_3dba {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_CaptureTrigger_fbdc(__result, __first, n);
    __in_out_result_3dba { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_4ba3(
    __first: *const *const Component,
    __last: *const *const Component,
    __result: *mut *const Component,
) -> __in_out_result_9c18 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_a0a9(__result, __first, n);
    __in_out_result_9c18 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_JsType_JsType(
    __first: *const JsType,
    __last: *const JsType,
    __result: *mut JsType,
) -> __in_out_result_const_JsType_ptr_JsType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_JsType_const_JsType(__result, __first, n);
    __in_out_result_const_JsType_ptr_JsType_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_KnownKey_KnownKey(
    __first: *const KnownKey,
    __last: *const KnownKey,
    __result: *mut KnownKey,
) -> __in_out_result_const_KnownKey_ptr_KnownKey_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_KnownKey_const_KnownKey(__result, __first, n);
    __in_out_result_const_KnownKey_ptr_KnownKey_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_4533(
    __first: *const NativeFunction,
    __last: *const NativeFunction,
    __result: *mut NativeFunction,
) -> __in_out_result_47da {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_NativeFunction_c8d4(__result, __first, n);
    __in_out_result_47da { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_OptionKey_OptionKey(
    __first: *const OptionKey,
    __last: *const OptionKey,
    __result: *mut OptionKey,
) -> __in_out_result_b42b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_OptionKey_const_OptionKey(__result, __first, n);
    __in_out_result_b42b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_ParamSpec_ParamSpec(
    __first: *const ParamSpec,
    __last: *const ParamSpec,
    __result: *mut ParamSpec,
) -> __in_out_result_b079 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ParamSpec_const_ParamSpec(__result, __first, n);
    __in_out_result_b079 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_PrivateName_PrivateName(
    __first: *const PrivateName,
    __last: *const PrivateName,
    __result: *mut PrivateName,
) -> __in_out_result_baad {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_PrivateName_const_PrivateName(__result, __first, n);
    __in_out_result_baad { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_73ab(
    __first: *const ShapesGenerator,
    __last: *const ShapesGenerator,
    __result: *mut ShapesGenerator,
) -> __in_out_result_6ef6 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ShapesGenerator_99a0(__result, __first, n);
    __in_out_result_6ef6 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_fe16(
    __first: *mut *const Variable,
    __last: *mut *const Variable,
    __result: *mut *const Variable,
) -> __in_out_result_Variable_ptr_ptr_a1bf {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ddb1(__result, __first, n);
    __in_out_result_Variable_ptr_ptr_a1bf { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Variable_Variable(
    __first: *const Variable,
    __last: *const Variable,
    __result: *mut Variable,
) -> __in_out_result_const_Variable_ptr_Variable_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Variable_const_Variable(__result, __first, n);
    __in_out_result_const_Variable_ptr_Variable_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_WasmType_WasmType(
    __first: *const WasmType,
    __last: *const WasmType,
    __result: *mut WasmType,
) -> __in_out_result_const_WasmType_ptr_WasmType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmType_const_WasmType(__result, __first, n);
    __in_out_result_const_WasmType_ptr_WasmType_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_string_view_string_view(
    __first: *const string_view,
    __last: *const string_view,
    __result: *mut string_view,
) -> __in_out_result_2325 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_string_view_const_string_view(__result, __first, n);
    __in_out_result_2325 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_f62f(
    __first: *const *mut FakeComponent,
    __last: *const *mut FakeComponent,
    __result: *mut *mut FakeComponent,
) -> __in_out_result_48ea {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_c06f(__result, __first, n);
    __in_out_result_48ea { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_BuiltinFunction_BuiltinFunction(
    __first: *mut BuiltinFunction,
    __last: *mut BuiltinFunction,
    __result: *mut BuiltinFunction,
) -> __in_out_result_0c44 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_BuiltinFunction_BuiltinFunction(__result, __first, n);
    __in_out_result_0c44 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_83eb(
    __first: *const *mut Generator,
    __last: *const *mut Generator,
    __result: *mut *mut Generator,
) -> __in_out_result_3967 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Generator_ptr_71dd(__result, __first, n);
    __in_out_result_3967 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_JsType_JsType(
    __first: *mut JsType,
    __last: *mut JsType,
    __result: *mut JsType,
) -> __in_out_result_JsType_ptr_JsType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_JsType_JsType(__result, __first, n);
    __in_out_result_JsType_ptr_JsType_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Mutator_ptr_Mutator_ptr(
    __first: *const *mut Mutator,
    __last: *const *mut Mutator,
    __result: *mut *mut Mutator,
) -> __in_out_result_b0df {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Mutator_ptr_const_Mutator_ptr(__result, __first, n);
    __in_out_result_b0df { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_PrivateName_PrivateName(
    __first: *mut PrivateName,
    __last: *mut PrivateName,
    __result: *mut PrivateName,
) -> __in_out_result_PrivateName_ptr_PrivateName_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_PrivateName_PrivateName(__result, __first, n);
    __in_out_result_PrivateName_ptr_PrivateName_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Variable_Variable(
    __first: *mut Variable,
    __last: *mut Variable,
    __result: *mut Variable,
) -> __in_out_result_Variable_ptr_Variable_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Variable_Variable(__result, __first, n);
    __in_out_result_Variable_ptr_Variable_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_WasmType_WasmType(
    __first: *mut WasmType,
    __last: *mut WasmType,
    __result: *mut WasmType,
) -> __in_out_result_WasmType_ptr_WasmType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_WasmType_WasmType(__result, __first, n);
    __in_out_result_WasmType_ptr_WasmType_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Binding_ptr_Binding_ptr(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    __result: *mut *mut Binding,
) -> __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Binding_ptr_Binding_ptr(__result, __first, n);
    __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Expression_ptr_Expression_ptr(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) -> __in_out_result_44b9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Expression_ptr_Expression_ptr(__result, __first, n);
    __in_out_result_44b9 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_841a(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
    __result: *mut *mut Expression,
) -> __in_out_result_2c53 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Expression_ptr_a108(__result, __first, n);
    __in_out_result_2c53 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Node_ptr_Node_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Node_ptr_Node_ptr(__result, __first, n);
    __in_out_result_Node_ptr_ptr_Node_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_const_Node_ptr_Node_ptr(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Node_ptr_const_Node_ptr(__result, __first, n);
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Scope_ptr_Scope_ptr(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __result: *mut *mut Scope,
) -> __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Scope_ptr_Scope_ptr(__result, __first, n);
    __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_Statement_ptr_Statement_ptr(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) -> __in_out_result_97b2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Statement_ptr_Statement_ptr(__result, __first, n);
    __in_out_result_97b2 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_4128(
    __first: *const *mut Statement,
    __last: *const *mut Statement,
    __result: *mut *mut Statement,
) -> __in_out_result_e07f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_Statement_ptr_1b5b(__result, __first, n);
    __in_out_result_e07f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_SwitchCase_ptr_SwitchCase_ptr(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> __in_out_result_d36b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SwitchCase_ptr_SwitchCase_ptr(__result, __first, n);
    __in_out_result_d36b { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_3244(
    __first: *const *mut SwitchCase,
    __last: *const *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> __in_out_result_23b6 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_SwitchCase_ptr_0013(__result, __first, n);
    __in_out_result_23b6 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_e8aa(
    __first: *const *mut TemplateElement,
    __last: *const *mut TemplateElement,
    __result: *mut *mut TemplateElement,
) -> __in_out_result_4e10 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_47b3(__result, __first, n);
    __in_out_result_4e10 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_6f0f(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> __in_out_result_2a7f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_8b23(__result, __first, n);
    __in_out_result_2a7f { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_8b21(
    __first: *const *mut VariableDeclarator,
    __last: *const *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> __in_out_result_bc79 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_ea80(__result, __first, n);
    __in_out_result_bc79 { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_string_ptr_string_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __result: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_string_ptr_string_ptr(__result, __first, n);
    __in_out_result_string_ptr_ptr_string_ptr_ptr { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_trivial_impl_bb50(
    __first: *mut *mut vector_ArgSpec,
    __last: *mut *mut vector_ArgSpec,
    __result: *mut *mut vector_ArgSpec,
) -> __in_out_result_2dba {
    let n = rt::ptr_diff(__last, __first) as usize;
    __constexpr_memmove_db23(__result, __first, n);
    __in_out_result_2dba { __in_: __last, __out_: __result.add(n) }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_JsType_JsType(
    __first: *mut JsType,
    __last: *mut JsType,
    mut __result: *mut JsType,
) -> __in_out_result_JsType_ptr_JsType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_JsType_JsType(__result, __first, n);
    __in_out_result_JsType_ptr_JsType_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Variable_Variable(
    __first: *mut Variable,
    __last: *mut Variable,
    mut __result: *mut Variable,
) -> __in_out_result_Variable_ptr_Variable_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Variable_Variable(__result, __first, n);
    __in_out_result_Variable_ptr_Variable_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_WasmType_WasmType(
    __first: *mut WasmType,
    __last: *mut WasmType,
    mut __result: *mut WasmType,
) -> __in_out_result_WasmType_ptr_WasmType_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_WasmType_WasmType(__result, __first, n);
    __in_out_result_WasmType_ptr_WasmType_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Binding_ptr_Binding_ptr(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    mut __result: *mut *mut Binding,
) -> __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Binding_ptr_Binding_ptr(__result, __first, n);
    __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Expression_ptr_Expression_ptr(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    mut __result: *mut *mut Expression,
) -> __in_out_result_44b9 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Expression_ptr_Expression_ptr(__result, __first, n);
    __in_out_result_44b9 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Node_ptr_Node_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    mut __result: *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Node_ptr_Node_ptr(__result, __first, n);
    __in_out_result_Node_ptr_ptr_Node_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Scope_ptr_Scope_ptr(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    mut __result: *mut *mut Scope,
) -> __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Scope_ptr_Scope_ptr(__result, __first, n);
    __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_Statement_ptr_Statement_ptr(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    mut __result: *mut *mut Statement,
) -> __in_out_result_97b2 {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_Statement_ptr_Statement_ptr(__result, __first, n);
    __in_out_result_97b2 { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_SwitchCase_ptr_SwitchCase_ptr(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    mut __result: *mut *mut SwitchCase,
) -> __in_out_result_d36b {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_SwitchCase_ptr_SwitchCase_ptr(__result, __first, n);
    __in_out_result_d36b { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_9e0b(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    mut __result: *mut *mut VariableDeclarator,
) -> __in_out_result_2a7f {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_8b23(__result, __first, n);
    __in_out_result_2a7f { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_string_ptr_string_ptr(
    __first: *mut *mut string,
    __last: *mut *mut string,
    mut __result: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_string_ptr_string_ptr(__result, __first, n);
    __in_out_result_string_ptr_ptr_string_ptr_ptr { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_backward_trivial_impl_78be(
    __first: *mut *mut vector_ArgSpec,
    __last: *mut *mut vector_ArgSpec,
    mut __result: *mut *mut vector_ArgSpec,
) -> __in_out_result_2dba {
    let n = rt::ptr_diff(__last, __first) as usize;
    __result = __result.offset((n as isize).wrapping_neg());
    __constexpr_memmove_db23(__result, __first, n);
    __in_out_result_2dba { __in_: __last, __out_: __result }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6f25(
    __first: *const Param,
    __last: *const Param,
    __out_first: *mut Param,
) -> __in_out_result_const_Param_ptr_Param_ptr {
    let range = __unwrap_range_const_Param_ptr_const_Param_ptr(__first, __last);
    let result: __in_out_result_const_Param_ptr_Param_ptr = rt::zeroed!(__copy_impl).call_const_Param_Param_0(
        range.first,
        range.second,
        __unwrap_iter_Param_ptr_ed30(__out_first),
    );
    __in_out_result_const_Param_ptr_Param_ptr {
        __in_: __rewrap_range_const_Param_ptr_eae5(__first, result.__in_),
        __out_: __rewrap_iter_Param_ptr_f467(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bd23(
    __first: *const ApiGenerator,
    __last: *const ApiGenerator,
    __out_first: *mut ApiGenerator,
) -> __in_out_result_3594 {
    let range = __unwrap_range_f24c(__first, __last);
    let result: __in_out_result_3594 =
        rt::zeroed!(__copy_impl).call_3467(range.first, range.second, __unwrap_iter_ApiGenerator_ptr_20c9(__out_first));
    __in_out_result_3594 {
        __in_: __rewrap_range_189f(__first, result.__in_),
        __out_: __rewrap_iter_ApiGenerator_ptr_b637(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5d11(
    __first: *const ArgSpec,
    __last: *const ArgSpec,
    __out_first: *mut ArgSpec,
) -> __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr {
    let range = __unwrap_range_63e4(__first, __last);
    let result: __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr = rt::zeroed!(__copy_impl).call_const_ArgSpec_ArgSpec_0(
        range.first,
        range.second,
        __unwrap_iter_ArgSpec_ptr_622d(__out_first),
    );
    __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr {
        __in_: __rewrap_range_085a(__first, result.__in_),
        __out_: __rewrap_iter_ArgSpec_ptr_335f(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0b93(
    __first: *const BuiltinFunction,
    __last: *const BuiltinFunction,
    __out_first: *mut BuiltinFunction,
) -> __in_out_result_38b1 {
    let range = __unwrap_range_3b8c(__first, __last);
    let result: __in_out_result_38b1 =
        rt::zeroed!(__copy_impl).call_f2f9(range.first, range.second, __unwrap_iter_d88a(__out_first));
    __in_out_result_38b1 {
        __in_: __rewrap_range_3b96(__first, result.__in_),
        __out_: __rewrap_iter_002b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_3c81(
    __first: *const BuiltinGlobal,
    __last: *const BuiltinGlobal,
    __out_first: *mut BuiltinGlobal,
) -> __in_out_result_599b {
    let range = __unwrap_range_5c3d(__first, __last);
    let result: __in_out_result_599b =
        rt::zeroed!(__copy_impl).call_5230(range.first, range.second, __unwrap_iter_5751(__out_first));
    __in_out_result_599b {
        __in_: __rewrap_range_63d5(__first, result.__in_),
        __out_: __rewrap_iter_d306(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_aedb(
    __first: *const BuiltinType,
    __last: *const BuiltinType,
    __out_first: *mut BuiltinType,
) -> __in_out_result_c212 {
    let range = __unwrap_range_8579(__first, __last);
    let result: __in_out_result_c212 =
        rt::zeroed!(__copy_impl).call_4330(range.first, range.second, __unwrap_iter_BuiltinType_ptr_d9e3(__out_first));
    __in_out_result_c212 {
        __in_: __rewrap_range_7410(__first, result.__in_),
        __out_: __rewrap_iter_BuiltinType_ptr_62d9(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8200(
    __first: *const CaptureTrigger,
    __last: *const CaptureTrigger,
    __out_first: *mut CaptureTrigger,
) -> __in_out_result_3dba {
    let range = __unwrap_range_862b(__first, __last);
    let result: __in_out_result_3dba =
        rt::zeroed!(__copy_impl).call_ed10(range.first, range.second, __unwrap_iter_339c(__out_first));
    __in_out_result_3dba {
        __in_: __rewrap_range_76bd(__first, result.__in_),
        __out_: __rewrap_iter_783c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_40a8(
    __first: *const *const Component,
    __last: *const *const Component,
    __out_first: *mut *const Component,
) -> __in_out_result_9c18 {
    let range = __unwrap_range_7715(__first, __last);
    let result: __in_out_result_9c18 =
        rt::zeroed!(__copy_impl).call_4964(range.first, range.second, __unwrap_iter_5047(__out_first));
    __in_out_result_9c18 {
        __in_: __rewrap_range_9278(__first, result.__in_),
        __out_: __rewrap_iter_30fe(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_2793(
    __first: *const JsType,
    __last: *const JsType,
    __out_first: *mut JsType,
) -> __in_out_result_const_JsType_ptr_JsType_ptr {
    let range = __unwrap_range_const_JsType_ptr_4db4(__first, __last);
    let result: __in_out_result_const_JsType_ptr_JsType_ptr = rt::zeroed!(__copy_impl).call_const_JsType_JsType_0(
        range.first,
        range.second,
        __unwrap_iter_JsType_ptr_9738(__out_first),
    );
    __in_out_result_const_JsType_ptr_JsType_ptr {
        __in_: __rewrap_range_const_JsType_ptr_4dc3(__first, result.__in_),
        __out_: __rewrap_iter_JsType_ptr_7477(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_acc2(
    __first: *const JsonValue,
    __last: *const JsonValue,
    __out_first: *mut JsonValue,
) -> __in_out_result_1dc5 {
    let range = __unwrap_range_ad81(__first, __last);
    let result: __in_out_result_1dc5 =
        rt::zeroed!(__copy_impl).call_d6bf(range.first, range.second, __unwrap_iter_JsonValue_ptr_0d17(__out_first));
    __in_out_result_1dc5 {
        __in_: __rewrap_range_005e(__first, result.__in_),
        __out_: __rewrap_iter_JsonValue_ptr_6d98(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e054(
    __first: *const KnownKey,
    __last: *const KnownKey,
    __out_first: *mut KnownKey,
) -> __in_out_result_const_KnownKey_ptr_KnownKey_ptr {
    let range = __unwrap_range_2262(__first, __last);
    let result: __in_out_result_const_KnownKey_ptr_KnownKey_ptr = rt::zeroed!(__copy_impl)
        .call_const_KnownKey_KnownKey_0(range.first, range.second, __unwrap_iter_KnownKey_ptr_5828(__out_first));
    __in_out_result_const_KnownKey_ptr_KnownKey_ptr {
        __in_: __rewrap_range_16d2(__first, result.__in_),
        __out_: __rewrap_iter_KnownKey_ptr_d776(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6fbe(
    __first: *const NativeFunction,
    __last: *const NativeFunction,
    __out_first: *mut NativeFunction,
) -> __in_out_result_47da {
    let range = __unwrap_range_9efb(__first, __last);
    let result: __in_out_result_47da =
        rt::zeroed!(__copy_impl).call_c7ae(range.first, range.second, __unwrap_iter_f5b3(__out_first));
    __in_out_result_47da {
        __in_: __rewrap_range_d985(__first, result.__in_),
        __out_: __rewrap_iter_4a51(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0f81(
    __first: *const OptionKey,
    __last: *const OptionKey,
    __out_first: *mut OptionKey,
) -> __in_out_result_b42b {
    let range = __unwrap_range_fd12(__first, __last);
    let result: __in_out_result_b42b = rt::zeroed!(__copy_impl).call_const_OptionKey_OptionKey_0(
        range.first,
        range.second,
        __unwrap_iter_OptionKey_ptr_c8ac(__out_first),
    );
    __in_out_result_b42b {
        __in_: __rewrap_range_aa65(__first, result.__in_),
        __out_: __rewrap_iter_OptionKey_ptr_3507(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5aec(
    __first: *const ParamSpec,
    __last: *const ParamSpec,
    __out_first: *mut ParamSpec,
) -> __in_out_result_b079 {
    let range = __unwrap_range_c9b2(__first, __last);
    let result: __in_out_result_b079 = rt::zeroed!(__copy_impl).call_const_ParamSpec_ParamSpec_0(
        range.first,
        range.second,
        __unwrap_iter_ParamSpec_ptr_c3d5(__out_first),
    );
    __in_out_result_b079 {
        __in_: __rewrap_range_569e(__first, result.__in_),
        __out_: __rewrap_iter_ParamSpec_ptr_9eab(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_52ba(
    __first: *const PrivateName,
    __last: *const PrivateName,
    __out_first: *mut PrivateName,
) -> __in_out_result_baad {
    let range = __unwrap_range_1b86(__first, __last);
    let result: __in_out_result_baad = rt::zeroed!(__copy_impl).call_const_PrivateName_PrivateName_0(
        range.first,
        range.second,
        __unwrap_iter_PrivateName_ptr_c39b(__out_first),
    );
    __in_out_result_baad {
        __in_: __rewrap_range_fd3d(__first, result.__in_),
        __out_: __rewrap_iter_PrivateName_ptr_45e8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ad06(
    __first: *const ShapesGenerator,
    __last: *const ShapesGenerator,
    __out_first: *mut ShapesGenerator,
) -> __in_out_result_6ef6 {
    let range = __unwrap_range_8b82(__first, __last);
    let result: __in_out_result_6ef6 =
        rt::zeroed!(__copy_impl).call_9283(range.first, range.second, __unwrap_iter_e8c3(__out_first));
    __in_out_result_6ef6 {
        __in_: __rewrap_range_e425(__first, result.__in_),
        __out_: __rewrap_iter_3e70(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d04c(
    __first: *const Variable,
    __last: *const Variable,
    __out_first: *mut Variable,
) -> __in_out_result_const_Variable_ptr_Variable_ptr {
    let range = __unwrap_range_cb2a(__first, __last);
    let result: __in_out_result_const_Variable_ptr_Variable_ptr = rt::zeroed!(__copy_impl)
        .call_const_Variable_Variable_0(range.first, range.second, __unwrap_iter_Variable_ptr_94a6(__out_first));
    __in_out_result_const_Variable_ptr_Variable_ptr {
        __in_: __rewrap_range_ec94(__first, result.__in_),
        __out_: __rewrap_iter_Variable_ptr_3100(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0506(
    __first: *const WasmType,
    __last: *const WasmType,
    __out_first: *mut WasmType,
) -> __in_out_result_const_WasmType_ptr_WasmType_ptr {
    let range = __unwrap_range_5b56(__first, __last);
    let result: __in_out_result_const_WasmType_ptr_WasmType_ptr = rt::zeroed!(__copy_impl)
        .call_const_WasmType_WasmType_0(range.first, range.second, __unwrap_iter_WasmType_ptr_d98c(__out_first));
    __in_out_result_const_WasmType_ptr_WasmType_ptr {
        __in_: __rewrap_range_7b42(__first, result.__in_),
        __out_: __rewrap_iter_WasmType_ptr_e9d5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c1b7(
    __first: *const pair_string_JsonValue,
    __last: *const pair_string_JsonValue,
    __out_first: *mut pair_string_JsonValue,
) -> __in_out_result_2bee {
    let range = __unwrap_range_a76a(__first, __last);
    let result: __in_out_result_2bee =
        rt::zeroed!(__copy_impl).call_2d7e(range.first, range.second, __unwrap_iter_2cfe(__out_first));
    __in_out_result_2bee {
        __in_: __rewrap_range_07d1(__first, result.__in_),
        __out_: __rewrap_iter_5760(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_0a66(
    __first: *const pair_string_string,
    __last: *const pair_string_string,
    __out_first: *mut pair_string_string,
) -> __in_out_result_1cd5 {
    let range = __unwrap_range_af7c(__first, __last);
    let result: __in_out_result_1cd5 =
        rt::zeroed!(__copy_impl).call_e623(range.first, range.second, __unwrap_iter_bf74(__out_first));
    __in_out_result_1cd5 {
        __in_: __rewrap_range_e398(__first, result.__in_),
        __out_: __rewrap_iter_00cf(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e782(
    __first: *const pair_string_view_i32,
    __last: *const pair_string_view_i32,
    __out_first: *mut pair_string_view_i32,
) -> __in_out_result_5458 {
    let range = __unwrap_range_4d92(__first, __last);
    let result: __in_out_result_5458 =
        rt::zeroed!(__copy_impl).call_fa94(range.first, range.second, __unwrap_iter_16e6(__out_first));
    __in_out_result_5458 {
        __in_: __rewrap_range_281b(__first, result.__in_),
        __out_: __rewrap_iter_9e74(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f726(
    __first: *const pair_string_view_string_view,
    __last: *const pair_string_view_string_view,
    __out_first: *mut pair_string_view_string_view,
) -> __in_out_result_f59a {
    let range = __unwrap_range_d3b2(__first, __last);
    let result: __in_out_result_f59a =
        rt::zeroed!(__copy_impl).call_a0cf(range.first, range.second, __unwrap_iter_321f(__out_first));
    __in_out_result_f59a {
        __in_: __rewrap_range_ac98(__first, result.__in_),
        __out_: __rewrap_iter_6094(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e663(
    __first: *const pair_u32_u32,
    __last: *const pair_u32_u32,
    __out_first: *mut pair_u32_u32,
) -> __in_out_result_6ca4 {
    let range = __unwrap_range_62df(__first, __last);
    let result: __in_out_result_6ca4 =
        rt::zeroed!(__copy_impl).call_af94(range.first, range.second, __unwrap_iter_pair_u32_u32_ptr_3ad3(__out_first));
    __in_out_result_6ca4 {
        __in_: __rewrap_range_2b9d(__first, result.__in_),
        __out_: __rewrap_iter_pair_u32_u32_ptr_61b1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_db91(
    __first: *const string_view,
    __last: *const string_view,
    __out_first: *mut string_view,
) -> __in_out_result_2325 {
    let range = __unwrap_range_2aad(__first, __last);
    let result: __in_out_result_2325 = rt::zeroed!(__copy_impl).call_const_string_view_string_view_0(
        range.first,
        range.second,
        __unwrap_iter_string_view_ptr_1136(__out_first),
    );
    __in_out_result_2325 {
        __in_: __rewrap_range_0952(__first, result.__in_),
        __out_: __rewrap_iter_string_view_ptr_4283(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a874(
    __first: *const *mut FakeComponent,
    __last: *const *mut FakeComponent,
    __out_first: *mut *mut FakeComponent,
) -> __in_out_result_48ea {
    let range = __unwrap_range_0b78(__first, __last);
    let result: __in_out_result_48ea =
        rt::zeroed!(__copy_impl).call_2d52(range.first, range.second, __unwrap_iter_85f0(__out_first));
    __in_out_result_48ea {
        __in_: __rewrap_range_ad84(__first, result.__in_),
        __out_: __rewrap_iter_3d4b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5240(
    __first: *const *mut Generator,
    __last: *const *mut Generator,
    __out_first: *mut *mut Generator,
) -> __in_out_result_3967 {
    let range = __unwrap_range_aac3(__first, __last);
    let result: __in_out_result_3967 =
        rt::zeroed!(__copy_impl).call_b48c(range.first, range.second, __unwrap_iter_ce1e(__out_first));
    __in_out_result_3967 {
        __in_: __rewrap_range_010f(__first, result.__in_),
        __out_: __rewrap_iter_624e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5dbd(
    __first: *mut JsType,
    __last: *mut JsType,
    __out_first: *mut JsType,
) -> __in_out_result_JsType_ptr_JsType_ptr {
    let range = __unwrap_range_JsType_ptr_JsType_ptr(__first, __last);
    let result: __in_out_result_JsType_ptr_JsType_ptr = rt::zeroed!(__copy_impl).call_JsType_JsType_0(
        range.first,
        range.second,
        __unwrap_iter_JsType_ptr_9738(__out_first),
    );
    __in_out_result_JsType_ptr_JsType_ptr {
        __in_: __rewrap_range_JsType_ptr_JsType_ptr_JsType_ptr(__first, result.__in_),
        __out_: __rewrap_iter_JsType_ptr_7477(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7b6a(
    __first: *const *mut Mutator,
    __last: *const *mut Mutator,
    __out_first: *mut *mut Mutator,
) -> __in_out_result_b0df {
    let range = __unwrap_range_f354(__first, __last);
    let result: __in_out_result_b0df = rt::zeroed!(__copy_impl).call_const_Mutator_ptr_Mutator_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_Mutator_ptr_ptr_4a8c(__out_first),
    );
    __in_out_result_b0df {
        __in_: __rewrap_range_8c92(__first, result.__in_),
        __out_: __rewrap_iter_Mutator_ptr_ptr_c608(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_e1ee(
    __first: *mut WasmType,
    __last: *mut WasmType,
    __out_first: *mut WasmType,
) -> __in_out_result_WasmType_ptr_WasmType_ptr {
    let range = __unwrap_range_WasmType_ptr_WasmType_ptr(__first, __last);
    let result: __in_out_result_WasmType_ptr_WasmType_ptr = rt::zeroed!(__copy_impl).call_WasmType_WasmType_0(
        range.first,
        range.second,
        __unwrap_iter_WasmType_ptr_d98c(__out_first),
    );
    __in_out_result_WasmType_ptr_WasmType_ptr {
        __in_: __rewrap_range_WasmType_ptr_3bcb(__first, result.__in_),
        __out_: __rewrap_iter_WasmType_ptr_e9d5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7a07(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __out_first: *mut *mut Expression,
) -> __in_out_result_44b9 {
    let range = __unwrap_range_aebb(__first, __last);
    let result: __in_out_result_44b9 = rt::zeroed!(__copy_impl).call_Expression_ptr_Expression_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_9888(__out_first),
    );
    __in_out_result_44b9 {
        __in_: __rewrap_range_d772(__first, result.__in_),
        __out_: __rewrap_iter_d245(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7b93(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
    __out_first: *mut *mut Expression,
) -> __in_out_result_2c53 {
    let range = __unwrap_range_1369(__first, __last);
    let result: __in_out_result_2c53 =
        rt::zeroed!(__copy_impl).call_04df(range.first, range.second, __unwrap_iter_9888(__out_first));
    __in_out_result_2c53 {
        __in_: __rewrap_range_62d8(__first, result.__in_),
        __out_: __rewrap_iter_d245(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ab70(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __out_first: *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    let range = __unwrap_range_Node_ptr_ptr_Node_ptr_ptr(__first, __last);
    let result: __in_out_result_Node_ptr_ptr_Node_ptr_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_8f6a1(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_ed9b(__out_first),
        );
    __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
        __in_: __rewrap_range_Node_ptr_ptr_e2d4(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_abae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5d0c(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __out_first: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    let range = __unwrap_range_d325(__first, __last);
    let result: __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_const_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_97eda(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_ed9b(__out_first),
        );
    __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
        __in_: __rewrap_range_40e7(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_abae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_19ea(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __out_first: *mut *mut Statement,
) -> __in_out_result_97b2 {
    let range = __unwrap_range_6c2a(__first, __last);
    let result: __in_out_result_97b2 = rt::zeroed!(__copy_impl).call_Statement_ptr_Statement_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_baa2(__out_first),
    );
    __in_out_result_97b2 {
        __in_: __rewrap_range_2404(__first, result.__in_),
        __out_: __rewrap_iter_f51c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_242c(
    __first: *const *mut Statement,
    __last: *const *mut Statement,
    __out_first: *mut *mut Statement,
) -> __in_out_result_e07f {
    let range = __unwrap_range_38b7(__first, __last);
    let result: __in_out_result_e07f =
        rt::zeroed!(__copy_impl).call_b94e(range.first, range.second, __unwrap_iter_baa2(__out_first));
    __in_out_result_e07f {
        __in_: __rewrap_range_7c45(__first, result.__in_),
        __out_: __rewrap_iter_f51c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_7fc1(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __out_first: *mut *mut SwitchCase,
) -> __in_out_result_d36b {
    let range = __unwrap_range_3881(__first, __last);
    let result: __in_out_result_d36b = rt::zeroed!(__copy_impl).call_SwitchCase_ptr_SwitchCase_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_9066(__out_first),
    );
    __in_out_result_d36b {
        __in_: __rewrap_range_24d7(__first, result.__in_),
        __out_: __rewrap_iter_58c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_bc5c(
    __first: *const *mut SwitchCase,
    __last: *const *mut SwitchCase,
    __out_first: *mut *mut SwitchCase,
) -> __in_out_result_23b6 {
    let range = __unwrap_range_f710(__first, __last);
    let result: __in_out_result_23b6 =
        rt::zeroed!(__copy_impl).call_7844(range.first, range.second, __unwrap_iter_9066(__out_first));
    __in_out_result_23b6 {
        __in_: __rewrap_range_baf2(__first, result.__in_),
        __out_: __rewrap_iter_58c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5174(
    __first: *const *mut TemplateElement,
    __last: *const *mut TemplateElement,
    __out_first: *mut *mut TemplateElement,
) -> __in_out_result_4e10 {
    let range = __unwrap_range_3de8(__first, __last);
    let result: __in_out_result_4e10 =
        rt::zeroed!(__copy_impl).call_0183(range.first, range.second, __unwrap_iter_17bd(__out_first));
    __in_out_result_4e10 {
        __in_: __rewrap_range_d040(__first, result.__in_),
        __out_: __rewrap_iter_660e(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_284d(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __out_first: *mut *mut VariableDeclarator,
) -> __in_out_result_2a7f {
    let range = __unwrap_range_ffba(__first, __last);
    let result: __in_out_result_2a7f =
        rt::zeroed!(__copy_impl).call_ecb3(range.first, range.second, __unwrap_iter_7c52(__out_first));
    __in_out_result_2a7f {
        __in_: __rewrap_range_ca39(__first, result.__in_),
        __out_: __rewrap_iter_6c4d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_eba9(
    __first: *const *mut VariableDeclarator,
    __last: *const *mut VariableDeclarator,
    __out_first: *mut *mut VariableDeclarator,
) -> __in_out_result_bc79 {
    let range = __unwrap_range_78b9(__first, __last);
    let result: __in_out_result_bc79 =
        rt::zeroed!(__copy_impl).call_659f(range.first, range.second, __unwrap_iter_7c52(__out_first));
    __in_out_result_bc79 {
        __in_: __rewrap_range_bb86(__first, result.__in_),
        __out_: __rewrap_iter_6c4d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6ed9(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
    __out_first: *mut string,
) -> __in_out_result_8004 {
    let range = __unwrap_range_7f66(__first, __last);
    let result: __in_out_result_const_string_ptr_string_ptr = rt::zeroed!(__copy_impl).call_const_string_ptr_504a(
        range.first,
        range.second,
        __unwrap_iter_string_ptr_a0a5(__out_first),
    );
    __in_out_result_8004 {
        __in_: __rewrap_range_a436(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_6f15(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_f8b7(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
    __out_first: *mut string,
) -> __in_out_result_eda2 {
    let range = __unwrap_range_5e81(__first, __last);
    let result: __in_out_result_const_string_view_ptr_string_ptr =
        rt::zeroed!(__copy_impl).call_86b3(range.first, range.second, __unwrap_iter_string_ptr_a0a5(__out_first));
    __in_out_result_eda2 {
        __in_: __rewrap_range_34f2(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_6f15(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_c2ba(
    __first: __wrap_iter_JsType_ptr,
    __last: __wrap_iter_JsType_ptr,
    __out_first: *mut JsType,
) -> __in_out_result_5c8e {
    let range = __unwrap_range_84dd(__first, __last);
    let result: __in_out_result_JsType_ptr_JsType_ptr = rt::zeroed!(__copy_impl).call_JsType_JsType_0(
        range.first,
        range.second,
        __unwrap_iter_JsType_ptr_9738(__out_first),
    );
    __in_out_result_5c8e {
        __in_: __rewrap_range_aa23(__first, result.__in_),
        __out_: __rewrap_iter_JsType_ptr_7477(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_a119(
    __first: __wrap_iter_WasmType_ptr,
    __last: __wrap_iter_WasmType_ptr,
    __out_first: *mut WasmType,
) -> __in_out_result_c96b {
    let range = __unwrap_range_22e9(__first, __last);
    let result: __in_out_result_WasmType_ptr_WasmType_ptr = rt::zeroed!(__copy_impl).call_WasmType_WasmType_0(
        range.first,
        range.second,
        __unwrap_iter_WasmType_ptr_d98c(__out_first),
    );
    __in_out_result_c96b {
        __in_: __rewrap_range_a3c6(__first, result.__in_),
        __out_: __rewrap_iter_WasmType_ptr_e9d5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ac35(
    __first: __wrap_iter_Expression_ptr_ptr,
    __last: __wrap_iter_Expression_ptr_ptr,
    __out_first: *mut *mut Expression,
) -> __in_out_result_e960 {
    let range = __unwrap_range_456b(__first, __last);
    let result: __in_out_result_44b9 = rt::zeroed!(__copy_impl).call_Expression_ptr_Expression_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_9888(__out_first),
    );
    __in_out_result_e960 {
        __in_: __rewrap_range_6c11(__first, result.__in_),
        __out_: __rewrap_iter_d245(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_15db(
    __first: __wrap_iter_Node_ptr_ptr,
    __last: __wrap_iter_Node_ptr_ptr,
    __out_first: *mut *mut Node,
) -> __in_out_result_f8e2 {
    let range = __unwrap_range_6393(__first, __last);
    let result: __in_out_result_Node_ptr_ptr_Node_ptr_ptr = rt::zeroed!(__copy_impl)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_8f6a1(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_ed9b(__out_first),
        );
    __in_out_result_f8e2 {
        __in_: __rewrap_range_d833(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_abae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_6cda(
    __first: __wrap_iter_Statement_ptr_ptr,
    __last: __wrap_iter_Statement_ptr_ptr,
    __out_first: *mut *mut Statement,
) -> __in_out_result_3233 {
    let range = __unwrap_range_333e(__first, __last);
    let result: __in_out_result_97b2 = rt::zeroed!(__copy_impl).call_Statement_ptr_Statement_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_baa2(__out_first),
    );
    __in_out_result_3233 {
        __in_: __rewrap_range_bd82(__first, result.__in_),
        __out_: __rewrap_iter_f51c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_8897(
    __first: __wrap_iter_const_Statement_ptr_ptr,
    __last: __wrap_iter_const_Statement_ptr_ptr,
    __out_first: *mut *mut Statement,
) -> __in_out_result_80e8 {
    let range = __unwrap_range_e013(__first, __last);
    let result: __in_out_result_e07f =
        rt::zeroed!(__copy_impl).call_b94e(range.first, range.second, __unwrap_iter_baa2(__out_first));
    __in_out_result_80e8 {
        __in_: __rewrap_range_05ff(__first, result.__in_),
        __out_: __rewrap_iter_f51c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_d33a(
    __first: __wrap_iter_SwitchCase_ptr_ptr,
    __last: __wrap_iter_SwitchCase_ptr_ptr,
    __out_first: *mut *mut SwitchCase,
) -> __in_out_result_34ed {
    let range = __unwrap_range_ef93(__first, __last);
    let result: __in_out_result_d36b = rt::zeroed!(__copy_impl).call_SwitchCase_ptr_SwitchCase_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_9066(__out_first),
    );
    __in_out_result_34ed {
        __in_: __rewrap_range_4e69(__first, result.__in_),
        __out_: __rewrap_iter_58c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_ef42(
    __first: __wrap_iter_VariableDeclarator_ptr_ptr,
    __last: __wrap_iter_VariableDeclarator_ptr_ptr,
    __out_first: *mut *mut VariableDeclarator,
) -> __in_out_result_0e41 {
    let range = __unwrap_range_d2be(__first, __last);
    let result: __in_out_result_2a7f =
        rt::zeroed!(__copy_impl).call_ecb3(range.first, range.second, __unwrap_iter_7c52(__out_first));
    __in_out_result_0e41 {
        __in_: __rewrap_range_58c8(__first, result.__in_),
        __out_: __rewrap_iter_6c4d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_40bf(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __out_first: *mut string,
) -> __in_out_result_95f1 {
    let range = __unwrap_range_6b0a(__first, __last);
    let result: __in_out_result_string_ptr_string_ptr = rt::zeroed!(__copy_impl).call_string_ptr_3f00(
        range.first,
        range.second,
        __unwrap_iter_string_ptr_a0a5(__out_first),
    );
    __in_out_result_95f1 {
        __in_: __rewrap_range_0401(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_6f15(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_071a(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __out_first: back_insert_iterator_vector_u32,
) -> __in_out_result_475a {
    let range = __unwrap_range_5390(__first, __last);
    let result: __in_out_result_u32_ptr_bcd9 =
        rt::zeroed!(__copy_impl).call_u32_ptr_u32_ptr_504d(range.first, range.second, __unwrap_iter_273d(__out_first));
    __in_out_result_475a {
        __in_: __rewrap_range_1624(__first, result.__in_),
        __out_: __rewrap_iter_82e2(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_5021(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __out_first: *mut u32,
) -> __in_out_result___wrap_iter_u32_ptr_u32_ptr {
    let range = __unwrap_range_5390(__first, __last);
    let result: __in_out_result_u32_ptr_u32_ptr =
        rt::zeroed!(__copy_impl).call_u32_u32_0(range.first, range.second, __unwrap_iter_u32_ptr_9efb(__out_first));
    __in_out_result___wrap_iter_u32_ptr_u32_ptr {
        __in_: __rewrap_range_1624(__first, result.__in_),
        __out_: __rewrap_iter_u32_ptr_u32_ptr_7e41(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters___copy_impl_215f(
    __first: *mut u32,
    __last: *mut u32,
    __out_first: *mut u32,
) -> __in_out_result_u32_ptr_u32_ptr {
    let range = __unwrap_range_u32_ptr_u32_ptr(__first, __last);
    let result: __in_out_result_u32_ptr_u32_ptr =
        rt::zeroed!(__copy_impl).call_u32_u32_0(range.first, range.second, __unwrap_iter_u32_ptr_9efb(__out_first));
    __in_out_result_u32_ptr_u32_ptr {
        __in_: __rewrap_range_u32_ptr_u32_ptr_u32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_u32_ptr_u32_ptr_7e41(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_71ed(
    __first: *mut JsType,
    __last: *mut JsType,
    __out_first: *mut JsType,
) -> __in_out_result_JsType_ptr_JsType_ptr {
    let range = __unwrap_range_JsType_ptr_JsType_ptr(__first, __last);
    let result: __in_out_result_JsType_ptr_JsType_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_JsType_JsType_0(range.first, range.second, __unwrap_iter_JsType_ptr_9738(__out_first));
    __in_out_result_JsType_ptr_JsType_ptr {
        __in_: __rewrap_range_JsType_ptr_JsType_ptr_JsType_ptr(__first, result.__in_),
        __out_: __rewrap_iter_JsType_ptr_7477(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_aff2(
    __first: *mut Variable,
    __last: *mut Variable,
    __out_first: *mut Variable,
) -> __in_out_result_Variable_ptr_Variable_ptr {
    let range = __unwrap_range_Variable_ptr_Variable_ptr(__first, __last);
    let result: __in_out_result_Variable_ptr_Variable_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Variable_Variable_0(range.first, range.second, __unwrap_iter_Variable_ptr_94a6(__out_first));
    __in_out_result_Variable_ptr_Variable_ptr {
        __in_: __rewrap_range_Variable_ptr_4f63(__first, result.__in_),
        __out_: __rewrap_iter_Variable_ptr_3100(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b0b0(
    __first: *mut WasmType,
    __last: *mut WasmType,
    __out_first: *mut WasmType,
) -> __in_out_result_WasmType_ptr_WasmType_ptr {
    let range = __unwrap_range_WasmType_ptr_WasmType_ptr(__first, __last);
    let result: __in_out_result_WasmType_ptr_WasmType_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_WasmType_WasmType_0(range.first, range.second, __unwrap_iter_WasmType_ptr_d98c(__out_first));
    __in_out_result_WasmType_ptr_WasmType_ptr {
        __in_: __rewrap_range_WasmType_ptr_3bcb(__first, result.__in_),
        __out_: __rewrap_iter_WasmType_ptr_e9d5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3294(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    __out_first: *mut *mut Binding,
) -> __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
    let range = __unwrap_range_Binding_ptr_ptr_Binding_ptr_ptr(__first, __last);
    let result: __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Binding_ptr_Binding_ptr_0(range.first, range.second, __unwrap_iter_Binding_ptr_ptr_471c(__out_first));
    __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
        __in_: __rewrap_range_Binding_ptr_ptr_72f7(__first, result.__in_),
        __out_: __rewrap_iter_Binding_ptr_ptr_44c7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_85f7(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __out_first: *mut *mut Expression,
) -> __in_out_result_44b9 {
    let range = __unwrap_range_aebb(__first, __last);
    let result: __in_out_result_44b9 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Expression_ptr_Expression_ptr_0(range.first, range.second, __unwrap_iter_9888(__out_first));
    __in_out_result_44b9 {
        __in_: __rewrap_range_d772(__first, result.__in_),
        __out_: __rewrap_iter_d245(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1064(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __out_first: *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    let range = __unwrap_range_Node_ptr_ptr_Node_ptr_ptr(__first, __last);
    let result: __in_out_result_Node_ptr_ptr_Node_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_98e33(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_ed9b(__out_first),
        );
    __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
        __in_: __rewrap_range_Node_ptr_ptr_e2d4(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_abae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5f49(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __out_first: *mut *mut Scope,
) -> __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
    let range = __unwrap_range_Scope_ptr_ptr_Scope_ptr_ptr(__first, __last);
    let result: __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Scope_ptr_Scope_ptr_0(range.first, range.second, __unwrap_iter_Scope_ptr_ptr_0fcc(__out_first));
    __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
        __in_: __rewrap_range_Scope_ptr_ptr_d8b5(__first, result.__in_),
        __out_: __rewrap_iter_Scope_ptr_ptr_1199(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5e34(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __out_first: *mut *mut Statement,
) -> __in_out_result_97b2 {
    let range = __unwrap_range_6c2a(__first, __last);
    let result: __in_out_result_97b2 = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_Statement_ptr_Statement_ptr_0(range.first, range.second, __unwrap_iter_baa2(__out_first));
    __in_out_result_97b2 {
        __in_: __rewrap_range_2404(__first, result.__in_),
        __out_: __rewrap_iter_f51c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2049(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __out_first: *mut *mut SwitchCase,
) -> __in_out_result_d36b {
    let range = __unwrap_range_3881(__first, __last);
    let result: __in_out_result_d36b = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .call_SwitchCase_ptr_SwitchCase_ptr_0(range.first, range.second, __unwrap_iter_9066(__out_first));
    __in_out_result_d36b {
        __in_: __rewrap_range_24d7(__first, result.__in_),
        __out_: __rewrap_iter_58c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_db6d(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __out_first: *mut *mut VariableDeclarator,
) -> __in_out_result_2a7f {
    let range = __unwrap_range_ffba(__first, __last);
    let result: __in_out_result_2a7f = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_6298(
        range.first,
        range.second,
        __unwrap_iter_7c52(__out_first),
    );
    __in_out_result_2a7f {
        __in_: __rewrap_range_ca39(__first, result.__in_),
        __out_: __rewrap_iter_6c4d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4566(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __out_first: __wrap_iter_u32_ptr,
) -> __in_out_result_b3f3 {
    let range = __unwrap_range_5390(__first, __last);
    let result: __in_out_result_u32_ptr_u32_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_u32_u32_0(
        range.first,
        range.second,
        __unwrap_iter_7b97(__out_first),
    );
    __in_out_result_b3f3 {
        __in_: __rewrap_range_1624(__first, result.__in_),
        __out_: __rewrap_iter_38a5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e9ed(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __out_first: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    let range = __unwrap_range_string_ptr_ptr_string_ptr_ptr(__first, __last);
    let result: __in_out_result_string_ptr_ptr_string_ptr_ptr = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_0_string_ptr_ptr_string_ptr_ptr_string_ptr_ptr_co_2ebc6(
            range.first,
            range.second,
            __unwrap_iter_string_ptr_ptr_052e(__out_first),
        );
    __in_out_result_string_ptr_ptr_string_ptr_ptr {
        __in_: __rewrap_range_string_ptr_ptr_e81e(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_ptr_35f1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_c0ce(
    __first: *mut *mut vector_ArgSpec,
    __last: *mut *mut vector_ArgSpec,
    __out_first: *mut *mut vector_ArgSpec,
) -> __in_out_result_2dba {
    let range = __unwrap_range_752f(__first, __last);
    let result: __in_out_result_2dba = rt::zeroed!(__move_backward_impl__ClassicAlgPolicy).call_87f4(
        range.first,
        range.second,
        __unwrap_iter_5823(__out_first),
    );
    __in_out_result_2dba {
        __in_: __rewrap_range_da6f(__first, result.__in_),
        __out_: __rewrap_iter_6a78(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_871f(
    __first: *mut *const Variable,
    __last: *mut *const Variable,
    __out_first: *mut *const Variable,
) -> __in_out_result_Variable_ptr_ptr_a1bf {
    let range = __unwrap_range_Variable_ptr_ptr_871b(__first, __last);
    let result: __in_out_result_Variable_ptr_ptr_a1bf = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_552a(
        range.first,
        range.second,
        __unwrap_iter_Variable_ptr_ptr_e3ef(__out_first),
    );
    __in_out_result_Variable_ptr_ptr_a1bf {
        __in_: __rewrap_range_Variable_ptr_ptr_8127(__first, result.__in_),
        __out_: __rewrap_iter_Variable_ptr_ptr_e5eb(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_b85b(
    __first: *mut BuiltinFunction,
    __last: *mut BuiltinFunction,
    __out_first: *mut BuiltinFunction,
) -> __in_out_result_0c44 {
    let range = __unwrap_range_f53a(__first, __last);
    let result: __in_out_result_0c44 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_BuiltinFunction_4a77(
        range.first,
        range.second,
        __unwrap_iter_d88a(__out_first),
    );
    __in_out_result_0c44 {
        __in_: __rewrap_range_c857(__first, result.__in_),
        __out_: __rewrap_iter_002b(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_196e(
    __first: *mut PrivateName,
    __last: *mut PrivateName,
    __out_first: *mut PrivateName,
) -> __in_out_result_PrivateName_ptr_PrivateName_ptr {
    let range = __unwrap_range_PrivateName_ptr_PrivateName_ptr(__first, __last);
    let result: __in_out_result_PrivateName_ptr_PrivateName_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_PrivateName_PrivateName_0(range.first, range.second, __unwrap_iter_PrivateName_ptr_c39b(__out_first));
    __in_out_result_PrivateName_ptr_PrivateName_ptr {
        __in_: __rewrap_range_PrivateName_ptr_359d(__first, result.__in_),
        __out_: __rewrap_iter_PrivateName_ptr_45e8(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4c5d(
    __first: *mut Variable,
    __last: *mut Variable,
    __out_first: *mut Variable,
) -> __in_out_result_Variable_ptr_Variable_ptr {
    let range = __unwrap_range_Variable_ptr_Variable_ptr(__first, __last);
    let result: __in_out_result_Variable_ptr_Variable_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Variable_Variable_0(range.first, range.second, __unwrap_iter_Variable_ptr_94a6(__out_first));
    __in_out_result_Variable_ptr_Variable_ptr {
        __in_: __rewrap_range_Variable_ptr_4f63(__first, result.__in_),
        __out_: __rewrap_iter_Variable_ptr_3100(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_6978(
    __first: *mut *mut Binding,
    __last: *mut *mut Binding,
    __out_first: *mut *mut Binding,
) -> __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
    let range = __unwrap_range_Binding_ptr_ptr_Binding_ptr_ptr(__first, __last);
    let result: __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Binding_ptr_Binding_ptr_0(range.first, range.second, __unwrap_iter_Binding_ptr_ptr_471c(__out_first));
    __in_out_result_Binding_ptr_ptr_Binding_ptr_ptr {
        __in_: __rewrap_range_Binding_ptr_ptr_72f7(__first, result.__in_),
        __out_: __rewrap_iter_Binding_ptr_ptr_44c7(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1017(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __out_first: *mut *mut Expression,
) -> __in_out_result_44b9 {
    let range = __unwrap_range_aebb(__first, __last);
    let result: __in_out_result_44b9 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Expression_ptr_Expression_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_9888(__out_first),
    );
    __in_out_result_44b9 {
        __in_: __rewrap_range_d772(__first, result.__in_),
        __out_: __rewrap_iter_d245(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_5874(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __out_first: *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    let range = __unwrap_range_Node_ptr_ptr_Node_ptr_ptr(__first, __last);
    let result: __in_out_result_Node_ptr_ptr_Node_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_10_dc3a3(
            range.first,
            range.second,
            __unwrap_iter_Node_ptr_ptr_ed9b(__out_first),
        );
    __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
        __in_: __rewrap_range_Node_ptr_ptr_e2d4(__first, result.__in_),
        __out_: __rewrap_iter_Node_ptr_ptr_abae(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_e83e(
    __first: *mut *mut Scope,
    __last: *mut *mut Scope,
    __out_first: *mut *mut Scope,
) -> __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
    let range = __unwrap_range_Scope_ptr_ptr_Scope_ptr_ptr(__first, __last);
    let result: __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .call_Scope_ptr_Scope_ptr_0(range.first, range.second, __unwrap_iter_Scope_ptr_ptr_0fcc(__out_first));
    __in_out_result_Scope_ptr_ptr_Scope_ptr_ptr {
        __in_: __rewrap_range_Scope_ptr_ptr_d8b5(__first, result.__in_),
        __out_: __rewrap_iter_Scope_ptr_ptr_1199(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f8ba(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __out_first: *mut *mut Statement,
) -> __in_out_result_97b2 {
    let range = __unwrap_range_6c2a(__first, __last);
    let result: __in_out_result_97b2 = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_Statement_ptr_Statement_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_baa2(__out_first),
    );
    __in_out_result_97b2 {
        __in_: __rewrap_range_2404(__first, result.__in_),
        __out_: __rewrap_iter_f51c(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_2878(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __out_first: *mut *mut SwitchCase,
) -> __in_out_result_d36b {
    let range = __unwrap_range_3881(__first, __last);
    let result: __in_out_result_d36b = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_SwitchCase_ptr_SwitchCase_ptr_0(
        range.first,
        range.second,
        __unwrap_iter_9066(__out_first),
    );
    __in_out_result_d36b {
        __in_: __rewrap_range_24d7(__first, result.__in_),
        __out_: __rewrap_iter_58c3(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_8a0a(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __out_first: *mut *mut VariableDeclarator,
) -> __in_out_result_2a7f {
    let range = __unwrap_range_ffba(__first, __last);
    let result: __in_out_result_2a7f = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_8a5c(
        range.first,
        range.second,
        __unwrap_iter_7c52(__out_first),
    );
    __in_out_result_2a7f {
        __in_: __rewrap_range_ca39(__first, result.__in_),
        __out_: __rewrap_iter_6c4d(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_f6e1(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __out_first: __wrap_iter_u32_ptr,
) -> __in_out_result_b3f3 {
    let range = __unwrap_range_5390(__first, __last);
    let result: __in_out_result_u32_ptr_u32_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_u32_u32_0(
        range.first,
        range.second,
        __unwrap_iter_7b97(__out_first),
    );
    __in_out_result_b3f3 {
        __in_: __rewrap_range_1624(__first, result.__in_),
        __out_: __rewrap_iter_38a5(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_3beb(
    __first: *mut pair_Slot_Statement_ptr,
    __last: *mut pair_Slot_Statement_ptr,
    __out_first: __wrap_iter_pair_Slot_Statement_ptr_ptr,
) -> __in_out_result_6831 {
    let range = __unwrap_range_b811(__first, __last);
    let result: __in_out_result_2ffd = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_4f1f(
        range.first,
        range.second,
        __unwrap_iter_6a8b(__out_first),
    );
    __in_out_result_6831 {
        __in_: __rewrap_range_5f5e(__first, result.__in_),
        __out_: __rewrap_iter_57cc(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_bb05(
    __first: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __last: reverse_iterator_pair_Slot_Statement_ptr_ptr,
    __out_first: reverse_iterator_5dc6,
) -> __in_out_result_deae {
    let range = __unwrap_range_4417(__first, __last);
    let result: __in_out_result_deae = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_b49c(
        range.first,
        range.second,
        __unwrap_iter_6c1b(__out_first),
    );
    __in_out_result_deae {
        __in_: __rewrap_range_97c9(__first, result.__in_),
        __out_: __rewrap_iter_2c55(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_1eb4(
    __first: reverse_iterator_u32_ptr,
    __last: reverse_iterator_u32_ptr,
    __out_first: reverse_iterator___wrap_iter_u32_ptr,
) -> __in_out_result_91fa {
    let range = __unwrap_range_82f8(__first, __last);
    let result: __in_out_result_91fa = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_80b7(
        range.first,
        range.second,
        __unwrap_iter_ff77(__out_first),
    );
    __in_out_result_91fa {
        __in_: __rewrap_range_1c70(__first, result.__in_),
        __out_: __rewrap_iter_01db(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_55ab(
    __first: *mut *mut string,
    __last: *mut *mut string,
    __out_first: *mut *mut string,
) -> __in_out_result_string_ptr_ptr_string_ptr_ptr {
    let range = __unwrap_range_string_ptr_ptr_string_ptr_ptr(__first, __last);
    let result: __in_out_result_string_ptr_ptr_string_ptr_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy)
        .__Cr_call_string_ptr_string_ptr_0_string_ptr_ptr_string_ptr_ptr_string_ptr_ptr_co_e86f5(
            range.first,
            range.second,
            __unwrap_iter_string_ptr_ptr_052e(__out_first),
        );
    __in_out_result_string_ptr_ptr_string_ptr_ptr {
        __in_: __rewrap_range_string_ptr_ptr_e81e(__first, result.__in_),
        __out_: __rewrap_iter_string_ptr_ptr_35f1(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_4e97(
    __first: *mut *mut vector_ArgSpec,
    __last: *mut *mut vector_ArgSpec,
    __out_first: *mut *mut vector_ArgSpec,
) -> __in_out_result_2dba {
    let range = __unwrap_range_752f(__first, __last);
    let result: __in_out_result_2dba = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_7ee3(
        range.first,
        range.second,
        __unwrap_iter_5823(__out_first),
    );
    __in_out_result_2dba {
        __in_: __rewrap_range_da6f(__first, result.__in_),
        __out_: __rewrap_iter_6a78(__out_first, result.__out_),
    }
}

#[inline]
pub unsafe fn __copy_move_unwrap_iters_67c1(
    __first: *mut u32,
    __last: *mut u32,
    __out_first: __wrap_iter_u32_ptr,
) -> __in_out_result_u32_ptr___wrap_iter_u32_ptr {
    let range = __unwrap_range_u32_ptr_u32_ptr(__first, __last);
    let result: __in_out_result_u32_ptr_u32_ptr = rt::zeroed!(__move_impl__ClassicAlgPolicy).call_u32_u32_0(
        range.first,
        range.second,
        __unwrap_iter_7b97(__out_first),
    );
    __in_out_result_u32_ptr___wrap_iter_u32_ptr {
        __in_: __rewrap_range_u32_ptr_u32_ptr_u32_ptr(__first, result.__in_),
        __out_: __rewrap_iter_38a5(__out_first, result.__out_),
    }
}
