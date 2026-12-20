// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__functional/invoke.h

use crate::lib::__format::format_arg::basic_format_arg_format_context_handle;
use crate::lib::__format::format_functions::__handle_replacement_field_c8a5_Lambda;
use crate::lib::__format::parser_std_format_spec::__substitute_arg_id_format_context_Lambda;
use crate::lib::__variant::monostate::monostate;
use crate::lib::string_view::string_view;
use crate::test_::shared::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_bool_ref_Lambda_ref_bool_ref_88_048e8,
    __Cr___invoke_Lambda_bool_ref_Lambda_ref_bool_ref_88_4cb8d,
    __Cr___invoke_Lambda_f32_ref_Lambda_ref_f32_ref_88_078f8, __Cr___invoke_Lambda_f32_ref_Lambda_ref_f32_ref_88_f0bf6,
    __Cr___invoke_Lambda_f64_ref_Lambda_ref_f64_ref_88_4b587, __Cr___invoke_Lambda_f64_ref_Lambda_ref_f64_ref_88_810d4,
    __Cr___invoke_Lambda_handle_Lambda_ref_handle_ref_88_d5a91,
    __Cr___invoke_Lambda_handle_Lambda_ref_handle_ref_88_ed062,
    __Cr___invoke_Lambda_i128_ref_Lambda_ref_i128_ref_88_35ea6,
    __Cr___invoke_Lambda_i128_ref_Lambda_ref_i128_ref_88_c64cd,
    __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_0f2eb, __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_1b8ea,
    __Cr___invoke_Lambda_i64_ref_Lambda_ref_i64_ref_88_82bc1, __Cr___invoke_Lambda_i64_ref_Lambda_ref_i64_ref_88_e5d0d,
    __Cr___invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_2d535,
    __Cr___invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_e1096,
    __Cr___invoke_Lambda_i8_ref_Lambda_ref_i8_ref_88_5b2fc, __Cr___invoke_Lambda_i8_ref_Lambda_ref_i8_ref_88_e793c,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_26488,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_e93dd,
    __Cr___invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_88_4e6c4,
    __Cr___invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_88_c0e51,
    __Cr___invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_88_15887,
    __Cr___invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_88_580e6,
    __Cr___invoke_Lambda_u128_ref_Lambda_ref_u128_ref_88_3e497,
    __Cr___invoke_Lambda_u128_ref_Lambda_ref_u128_ref_88_b4043,
    __Cr___invoke_Lambda_u32_ref_Lambda_ref_u32_ref_88_8b6f8, __Cr___invoke_Lambda_u32_ref_Lambda_ref_u32_ref_88_c0b35,
    __Cr___invoke_Lambda_u64_ref_Lambda_ref_u64_ref_88_85122, __Cr___invoke_Lambda_u64_ref_Lambda_ref_u64_ref_88_9979a,
    __Cr___invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_88_7d44e,
    __Cr___invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_88_dd623,
};

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i128_ref_Lambda_ref_i128_ref_28_3d5b8(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: i128,
) {
    __Cr___invoke_Lambda_i128_ref_Lambda_ref_i128_ref_88_c64cd(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_bool_ref_Lambda_ref_bool_ref_28_b2e24(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: bool,
) {
    __Cr___invoke_Lambda_bool_ref_Lambda_ref_bool_ref_88_048e8(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i8_ref_Lambda_ref_i8_ref_28_fa3ba(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: i8,
) {
    __Cr___invoke_Lambda_i8_ref_Lambda_ref_i8_ref_88_5b2fc(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_28_58a8c(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: *const i8,
) {
    __Cr___invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_2d535(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_28_facc5(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: *const rt::c_void,
) {
    __Cr___invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_88_7d44e(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_f64_ref_Lambda_ref_f64_ref_28_94c1c(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: f64,
) {
    __Cr___invoke_Lambda_f64_ref_Lambda_ref_f64_ref_88_810d4(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_f32_ref_Lambda_ref_f32_ref_28_00198(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: f32,
) {
    __Cr___invoke_Lambda_f32_ref_Lambda_ref_f32_ref_88_078f8(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i32_ref_Lambda_ref_i32_ref_28_92c37(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: i32,
) {
    __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_0f2eb(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_28_b9023(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: *mut rt::f80,
) {
    __Cr___invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_88_c0e51(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i64_ref_Lambda_ref_i64_ref_28_c6d05(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: i64,
) {
    __Cr___invoke_Lambda_i64_ref_Lambda_ref_i64_ref_88_82bc1(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_handle_Lambda_ref_handle_ref_28_af465(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: basic_format_arg_format_context_handle,
) {
    __Cr___invoke_Lambda_handle_Lambda_ref_handle_ref_88_ed062(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_28_f5870(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: monostate,
) {
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_26488(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_28_92e6b(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: string_view,
) {
    __Cr___invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_88_15887(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_u128_ref_Lambda_ref_u128_ref_28_da147(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: u128,
) {
    __Cr___invoke_Lambda_u128_ref_Lambda_ref_u128_ref_88_b4043(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_u32_ref_Lambda_ref_u32_ref_28_94a6f(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: u32,
) {
    __Cr___invoke_Lambda_u32_ref_Lambda_ref_u32_ref_88_c0b35(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_u64_ref_Lambda_ref_u64_ref_28_d2a9c(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: u64,
) {
    __Cr___invoke_Lambda_u64_ref_Lambda_ref_u64_ref_88_9979a(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i128_ref_Lambda_ref_i128_ref_28_508c2(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: i128,
) -> u32 {
    __Cr___invoke_Lambda_i128_ref_Lambda_ref_i128_ref_88_35ea6(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_bool_ref_Lambda_ref_bool_ref_28_7a018(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: bool,
) -> u32 {
    __Cr___invoke_Lambda_bool_ref_Lambda_ref_bool_ref_88_4cb8d(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i8_ref_Lambda_ref_i8_ref_28_e1f87(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: i8,
) -> u32 {
    __Cr___invoke_Lambda_i8_ref_Lambda_ref_i8_ref_88_e793c(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_28_7f8c9(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: *const i8,
) -> u32 {
    __Cr___invoke_Lambda_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_e1096(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_28_78c05(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: *const rt::c_void,
) -> u32 {
    __Cr___invoke_Lambda_void_ptr_ref_Lambda_ref_void_ptr_ref_88_dd623(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_f64_ref_Lambda_ref_f64_ref_28_323c9(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: f64,
) -> u32 {
    __Cr___invoke_Lambda_f64_ref_Lambda_ref_f64_ref_88_4b587(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_f32_ref_Lambda_ref_f32_ref_28_d244f(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: f32,
) -> u32 {
    __Cr___invoke_Lambda_f32_ref_Lambda_ref_f32_ref_88_f0bf6(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i32_ref_Lambda_ref_i32_ref_28_e2cc9(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: i32,
) -> u32 {
    __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_1b8ea(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_28_19503(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: *mut rt::f80,
) -> u32 {
    __Cr___invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_88_4e6c4(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_i64_ref_Lambda_ref_i64_ref_28_ffd4e(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: i64,
) -> u32 {
    __Cr___invoke_Lambda_i64_ref_Lambda_ref_i64_ref_88_e5d0d(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_handle_Lambda_ref_handle_ref_28_f913d(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: basic_format_arg_format_context_handle,
) -> u32 {
    __Cr___invoke_Lambda_handle_Lambda_ref_handle_ref_88_d5a91(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_28_a2ba5(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: monostate,
) -> u32 {
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_e93dd(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_28_ffc95(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: string_view,
) -> u32 {
    __Cr___invoke_Lambda_string_view_ref_Lambda_ref_string_view_ref_88_580e6(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_u128_ref_Lambda_ref_u128_ref_28_4ee4d(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: u128,
) -> u32 {
    __Cr___invoke_Lambda_u128_ref_Lambda_ref_u128_ref_88_3e497(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_u32_ref_Lambda_ref_u32_ref_28_2a255(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: u32,
) -> u32 {
    __Cr___invoke_Lambda_u32_ref_Lambda_ref_u32_ref_88_8b6f8(__f, __args)
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_u64_ref_Lambda_ref_u64_ref_28_e942d(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: u64,
) -> u32 {
    __Cr___invoke_Lambda_u64_ref_Lambda_ref_u64_ref_88_85122(__f, __args)
}
