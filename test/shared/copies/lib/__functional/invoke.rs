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
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__variant::monostate::monostate;
use crate::lib::string_view::basic_string_view;
use crate::test_::shared::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_0f2eb, __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_1b8ea,
    __Cr___invoke_Lambda_i64_ref_Lambda_ref_i64_ref_88_82bc1, __Cr___invoke_Lambda_i64_ref_Lambda_ref_i64_ref_88_e5d0d,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_26488,
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_e93dd,
    __Cr___invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_88_4e6c4,
    __Cr___invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_88_c0e51,
    __Cr___invoke_Lambda_u32_ref_Lambda_ref_u32_ref_88_8b6f8, __Cr___invoke_Lambda_u32_ref_Lambda_ref_u32_ref_88_c0b35,
    __Cr___invoke_Lambda_u64_ref_Lambda_ref_u64_ref_88_85122, __Cr___invoke_Lambda_u64_ref_Lambda_ref_u64_ref_88_9979a,
    __invoke_Lambda_bool_ref, __invoke_Lambda_f32_ref, __invoke_Lambda_f64_ref, __invoke_Lambda_handle,
    __invoke_Lambda_i128_ref, __invoke_Lambda_i8_ptr_ref, __invoke_Lambda_i8_ref, __invoke_Lambda_string_view_ref,
    __invoke_Lambda_u128_ref, __invoke_Lambda_void_ptr_ref,
};

#[inline]
pub unsafe fn invoke_Lambda_i128_ref(__f: *mut __handle_replacement_field_c8a5_Lambda, __args: i128) {
    __invoke_Lambda_i128_ref(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_bool_ref(__f: *mut __handle_replacement_field_c8a5_Lambda, __args: bool) {
    __invoke_Lambda_bool_ref(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_i8_ref(__f: *mut __handle_replacement_field_c8a5_Lambda, __args: i8) {
    __invoke_Lambda_i8_ref(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_i8_ptr_ref(__f: *mut __handle_replacement_field_c8a5_Lambda, __args: *const i8) {
    __invoke_Lambda_i8_ptr_ref(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_void_ptr_ref(__f: *mut __handle_replacement_field_c8a5_Lambda, __args: *const rt::c_void) {
    __invoke_Lambda_void_ptr_ref(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_f64_ref(__f: *mut __handle_replacement_field_c8a5_Lambda, __args: f64) {
    __invoke_Lambda_f64_ref(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_f32_ref(__f: *mut __handle_replacement_field_c8a5_Lambda, __args: f32) {
    __invoke_Lambda_f32_ref(__f, __args);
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
pub unsafe fn invoke_Lambda_handle(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: basic_format_arg_format_context_handle,
) {
    __invoke_Lambda_handle(__f, __args);
}

#[inline]
pub unsafe fn __Cr_invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_28_f5870(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: monostate,
) {
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_26488(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_string_view_ref(
    __f: *mut __handle_replacement_field_c8a5_Lambda,
    __args: basic_string_view<i8, char_traits_i8>,
) {
    __invoke_Lambda_string_view_ref(__f, __args);
}

#[inline]
pub unsafe fn invoke_Lambda_u128_ref(__f: *mut __handle_replacement_field_c8a5_Lambda, __args: u128) {
    __invoke_Lambda_u128_ref(__f, __args);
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
pub unsafe fn __Cr_invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_28_a2ba5(
    __f: *mut __substitute_arg_id_format_context_Lambda,
    __args: monostate,
) -> u32 {
    __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_e93dd(__f, __args)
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
