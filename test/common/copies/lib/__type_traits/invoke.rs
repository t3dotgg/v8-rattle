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

use crate::include::v8_persistent_handle::Global_Context;
use crate::lib::__functional::identity::__identity;
use crate::lib::__mutex::mutex::mutex;
use crate::lib::__type_traits::invoke::__invoke_void_return_wrapper_void_1;
use crate::lib::string::string;
use crate::lib::variant::{__alt_0_i32, __convert_to_bool_equal_to, __variant___value_visitor___convert_to_bool_equal_to};
use crate::test_::common::copies::lib::__algorithm::find::{
    __find_generic_2fd1_Lambda, __find_generic_const_string_ptr_6678_Lambda,
};
use crate::test_::common::copies::lib::variant::{
    __alt_1_string, __convert_to_bool_not_equal_to, __dtor___traits_i32_string_1___destroy_Lambda,
    __variant___value_visitor___convert_to_bool_not_equal_to,
};
use crate::test_::fuzzer::inspector_fuzzer::{
    FuzzInspector_Lambda, UtilsExtension_CancelPauseOnNextStatement_Lambda, UtilsExtension_ConnectSession_Lambda,
    UtilsExtension_CreateContextGroup_Lambda, UtilsExtension_DisconnectSession_Lambda,
    UtilsExtension_ResetContextGroup_Lambda, UtilsExtension_SchedulePauseOnNextStatement_Lambda,
};
use crate::test_::fuzzer::wasm::deopt::op_shl_Lambda;
use crate::test_::inspector::inspector_test::{
    InspectorTestMain_Lambda, UtilsExtension_ConnectSession_Lambda_506, UtilsExtension_CreateContext_Lambda,
    UtilsExtension_SetAdditionalConsoleApi_Lambda, UtilsExtension_Stop_Lambda, UtilsExtension_WaitForDebugger_Lambda,
};
use crate::test_::inspector::isolate_data::InspectorIsolateData;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Environment, TestEventListener, TestInfo, TestProperty, TestSuite,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    IsGlobPattern_Lambda, TestSuite_Run_Lambda, UnitTestFilter_MatchesName_Lambda,
};
use crate::third_party::googletest::src::googletest::src::gtest_internal::TestPropertyKeyIs;
use crate::third_party::wasm_api::wasm::{Engine, Shared_Module};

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
pub unsafe fn __invoke_Lambda_string_ref(__args: *mut op_shl_Lambda, __args_2: *const string) {
    op_shl_Lambda::call_string_ref(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_1f29(__args: *mut InspectorTestMain_Lambda, __args_2: *mut InspectorIsolateData) {
    InspectorTestMain_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_eed3(
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_3643(
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda::call(__args, __args_2);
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
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda::call(__args, __args_2);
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
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda::call(__args, __args_2);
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
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_ca8e(
    __args: *mut UtilsExtension_WaitForDebugger_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    UtilsExtension_WaitForDebugger_Lambda::call(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_b00c(
    __args: *mut TestSuite_Run_Lambda,
    __args_2: *mut TestInfo,
    __args_3: *mut TestInfo,
) -> bool {
    TestSuite_Run_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_faa2(
    __args: *mut TestSuite_Run_Lambda,
    __args_2: *mut TestInfo,
    __args_3: *mut TestInfo,
) -> bool {
    TestSuite_Run_Lambda::call(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_i8_ref(__args: *mut IsGlobPattern_Lambda, __args_2: i8) -> bool {
    IsGlobPattern_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_53507(
    __args: *mut UnitTestFilter_MatchesName_Lambda,
    __args_2: *const string,
) -> bool {
    UnitTestFilter_MatchesName_Lambda::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_Lambda_ref_string_ref_Lambda_ref_string_ref_88_17a74(
    __args: *mut __find_generic_const_string_ptr_6678_Lambda,
    __args_2: *const string,
) -> bool {
    __find_generic_const_string_ptr_6678_Lambda::call_string_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda_ref_Global_Context_ref(
    __args: *mut __find_generic_2fd1_Lambda,
    __args_2: *mut Global_Context,
) -> bool {
    __find_generic_2fd1_Lambda::call_Global_Context_ref(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_Lambda___alt_1_string_ref(
    __args: *mut __dtor___traits_i32_string_1___destroy_Lambda,
    __args_2: *mut __alt_1_string,
) {
    __dtor___traits_i32_string_1___destroy_Lambda::call___alt_1_string(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_0dbf(__args: __convert_to_bool_equal_to, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32_ref_i32_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_3c38(
    __args: __convert_to_bool_equal_to,
    __args_2: *const string,
    __args_3: *const string,
) -> bool {
    __args.call_string_ref_string_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_04ea(__args: __convert_to_bool_not_equal_to, __args_2: i32, __args_3: i32) -> bool {
    __args.call_i32_ref_i32_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_0e16(
    __args: __convert_to_bool_not_equal_to,
    __args_2: *const string,
    __args_3: *const string,
) -> bool {
    __args.call_string_ref_string_ref(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke___identity_ref_6eed(
    __args: __identity,
    __args_2: *mut *mut Environment,
) -> *mut *mut Environment {
    __args.__Cr_call_Environment_ptr_ref_Environment_ptr_ref_const_29_4567d(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_c662(
    __args: __identity,
    __args_2: *const *mut Environment,
) -> *const *mut Environment {
    __args.__Cr_call_Environment_ptr_ref_Environment_ptr_ref_const_29_ca1a9(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_5184(
    __args: __identity,
    __args_2: *const *mut TestEventListener,
) -> *const *mut TestEventListener {
    __args.call_TestEventListener_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_TestInfo_ptr_ref___identity_ref_TestInfo_ptr_ref_88_5cef0(
    __args: __identity,
    __args_2: *mut *mut TestInfo,
) -> *mut *mut TestInfo {
    __args.__Cr_call_TestInfo_ptr_ref_TestInfo_ptr_ref_const_29_2e272(__args_2)
}

#[inline]
pub unsafe fn __Cr___invoke___identity_ref_TestInfo_ptr_ref___identity_ref_TestInfo_ptr_ref_88_10396(
    __args: __identity,
    __args_2: *const *mut TestInfo,
) -> *const *mut TestInfo {
    __args.__Cr_call_TestInfo_ptr_ref_TestInfo_ptr_ref_const_29_ec9bd(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_TestProperty_ref(
    __args: __identity,
    __args_2: *mut TestProperty,
) -> *mut TestProperty {
    __args.call_TestProperty_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_TestSuite_ptr_ref(
    __args: __identity,
    __args_2: *const *mut TestSuite,
) -> *const *mut TestSuite {
    __args.call_TestSuite_ptr_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke___identity_ref_c13d(__args: __identity, __args_2: *mut Global_Context) -> *mut Global_Context {
    __args.call_Global_Context_ref(__args_2)
}

#[inline]
pub unsafe fn __invoke_8ef2(
    __args: *mut __variant___value_visitor___convert_to_bool_equal_to,
    __args_2: __alt_0_i32,
    __args_3: __alt_0_i32,
) -> bool {
    __variant___value_visitor___convert_to_bool_equal_to::call___alt_0_i32_ref___alt_0_i32_ref(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_35f8(
    __args: *mut __variant___value_visitor___convert_to_bool_equal_to,
    __args_2: *const __alt_1_string,
    __args_3: *const __alt_1_string,
) -> bool {
    __variant___value_visitor___convert_to_bool_equal_to::call_bc80(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_8514(
    __args: *mut __variant___value_visitor___convert_to_bool_not_equal_to,
    __args_2: __alt_0_i32,
    __args_3: __alt_0_i32,
) -> bool {
    __variant___value_visitor___convert_to_bool_not_equal_to::call___alt_0_i32_ref___alt_0_i32_ref(
        __args, __args_2, __args_3,
    )
}

#[inline]
pub unsafe fn __invoke_1666(
    __args: *mut __variant___value_visitor___convert_to_bool_not_equal_to,
    __args_2: *const __alt_1_string,
    __args_3: *const __alt_1_string,
) -> bool {
    __variant___value_visitor___convert_to_bool_not_equal_to::call_4fa4(__args, __args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_c433(__args: *mut TestPropertyKeyIs, __args_2: *mut TestProperty) -> bool {
    TestPropertyKeyIs::call(__args, __args_2)
}

#[inline]
pub unsafe fn __Cr___invoke_fn_ref_Environment_ptr_ref_fn_ref_Environment_ptr_ref_88_652c9(
    __args: Option<unsafe fn(*mut Environment)>,
    __args_2: *mut Environment,
) {
    rt::known(__args)(__args_2);
}

#[inline]
pub unsafe fn __Cr___invoke_fn_ref_Environment_ptr_ref_fn_ref_Environment_ptr_ref_88_367ef(
    __args: Option<unsafe fn(*mut Environment)>,
    __args_2: *mut Environment,
) {
    rt::known(__args)(__args_2);
}

#[inline]
pub unsafe fn __invoke_fn_ref_TestEventListener_ptr_ref(
    __args: Option<unsafe fn(*mut TestEventListener)>,
    __args_2: *mut TestEventListener,
) {
    rt::known(__args)(__args_2);
}

#[inline]
pub unsafe fn __invoke_fn_ref_TestInfo_ptr_ref(__args: Option<unsafe fn(*mut TestInfo)>, __args_2: *mut TestInfo) {
    rt::known(__args)(__args_2);
}

#[inline]
pub unsafe fn __invoke_fn_ref_TestSuite_ptr_ref(__args: Option<unsafe fn(*mut TestSuite)>, __args_2: *mut TestSuite) {
    rt::known(__args)(__args_2);
}

#[inline]
pub unsafe fn __invoke_fn_Engine_ptr_3983(
    __args: Option<unsafe fn(*mut Engine, *mut Shared_Module, *mut mutex, i32)>,
    __args_2: *mut Engine,
    __args_3: *mut Shared_Module,
    __args_4: *mut mutex,
    __args_5: i32,
) {
    rt::known(__args)(__args_2, __args_3, __args_4, __args_5);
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

    #[inline]
    pub unsafe fn __call_Lambda_ref_9017(__args: *mut InspectorTestMain_Lambda, __args_2: *mut InspectorIsolateData) {
        __invoke_Lambda_ref_1f29(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_e5b1(
        __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
        __args_2: *mut InspectorIsolateData,
    ) {
        __invoke_Lambda_ref_eed3(__args, __args_2);
    }

    #[inline]
    pub unsafe fn __call_Lambda_ref_a30d(
        __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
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
        __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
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
        __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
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
        __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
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

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_5db4(
    __args: *mut InspectorTestMain_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_9017(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_c800(
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_SchedulePauseOnNextStatement_Lambda,
    __args_2: *mut InspectorIsolateData,
) {
    __invoke_void_return_wrapper_void_1::__call_Lambda_ref_e5b1(__args, __args_2);
}

#[inline]
pub unsafe fn __invoke_r_void_Lambda_ref_41ed(
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_CancelPauseOnNextStatement_Lambda,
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
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_CreateContextGroup_Lambda,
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
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_ResetContextGroup_Lambda,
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
    __args: *mut crate::test_::inspector::inspector_test::UtilsExtension_DisconnectSession_Lambda,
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
