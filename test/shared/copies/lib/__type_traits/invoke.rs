// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::__format::format_arg::basic_format_arg_format_context_handle;
use crate::lib::__format::format_functions::__handle_replacement_field_c8a5_Lambda;
use crate::lib::__format::parser_std_format_spec::__substitute_arg_id_format_context_Lambda;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::invoke::{__invoke_void_return_wrapper, __invoke_void_return_wrapper_void_1};
use crate::lib::__variant::monostate::monostate;
use crate::lib::string_view::basic_string_view;
use crate::src::builtins::builtins::Builtin;
use crate::src::compiler::linkage::CallDescriptor;
use crate::src::handles::handles::Handle;
use crate::src::objects::code::Code;
use crate::src::zone::zone::Zone;
use crate::test_::common::code_assembler_tester::{
    CodeAssemblerTester_ctor_Lambda_28, CodeAssemblerTester_ctor_Lambda_29, CodeAssemblerTester_ctor_Lambda_50,
    CodeAssemblerTester_ctor_Lambda_51,
};

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_88_88586(
    __args: *mut CodeAssemblerTester_ctor_Lambda_28,
    __args_2: Builtin,
    __args_3: Handle<Code>,
) {
    CodeAssemblerTester_ctor_Lambda_28::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_ab4f3(
    __args: *mut CodeAssemblerTester_ctor_Lambda_29,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    CodeAssemblerTester_ctor_Lambda_29::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_88_620f2(
    __args: *mut CodeAssemblerTester_ctor_Lambda_50,
    __args_2: Builtin,
    __args_3: Handle<Code>,
) {
    CodeAssemblerTester_ctor_Lambda_50::call(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_e207a(
    __args: *mut CodeAssemblerTester_ctor_Lambda_51,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    CodeAssemblerTester_ctor_Lambda_51::call(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_i128_ref(__args: *mut __handle_replacement_field_c8a5_Lambda, __args_2: i128) {
    __handle_replacement_field_c8a5_Lambda::call_i128(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_bool_ref(__args: *mut __handle_replacement_field_c8a5_Lambda, __args_2: bool) {
    __handle_replacement_field_c8a5_Lambda::call_bool(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_i8_ref(__args: *mut __handle_replacement_field_c8a5_Lambda, __args_2: i8) {
    __handle_replacement_field_c8a5_Lambda::call_i8(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_i8_ptr_ref(__args: *mut __handle_replacement_field_c8a5_Lambda, __args_2: *const i8) {
    __handle_replacement_field_c8a5_Lambda::call_const_i8_ptr(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_void_ptr_ref(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: *const rt::c_void,
) {
    __handle_replacement_field_c8a5_Lambda::call_const_void_ptr(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_f64_ref(__args: *mut __handle_replacement_field_c8a5_Lambda, __args_2: f64) {
    __handle_replacement_field_c8a5_Lambda::call_f64(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_f32_ref(__args: *mut __handle_replacement_field_c8a5_Lambda, __args_2: f32) {
    __handle_replacement_field_c8a5_Lambda::call_f32(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_0f2eb(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: i32,
) {
    __handle_replacement_field_c8a5_Lambda::call_i32(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_88_c0e51(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: *mut rt::f80,
) {
    __handle_replacement_field_c8a5_Lambda::call_rtf80(__args, *__args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i64_ref_Lambda_ref_i64_ref_88_82bc1(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: i64,
) {
    __handle_replacement_field_c8a5_Lambda::call_i64(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_handle(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: basic_format_arg_format_context_handle,
) {
    __handle_replacement_field_c8a5_Lambda::call_handle(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_26488(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: monostate,
) {
    __handle_replacement_field_c8a5_Lambda::call_monostate(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_string_view_ref(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: basic_string_view<i8, char_traits_i8>,
) {
    __handle_replacement_field_c8a5_Lambda::call_string_view(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_u128_ref(__args: *mut __handle_replacement_field_c8a5_Lambda, __args_2: u128) {
    __handle_replacement_field_c8a5_Lambda::call_u128(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_u32_ref_Lambda_ref_u32_ref_88_c0b35(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: u32,
) {
    __handle_replacement_field_c8a5_Lambda::call_u32(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_u64_ref_Lambda_ref_u64_ref_88_9979a(
    __args: *mut __handle_replacement_field_c8a5_Lambda,
    __args_2: u64,
) {
    __handle_replacement_field_c8a5_Lambda::call_u64(__args, __args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i32_ref_Lambda_ref_i32_ref_88_1b8ea(
    __args: *mut __substitute_arg_id_format_context_Lambda,
    __args_2: i32,
) -> u32 {
    __substitute_arg_id_format_context_Lambda::call_i32(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_rtf80_ref_Lambda_ref_rtf80_ref_88_4e6c4(
    __args: *mut __substitute_arg_id_format_context_Lambda,
    __args_2: *mut rt::f80,
) -> u32 {
    __substitute_arg_id_format_context_Lambda::call::<rt::f80>(__args, *__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_i64_ref_Lambda_ref_i64_ref_88_e5d0d(
    __args: *mut __substitute_arg_id_format_context_Lambda,
    __args_2: i64,
) -> u32 {
    __substitute_arg_id_format_context_Lambda::call_i64(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_monostate_ref_Lambda_ref_monostate_ref_88_e93dd(
    __args: *mut __substitute_arg_id_format_context_Lambda,
    __args_2: monostate,
) -> u32 {
    __substitute_arg_id_format_context_Lambda::call_monostate(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_u32_ref_Lambda_ref_u32_ref_88_8b6f8(
    __args: *mut __substitute_arg_id_format_context_Lambda,
    __args_2: u32,
) -> u32 {
    __substitute_arg_id_format_context_Lambda::call_u32(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_u64_ref_Lambda_ref_u64_ref_88_85122(
    __args: *mut __substitute_arg_id_format_context_Lambda,
    __args_2: u64,
) -> u32 {
    __substitute_arg_id_format_context_Lambda::call_u64(__args, __args_2)
}

impl __invoke_void_return_wrapper<*mut CallDescriptor> {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_f8f20(
        __args: *mut CodeAssemblerTester_ctor_Lambda_29,
        __args_2: *mut Zone,
    ) -> *mut CallDescriptor {
        __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_ab4f3(__args, __args_2)
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_7e1be(
        __args: *mut CodeAssemblerTester_ctor_Lambda_51,
        __args_2: *mut Zone,
    ) -> *mut CallDescriptor {
        __Cr___invoke_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_88_e207a(__args, __args_2)
    }
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_349_4bb3a(
        __args: *mut CodeAssemblerTester_ctor_Lambda_28,
        __args_2: Builtin,
        __args_3: Handle<Code>,
    ) {
        __Cr___invoke_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_88_88586(
            __args, __args_2, __args_3,
        );
    }

    #[inline]
    pub unsafe fn __Cr___call_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_349_605c7(
        __args: *mut CodeAssemblerTester_ctor_Lambda_50,
        __args_2: Builtin,
        __args_3: Handle<Code>,
    ) {
        __Cr___invoke_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_88_620f2(
            __args, __args_2, __args_3,
        );
    }
}

#[inline]
pub unsafe fn __invoke_r_3325(
    __args: *mut CodeAssemblerTester_ctor_Lambda_29,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper::<*mut CallDescriptor>::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_f8f20(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_eb87(
    __args: *mut CodeAssemblerTester_ctor_Lambda_51,
    __args_2: *mut Zone,
) -> *mut CallDescriptor {
    __invoke_void_return_wrapper::<*mut CallDescriptor>::__Cr___call_Lambda_ref_Zone_ptr_Lambda_ref_Zone_ptr_ref_341_7e1be(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_9ccd(
    __args: *mut CodeAssemblerTester_ctor_Lambda_28,
    __args_2: Builtin,
    __args_3: Handle<Code>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_349_4bb3a(__args, __args_2, __args_3);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_825d(
    __args: *mut CodeAssemblerTester_ctor_Lambda_50,
    __args_2: Builtin,
    __args_3: Handle<Code>,
) {
    __invoke_void_return_wrapper_void_1::__Cr___call_Lambda_ref_Builtin_Handle_Code_Lambda_ref_Builtin_ref_Handle_Code_ref_349_605c7(__args, __args_2, __args_3);
}
