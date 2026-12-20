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

use crate::lib::__algorithm::find::__find_generic_const_string_ptr_6678_Lambda;
use crate::lib::__type_traits::invoke::__invoke_void_return_wrapper_void_1;
use crate::lib::string::basic_string;
use crate::test_::inspector::inspector_test::{
    InspectorTestMain_Lambda, UtilsExtension_CancelPauseOnNextStatement_Lambda,
    UtilsExtension_ConnectSession_Lambda_506, UtilsExtension_CreateContextGroup_Lambda,
    UtilsExtension_CreateContext_Lambda, UtilsExtension_DisconnectSession_Lambda,
    UtilsExtension_ResetContextGroup_Lambda, UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    UtilsExtension_SetAdditionalConsoleApi_Lambda, UtilsExtension_Stop_Lambda, UtilsExtension_WaitForDebugger_Lambda,
};
use crate::test_::inspector::isolate_data::InspectorIsolateData;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::TestProperty;
use crate::third_party::googletest::src::googletest::src::gtest::{IsGlobPattern_Lambda, UnitTestFilter_MatchesName_Lambda};
use crate::third_party::googletest::src::googletest::src::gtest_internal::TestPropertyKeyIs;

#[inline]
pub unsafe fn __invoke_Lambda_ref_1f29(__args: *mut InspectorTestMain_Lambda, __args_2: *mut InspectorIsolateData) {
    InspectorTestMain_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_eed3(
    __args: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_SchedulePauseOnNextStatement_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3643(
    __args: *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_CancelPauseOnNextStatement_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_f9fc(__args: *mut UtilsExtension_Stop_Lambda, __args_2: *mut InspectorIsolateData) {
    UtilsExtension_Stop_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3c89(
    __args: *mut UtilsExtension_SetAdditionalConsoleApi_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_SetAdditionalConsoleApi_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_5385(
    __args: *mut UtilsExtension_CreateContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_CreateContextGroup_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_9351(
    __args: *mut UtilsExtension_CreateContext_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_CreateContext_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_8b2d(
    __args: *mut UtilsExtension_ResetContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_ResetContextGroup_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_d2ea(
    __args: *mut UtilsExtension_ConnectSession_Lambda_506,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_ConnectSession_Lambda_506::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_dc50(
    __args: *mut UtilsExtension_DisconnectSession_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_DisconnectSession_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ca8e(
    __args: *mut UtilsExtension_WaitForDebugger_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_WaitForDebugger_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i8_ref(__args: *mut IsGlobPattern_Lambda, __args_2: i8) -> bool {
    IsGlobPattern_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_53507(
    __args: *mut UnitTestFilter_MatchesName_Lambda,
    __args_2: *const basic_string<i8>,
) -> bool {
    UnitTestFilter_MatchesName_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_17a74(
    __args: *mut __find_generic_const_string_ptr_6678_Lambda,
    __args_2: *const basic_string<i8>,
) -> bool {
    __find_generic_const_string_ptr_6678_Lambda::__Cr_call_string_ref_string_ref_const_55_5e54d(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_c433(__args: *mut TestPropertyKeyIs, __args_2: *mut TestProperty) -> bool {
    TestPropertyKeyIs::call(__args, __args_2)
}

impl __invoke_void_return_wrapper_void_1 {
    #[inline]
    pub unsafe fn __call_Lambda_ref_9017(__args: *mut InspectorTestMain_Lambda, __args_2: *mut InspectorIsolateData) {
        __invoke_Lambda_ref_1f29(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_e5b1(
        __args: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_eed3(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_a30d(
        __args: *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_3643(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_9d85(__args: *mut UtilsExtension_Stop_Lambda, __args_2: *mut InspectorIsolateData) {
        __invoke_Lambda_ref_f9fc(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_0fc8(
        __args: *mut UtilsExtension_SetAdditionalConsoleApi_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_3c89(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b015(
        __args: *mut UtilsExtension_CreateContextGroup_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_5385(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_03f6(
        __args: *mut UtilsExtension_CreateContext_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_9351(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b4e3(
        __args: *mut UtilsExtension_ResetContextGroup_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_8b2d(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_b9af(
        __args: *mut UtilsExtension_ConnectSession_Lambda_506,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_d2ea(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_ab82(
        __args: *mut UtilsExtension_DisconnectSession_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_dc50(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_676f(
        __args: *mut UtilsExtension_WaitForDebugger_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_ca8e(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5db4(
    __args: *mut InspectorTestMain_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9017(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c800(
    __args: *mut UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_e5b1(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_41ed(
    __args: *mut UtilsExtension_CancelPauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_a30d(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_60c9(
    __args: *mut UtilsExtension_Stop_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9d85(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_517f(
    __args: *mut UtilsExtension_SetAdditionalConsoleApi_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_0fc8(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_d021(
    __args: *mut UtilsExtension_CreateContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b015(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_9cae(
    __args: *mut UtilsExtension_CreateContext_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_03f6(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_f6bd(
    __args: *mut UtilsExtension_ResetContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b4e3(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_4f84(
    __args: *mut UtilsExtension_ConnectSession_Lambda_506,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_b9af(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_6337(
    __args: *mut UtilsExtension_DisconnectSession_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_ab82(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_13f1(
    __args: *mut UtilsExtension_WaitForDebugger_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_676f(__args, __args_2);
}
