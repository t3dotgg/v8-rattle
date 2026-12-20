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

use crate::lib::__functional::operations::{__Cr_equal_to_ba65a, not_equal_to};
use crate::lib::__type_traits::invoke::__invoke_void_return_wrapper_void_1;
use crate::lib::string::basic_string;
use crate::lib::variant::{__alt, __alt_1_string, __convert_to_bool, __variant___value_visitor};
use crate::test_::fuzzer::inspector_fuzzer::{
    FuzzInspector_Lambda, UtilsExtension_CancelPauseOnNextStatement_Lambda, UtilsExtension_ConnectSession_Lambda,
    UtilsExtension_CreateContextGroup_Lambda, UtilsExtension_DisconnectSession_Lambda,
    UtilsExtension_ResetContextGroup_Lambda, UtilsExtension_SchedulePauseOnNextStatement_Lambda,
};
use crate::test_::fuzzer::wasm::deopt::op_shl_Lambda;
use crate::test_::inspector::isolate_data::InspectorIsolateData;

#[inline]
pub unsafe fn __invoke_Lambda_ref_013d(
    __args: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_SchedulePauseOnNextStatement_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ca18(
    __args: *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_CancelPauseOnNextStatement_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_a822(
    __args: *mut UtilsExtension_CreateContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_CreateContextGroup_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_2bbc(
    __args: *mut UtilsExtension_ResetContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_ResetContextGroup_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1b4c(
    __args: *mut UtilsExtension_ConnectSession_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_ConnectSession_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_32bf(
    __args: *mut UtilsExtension_DisconnectSession_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_DisconnectSession_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_c995(__args: *mut FuzzInspector_Lambda, __args_2: *mut InspectorIsolateData) {
    FuzzInspector_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_i32_ref(__args: *mut op_shl_Lambda, __args_2: i32) {
    op_shl_Lambda::call_i32_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_string_ref(__args: *mut op_shl_Lambda, __args_2: *const basic_string<i8>) {
    op_shl_Lambda::call_string_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_0dbf(__args: __convert_to_bool<__Cr_equal_to_ba65a>, __args_2: i32, __args_3: i32) -> bool {
    __args.__Cr_call_i32_ref_i32_ref_i32_ref_i32_ref_const_1453_ab119(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_3c38(
    __args: __convert_to_bool<__Cr_equal_to_ba65a>,
    __args_2: *const basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> bool {
    __args.__Cr_call_string_ref_string_ref_string_ref_string_ref_const_1453_c8b2b(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_04ea(__args: __convert_to_bool<not_equal_to>, __args_2: i32, __args_3: i32) -> bool {
    __args.__Cr_call_i32_ref_i32_ref_i32_ref_i32_ref_const_1453_b8480(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_0e16(
    __args: __convert_to_bool<not_equal_to>,
    __args_2: *const basic_string<i8>,
    __args_3: *const basic_string<i8>,
) -> bool {
    __args.__Cr_call_string_ref_string_ref_string_ref_string_ref_const_1453_0ef40(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_8ef2(
    __args: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
    __args_2: __alt<0, i32>,
    __args_3: __alt<0, i32>,
) -> bool {
    __variant___value_visitor::<__convert_to_bool<__Cr_equal_to_ba65a>>::__visitation_call___alt_0_i32_ref___alt_0_i32_ref___alt_0_i32_ref___alt_0_i32_ref_const_634_766e7(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_35f8(
    __args: *mut __variant___value_visitor<__convert_to_bool<__Cr_equal_to_ba65a>>,
    __args_2: *const __alt_1_string,
    __args_3: *const __alt_1_string,
) -> bool {
    __variant___value_visitor::<__convert_to_bool<__Cr_equal_to_ba65a>>::call_bc80(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_8514(
    __args: *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
    __args_2: __alt<0, i32>,
    __args_3: __alt<0, i32>,
) -> bool {
    __variant___value_visitor::<__convert_to_bool<not_equal_to>>::__visitation_call___alt_0_i32_ref___alt_0_i32_ref___alt_0_i32_ref___alt_0_i32_ref_const_634_5cb86(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_1666(
    __args: *mut __variant___value_visitor<__convert_to_bool<not_equal_to>>,
    __args_2: *const __alt_1_string,
    __args_3: *const __alt_1_string,
) -> bool {
    __variant___value_visitor::<__convert_to_bool<not_equal_to>>::call_4fa4(__args, __args_2, __args_3)
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_4c3a(
        __args: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_013d(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ea4b(
        __args: *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_ca18(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_4ce2(
        __args: *mut UtilsExtension_CreateContextGroup_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_a822(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_5b0c(
        __args: *mut UtilsExtension_ResetContextGroup_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_2bbc(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_7b2e(
        __args: *mut UtilsExtension_ConnectSession_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_1b4c(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_348c(
        __args: *mut UtilsExtension_DisconnectSession_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_32bf(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_267b(__args: *mut FuzzInspector_Lambda, __args_2: *mut InspectorIsolateData) {
        __invoke_Lambda_ref_c995(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_92b2(
    __args: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4c3a(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_77bf(
    __args: *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_ea4b(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_7c48(
    __args: *mut UtilsExtension_CreateContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_4ce2(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_91a3(
    __args: *mut UtilsExtension_ResetContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_5b0c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c9b8(
    __args: *mut UtilsExtension_ConnectSession_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_7b2e(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_e2ce(
    __args: *mut UtilsExtension_DisconnectSession_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_348c(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_b86d(__args: *mut FuzzInspector_Lambda, __args_2: *mut InspectorIsolateData) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_267b(__args, __args_2);
}
