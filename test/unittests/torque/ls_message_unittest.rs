// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-message-unittest.cc

use crate::lib::__functional::function::{__Cr_function_703b7, __policy_storage};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_7ffb_8525a26f6e957ffb, __Cr_unique_ptr_fcb2_cfcb2, make_unique_T_712, unique_ptr_4c2d,
    unique_ptr_73f9, unique_ptr_a657, unique_ptr_b81d, unique_ptr_b9a5, unique_ptr_db49,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_SourceFileMap_0};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{vector_SourceId, vector_TorqueMessage};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::{
    BaseJsonAccessor, Diagnostic, DidChangeWatchedFilesRegistrationOptions, DocumentSymbolParams,
    DocumentSymbolResponse, InitializeParams, InitializeResult, JsonPosition, Location, Message,
    PublishDiagnosticsParams, Range, Registration, RegistrationParams, Request, Response, ServerCapabilities,
    TextDocumentIdentifier, TextDocumentPositionParams,
};
use crate::src::torque::ls::message_handler::{CompilationFinished, DiagnosticsFiles, HandleMessage};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::torque_compiler::TorqueCompilerResult;
use crate::src::torque::utils::{Error_i8_array_ref_80, MessageBuilder, TorqueMessages};
use crate::test_::unittests::copies::src::torque::utils::Lint_i8_array_ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGT_usize_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_InitializeRequest_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_InitializeRequest_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerMessage_InitializeRequest_Test),
    pub delete: unsafe fn(*mut LanguageServerMessage_InitializeRequest_Test),
    pub SetUp: unsafe fn(*mut LanguageServerMessage_InitializeRequest_Test),
    pub TearDown: unsafe fn(*mut LanguageServerMessage_InitializeRequest_Test),
    pub TestBody: unsafe fn(*mut LanguageServerMessage_InitializeRequest_Test),
    pub Setup: unsafe fn(*mut LanguageServerMessage_InitializeRequest_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerMessage_InitializeRequest_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessage_InitializeRequest_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessage_InitializeRequest_Test_vtable {
        destroy: LanguageServerMessage_InitializeRequest_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerMessage_InitializeRequest_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerMessage_InitializeRequest_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerMessage_InitializeRequest_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServerMessage_InitializeRequest_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(request, Request<InitializeParams>);
        Request::<InitializeParams>::ls_ctor_e7686(request);
        let _request = rt::guard(request);
        Request::<InitializeParams>::ls_set_id_i32_afc97(request, 5);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"initialize".as_ptr(), rt::zeroed!(allocator<i8>));
            Request::<InitializeParams>::ls_set_method_string_ref_8d63d(request, t_1.live());
        }
        {
            let mut t_2 = rt::room!(InitializeParams);
            Request::<InitializeParams>::ls_params_0291b(&raw mut t_2, request);
        }
        let mut writer_called = false;
        {
            rt::temp!(t_3, JsonValue);
            rt::temp!(t_4, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            JsonValue::ctor_JsonValue_ref(t_3.p(), Message::GetJsonValue(request as *mut Message));
            HandleMessage(t_3.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_dd6be(
                    t_4.p(),
                    LanguageServerMessage_InitializeRequest_Test_TestBody_Lambda {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_4.live()
            });
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(writer_called),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static LanguageServerMessage_InitializeRequest_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerMessage_InitializeRequest_Test_test_info_() {
    *LanguageServerMessage_InitializeRequest_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_73f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InitializeRequest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_73f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerMessage_InitializeRequest_Test>>(
                    TestFactoryImpl::<LanguageServerMessage_InitializeRequest_Test>::internal_new_9e096(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerMessage_InitializeRequest_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_InitializeRequest_Test_TestBody_Lambda {
    pub writer_called: *mut bool,
}

impl LanguageServerMessage_InitializeRequest_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::local!(response, Response<InitializeResult>);
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_response);
            Response::<InitializeResult>::ls_ctor_JsonValue_71776(response, t_1.live());
        }
        let _response = rt::guard(response);
        // Check that the response id matches up with the request id, and that
        // the language server signals its support for definitions.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"5".as_ptr(),
                &Response::<InitializeResult>::id(response),
                &5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_2,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_2.p(),
                    );
                    let a_3 = t_2.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_6 = rt::room!(InitializeResult);
                let mut t_5 = rt::room!(ServerCapabilities);
                Response::<InitializeResult>::ls_result_7d116(&raw mut t_6, response);
                InitializeResult::capabilities(&raw mut t_5, &raw mut t_6);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ServerCapabilities::definitionProvider(&raw mut t_5)),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_7,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_7.p(),
                    );
                    let a_8 = t_7.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        30,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.result().capabilities().definitionProvider()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                let mut t_12 = rt::room!(InitializeResult);
                let mut t_11 = rt::room!(ServerCapabilities);
                Response::<InitializeResult>::ls_result_7d116(&raw mut t_12, response);
                InitializeResult::capabilities(&raw mut t_11, &raw mut t_12);
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(ServerCapabilities::documentSymbolProvider(
                        &raw mut t_11,
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_13,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_13.p(),
                    );
                    let a_14 = t_13.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        31,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.result().capabilities().documentSymbolProvider()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test),
    pub delete: unsafe fn(*mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test),
    pub SetUp: unsafe fn(*mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test),
    pub TearDown: unsafe fn(*mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test),
    pub TestBody: unsafe fn(*mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test),
    pub Setup: unsafe fn(
        *mut LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_vtable {
        destroy: LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(notification, Request<bool>);
        Request::<bool>::ls_ctor_9932e(notification);
        let _notification = rt::guard(notification);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"initialized".as_ptr(), rt::zeroed!(allocator<i8>));
            Request::<bool>::ls_set_method_string_ref_8d63d(notification, t_1.live());
        }
        let mut writer_called = false;
        {
            rt::temp!(t_2, JsonValue);
            rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            JsonValue::ctor_JsonValue_ref(t_2.p(), Message::GetJsonValue(notification as *mut Message));
            HandleMessage(t_2.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_ad9a5(t_3.p(), LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_TestBody_Lambda { writer_called: &raw mut writer_called });
                t_3.live()
            });
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(writer_called),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_4,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_4.p(),
                    );
                    let a_5 = t_4.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_test_info_() {
    *LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7ffb_8525a26f6e957ffb);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RegisterDynamicCapabilitiesAfterInitializedNotification".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                39,
            ),
            __Cr_unique_ptr_7ffb_8525a26f6e957ffb::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test>,
                >(TestFactoryImpl::<
                    LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test,
                >::internal_new_cf232());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_TestBody_Lambda {
    pub writer_called: *mut bool,
}

impl LanguageServerMessage_RegisterDynamicCapabilitiesAfterInitializedNotification_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_request: *mut JsonValue) {
        rt::local!(request, Request<RegistrationParams>);
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_request);
            Request::<RegistrationParams>::ls_ctor_JsonValue_768d9(request, t_1.live());
        }
        let _request = rt::guard(request);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<26>(
                &raw mut gtest_ar,
                c"request.method()".as_ptr(),
                c"\"client/registerCapability\"".as_ptr(),
                Request::<RegistrationParams>::ls_method_const_ee617(request),
                c"client/registerCapability".as_ptr() as *const [i8; 26],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_2,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_2.p(),
                    );
                    let a_3 = t_2.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_5 = rt::room!(RegistrationParams);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"request.params().registrations_size()".as_ptr(),
                    c"(size_t)1".as_ptr(),
                    &RegistrationParams::registrations_size({
                        Request::<RegistrationParams>::ls_params_745f4(&raw mut t_5, request);
                        &raw mut t_5
                    }),
                    &1,
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_6,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_8, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_6.p(),
                    );
                    let a_7 = t_6.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        let mut registration = rt::room!(Registration);
        {
            let mut t_9 = rt::room!(RegistrationParams);
            Request::<RegistrationParams>::ls_params_745f4(&raw mut t_9, request);
            RegistrationParams::registrations(&raw mut registration, &raw mut t_9, 0);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<32>(
                &raw mut gtest_ar,
                c"registration.method()".as_ptr(),
                c"\"workspace/didChangeWatchedFiles\"".as_ptr(),
                Registration::method(&raw const registration),
                c"workspace/didChangeWatchedFiles".as_ptr() as *const [i8; 32],
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_10,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_10.p(),
                    );
                    let a_11 = t_10.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
                return;
            }
        }
        let mut options = rt::room!(DidChangeWatchedFilesRegistrationOptions);
        Registration::registerOptions_a6bc(&raw mut options, &raw mut registration);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"options.watchers_size()".as_ptr(),
                c"(size_t)1".as_ptr(),
                &DidChangeWatchedFilesRegistrationOptions::watchers_size(&raw mut options),
                &1,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_13,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_15, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_13.p(),
                    );
                    let a_14 = t_13.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
        }
        *(*this).writer_called = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_GotoDefinitionUnkownFile_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_GotoDefinitionUnkownFile_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerMessage_GotoDefinitionUnkownFile_Test),
    pub delete: unsafe fn(*mut LanguageServerMessage_GotoDefinitionUnkownFile_Test),
    pub SetUp: unsafe fn(*mut LanguageServerMessage_GotoDefinitionUnkownFile_Test),
    pub TearDown: unsafe fn(*mut LanguageServerMessage_GotoDefinitionUnkownFile_Test),
    pub TestBody: unsafe fn(*mut LanguageServerMessage_GotoDefinitionUnkownFile_Test),
    pub Setup:
        unsafe fn(*mut LanguageServerMessage_GotoDefinitionUnkownFile_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerMessage_GotoDefinitionUnkownFile_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessage_GotoDefinitionUnkownFile_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessage_GotoDefinitionUnkownFile_Test_vtable {
        destroy: LanguageServerMessage_GotoDefinitionUnkownFile_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerMessage_GotoDefinitionUnkownFile_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerMessage_GotoDefinitionUnkownFile_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerMessage_GotoDefinitionUnkownFile_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServerMessage_GotoDefinitionUnkownFile_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source_file_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            source_file_map_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        let _source_file_map_scope = rt::guard(source_file_map_scope);
        rt::local!(request, Request<TextDocumentPositionParams>);
        Request::<TextDocumentPositionParams>::ls_ctor_8cb69(request);
        let _request = rt::guard(request);
        Request::<TextDocumentPositionParams>::ls_set_id_i32_afc97(request, 42);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"textDocument/definition".as_ptr(), rt::zeroed!(allocator<i8>));
            Request::<TextDocumentPositionParams>::ls_set_method_string_ref_8d63d(request, t_1.live());
        }
        {
            let mut t_3 = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            rt::temp!(t_4, basic_string<i8>);
            Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_3, request);
            TextDocumentPositionParams::textDocument(&raw mut t_2, &raw mut t_3);
            <basic_string<i8>>::ctor_0(t_4.p(), c"file:///unknown.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            TextDocumentIdentifier::set_uri(&raw mut t_2, t_4.live());
        }
        let mut writer_called = false;
        {
            rt::temp!(t_5, JsonValue);
            rt::temp!(t_6, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            JsonValue::ctor_JsonValue_ref(t_5.p(), Message::GetJsonValue(request as *mut Message));
            HandleMessage(t_5.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_628a4(
                    t_6.p(),
                    LanguageServerMessage_GotoDefinitionUnkownFile_Test_TestBody_Lambda {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_6.live()
            });
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(writer_called),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_7,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_7.p(),
                    );
                    let a_8 = t_7.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static LanguageServerMessage_GotoDefinitionUnkownFile_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerMessage_GotoDefinitionUnkownFile_Test_test_info_() {
    *LanguageServerMessage_GotoDefinitionUnkownFile_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a657);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GotoDefinitionUnkownFile".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_a657::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerMessage_GotoDefinitionUnkownFile_Test>>(
                    TestFactoryImpl::<LanguageServerMessage_GotoDefinitionUnkownFile_Test>::internal_new_5fef1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerMessage_GotoDefinitionUnkownFile_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_GotoDefinitionUnkownFile_Test_TestBody_Lambda {
    pub writer_called: *mut bool,
}

impl LanguageServerMessage_GotoDefinitionUnkownFile_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::local!(response, Response<Location>);
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_response);
            Response::<Location>::ls_ctor_JsonValue_a67cd(response, t_1.live());
        }
        let _response = rt::guard(response);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"42".as_ptr(),
                &Response::<Location>::id(response),
                &42,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_2,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_2.p(),
                    );
                    let a_3 = t_2.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BaseJsonAccessor::IsNull(
                        response as *const BaseJsonAccessor,
                        t_5.live(),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_6,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_6.p(),
                    );
                    let a_7 = t_6.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        76,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.IsNull(\"result\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_GotoDefinition_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_GotoDefinition_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerMessage_GotoDefinition_Test),
    pub delete: unsafe fn(*mut LanguageServerMessage_GotoDefinition_Test),
    pub SetUp: unsafe fn(*mut LanguageServerMessage_GotoDefinition_Test),
    pub TearDown: unsafe fn(*mut LanguageServerMessage_GotoDefinition_Test),
    pub TestBody: unsafe fn(*mut LanguageServerMessage_GotoDefinition_Test),
    pub Setup: unsafe fn(*mut LanguageServerMessage_GotoDefinition_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerMessage_GotoDefinition_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessage_GotoDefinition_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessage_GotoDefinition_Test_vtable {
        destroy: LanguageServerMessage_GotoDefinition_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerMessage_GotoDefinition_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerMessage_GotoDefinition_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerMessage_GotoDefinition_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LanguageServerMessage_GotoDefinition_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(source_file_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            source_file_map_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        let _source_file_map_scope = rt::guard(source_file_map_scope);
        let test_id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::AddSource(t_1.live())
        };
        let definition_id: SourceId = {
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_2.p(), c"file://base.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::AddSource(t_2.live())
        };
        rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
        let _server_data_scope = rt::guard(server_data_scope);
        LanguageServerData::AddDefinition(
            SourcePosition {
                source: test_id,
                start: LineAndColumn::WithUnknownOffset(1, 0),
                end: LineAndColumn::WithUnknownOffset(1, 10),
            },
            SourcePosition {
                source: definition_id,
                start: LineAndColumn::WithUnknownOffset(4, 1),
                end: LineAndColumn::WithUnknownOffset(4, 5),
            },
        );
        // First, check an unknown definition. The result must be null.
        rt::local!(request, Request<TextDocumentPositionParams>);
        Request::<TextDocumentPositionParams>::ls_ctor_8cb69(request);
        let _request = rt::guard(request);
        Request::<TextDocumentPositionParams>::ls_set_id_i32_afc97(request, 42);
        {
            rt::temp!(t_3, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_3.p(), c"textDocument/definition".as_ptr(), rt::zeroed!(allocator<i8>));
            Request::<TextDocumentPositionParams>::ls_set_method_string_ref_8d63d(request, t_3.live());
        }
        {
            let mut t_5 = rt::room!(TextDocumentPositionParams);
            let mut t_4 = rt::room!(TextDocumentIdentifier);
            rt::temp!(t_6, basic_string<i8>);
            Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_5, request);
            TextDocumentPositionParams::textDocument(&raw mut t_4, &raw mut t_5);
            <basic_string<i8>>::ctor_0(t_6.p(), c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            TextDocumentIdentifier::set_uri(&raw mut t_4, t_6.live());
        }
        {
            let mut t_8 = rt::room!(TextDocumentPositionParams);
            let mut t_7 = rt::room!(JsonPosition);
            Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_8, request);
            TextDocumentPositionParams::position(&raw mut t_7, &raw mut t_8);
            JsonPosition::set_line(&raw mut t_7, 2);
        }
        {
            let mut t_10 = rt::room!(TextDocumentPositionParams);
            let mut t_9 = rt::room!(JsonPosition);
            Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_10, request);
            TextDocumentPositionParams::position(&raw mut t_9, &raw mut t_10);
            JsonPosition::set_character(&raw mut t_9, 0);
        }
        let mut writer_called = false;
        {
            rt::temp!(t_11, JsonValue);
            rt::temp!(t_12, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            JsonValue::ctor_JsonValue_ref(t_11.p(), Message::GetJsonValue(request as *mut Message));
            HandleMessage(t_11.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_7301c(
                    t_12.p(),
                    LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_104 {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_12.live()
            });
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(writer_called),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_13,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_13.p(),
                    );
                    let a_14 = t_13.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        // Second, check a known defintion.
        {
            rt::temp!(t_17, Request<TextDocumentPositionParams>);
            Request::<TextDocumentPositionParams>::ls_ctor_8cb69(t_17.p());
            Request::<TextDocumentPositionParams>::op_assign(request, t_17.live());
        }
        Request::<TextDocumentPositionParams>::ls_set_id_i32_afc97(request, 43);
        {
            rt::temp!(t_18, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_18.p(), c"textDocument/definition".as_ptr(), rt::zeroed!(allocator<i8>));
            Request::<TextDocumentPositionParams>::ls_set_method_string_ref_8d63d(request, t_18.live());
        }
        {
            let mut t_20 = rt::room!(TextDocumentPositionParams);
            let mut t_19 = rt::room!(TextDocumentIdentifier);
            rt::temp!(t_21, basic_string<i8>);
            Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_20, request);
            TextDocumentPositionParams::textDocument(&raw mut t_19, &raw mut t_20);
            <basic_string<i8>>::ctor_0(t_21.p(), c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            TextDocumentIdentifier::set_uri(&raw mut t_19, t_21.live());
        }
        {
            let mut t_23 = rt::room!(TextDocumentPositionParams);
            let mut t_22 = rt::room!(JsonPosition);
            Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_23, request);
            TextDocumentPositionParams::position(&raw mut t_22, &raw mut t_23);
            JsonPosition::set_line(&raw mut t_22, 1);
        }
        {
            let mut t_25 = rt::room!(TextDocumentPositionParams);
            let mut t_24 = rt::room!(JsonPosition);
            Request::<TextDocumentPositionParams>::ls_params_c40c4(&raw mut t_25, request);
            TextDocumentPositionParams::position(&raw mut t_24, &raw mut t_25);
            JsonPosition::set_character(&raw mut t_24, 5);
        }
        writer_called = false;
        {
            rt::temp!(t_26, JsonValue);
            rt::temp!(t_27, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            JsonValue::ctor_JsonValue_ref(t_26.p(), Message::GetJsonValue(request as *mut Message));
            HandleMessage(t_26.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_ea655(
                    t_27.p(),
                    LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_122 {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_27.live()
            });
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(writer_called),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_28,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_31, basic_string<i8>);
                    rt::temp!(t_30, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_28.p(),
                    );
                    let a_29 = t_28.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        136,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_31.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_31.live()
                        }),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static LanguageServerMessage_GotoDefinition_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LanguageServerMessage_GotoDefinition_Test_test_info_() {
    *LanguageServerMessage_GotoDefinition_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_b81d);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GotoDefinition".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        83,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                    83,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                    83,
                ),
                unique_ptr_b81d::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerMessage_GotoDefinition_Test>>(
                        TestFactoryImpl::<LanguageServerMessage_GotoDefinition_Test>::internal_new_2046b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LanguageServerMessage_GotoDefinition_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_104 {
    pub writer_called: *mut bool,
}

impl LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_104 {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::local!(response, Response<Location>);
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_response);
            Response::<Location>::ls_ctor_JsonValue_a67cd(response, t_1.live());
        }
        let _response = rt::guard(response);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"42".as_ptr(),
                &Response::<Location>::id(response),
                &42,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_2,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_2.p(),
                    );
                    let a_3 = t_2.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BaseJsonAccessor::IsNull(
                        response as *const BaseJsonAccessor,
                        t_5.live(),
                    )),
                    expected_result: true,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_6,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_6.p(),
                    );
                    let a_7 = t_6.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        107,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.IsNull(\"result\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_122 {
    pub writer_called: *mut bool,
}

impl LanguageServerMessage_GotoDefinition_Test_TestBody_Lambda_122 {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::local!(response, Response<Location>);
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_response);
            Response::<Location>::ls_ctor_JsonValue_a67cd(response, t_1.live());
        }
        let _response = rt::guard(response);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"43".as_ptr(),
                &Response::<Location>::id(response),
                &43,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_2,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_2.p(),
                    );
                    let a_3 = t_2.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"result".as_ptr(), rt::zeroed!(allocator<i8>));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BaseJsonAccessor::IsNull(
                        response as *const BaseJsonAccessor,
                        t_5.live(),
                    )),
                    expected_result: false,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_6,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_6.p(),
                    );
                    let a_7 = t_6.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.IsNull(\"result\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        let mut location = rt::room!(Location);
        Response::<Location>::ls_result_544bc(&raw mut location, response);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<15>(
                &raw mut gtest_ar,
                c"location.uri()".as_ptr(),
                c"\"file://base.tq\"".as_ptr(),
                Location::uri(&raw const location),
                c"file://base.tq".as_ptr() as *const [i8; 15],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_10,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_12, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_10.p(),
                    );
                    let a_11 = t_10.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_14 = rt::room!(Range);
                let mut t_13 = rt::room!(JsonPosition);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"location.range().start().line()".as_ptr(),
                    c"4".as_ptr(),
                    &JsonPosition::line({
                        Location::range(&raw mut t_14, &raw mut location);
                        Range::start(&raw mut t_13, &raw mut t_14);
                        &raw mut t_13
                    }),
                    &4,
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_15,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_17, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_15.p(),
                    );
                    let a_16 = t_15.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_19 = rt::room!(Range);
                let mut t_18 = rt::room!(JsonPosition);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"location.range().start().character()".as_ptr(),
                    c"1".as_ptr(),
                    &JsonPosition::character({
                        Location::range(&raw mut t_19, &raw mut location);
                        Range::start(&raw mut t_18, &raw mut t_19);
                        &raw mut t_18
                    }),
                    &1,
                );
            }
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_20,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_22, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_20.p(),
                    );
                    let a_21 = t_20.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_24 = rt::room!(Range);
                let mut t_23 = rt::room!(JsonPosition);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"location.range().end().line()".as_ptr(),
                    c"4".as_ptr(),
                    &JsonPosition::line({
                        Location::range(&raw mut t_24, &raw mut location);
                        Range::end(&raw mut t_23, &raw mut t_24);
                        &raw mut t_23
                    }),
                    &4,
                );
            }
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_25,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_27, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_25.p(),
                    );
                    let a_26 = t_25.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_29 = rt::room!(Range);
                let mut t_28 = rt::room!(JsonPosition);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"location.range().end().character()".as_ptr(),
                    c"5".as_ptr(),
                    &JsonPosition::character({
                        Location::range(&raw mut t_29, &raw mut location);
                        Range::end(&raw mut t_28, &raw mut t_29);
                        &raw mut t_28
                    }),
                    &5,
                );
            }
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_30,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_32, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_30.p(),
                    );
                    let a_31 = t_30.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_CompilationErrorSendsDiagnostics_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test),
    pub delete: unsafe fn(*mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test),
    pub SetUp: unsafe fn(*mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test),
    pub TearDown: unsafe fn(*mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test),
    pub TestBody: unsafe fn(*mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test),
    pub Setup: unsafe fn(
        *mut LanguageServerMessage_CompilationErrorSendsDiagnostics_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_vtable {
        destroy: LanguageServerMessage_CompilationErrorSendsDiagnostics_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerMessage_CompilationErrorSendsDiagnostics_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerMessage_CompilationErrorSendsDiagnostics_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerMessage_CompilationErrorSendsDiagnostics_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(diagnostic_files_scope, ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId>);
        ContextualVariable_Scope::<DiagnosticsFiles, vector_SourceId>::base_ctor_39_a7155(diagnostic_files_scope);
        let _diagnostic_files_scope = rt::guard(diagnostic_files_scope);
        rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
        let _server_data_scope = rt::guard(server_data_scope);
        rt::local!(messages_scope, ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage>);
        ContextualVariable_Scope::<TorqueMessages, vector_TorqueMessage>::base_ctor_39_7a2ca(messages_scope);
        let _messages_scope = rt::guard(messages_scope);
        rt::local!(source_file_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            source_file_map_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        let _source_file_map_scope = rt::guard(source_file_map_scope);
        rt::local!(result, TorqueCompilerResult);
        TorqueCompilerResult::ctor(result);
        let _result = rt::guard(result);
        {
            rt::temp!(t_1, MessageBuilder);
            Error_i8_array_ref_80::<27>(t_1.p(), c"compilation failed somehow".as_ptr() as *const [i8; 27]);
            t_1.live();
        }
        vector_TorqueMessage::__Cr_op_assign_vector_TorqueMessage_ref_b6ce2(
            &raw mut (*result).messages,
            ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3(),
        );
        __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_bf580(&raw mut (*result).source_file_map, ContextualVariable::<SourceFileMap, SourceFileMap>::base_Get_644c8());
        let mut writer_called = false;
        {
            rt::temp!(t_2, TorqueCompilerResult);
            rt::temp!(t_3, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            TorqueCompilerResult::ctor_TorqueCompilerResult_ref(t_2.p(), result);
            CompilationFinished(t_2.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_a664c(
                    t_3.p(),
                    LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_TestBody_Lambda {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_3.live()
            });
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(writer_called),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_4,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_4.p(),
                    );
                    let a_5 = t_4.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        165,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_test_info_() {
    *LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4c2d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompilationErrorSendsDiagnostics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                139,
            ),
            unique_ptr_4c2d::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LanguageServerMessage_CompilationErrorSendsDiagnostics_Test>,
                >(TestFactoryImpl::<
                    LanguageServerMessage_CompilationErrorSendsDiagnostics_Test,
                >::internal_new_cb1be());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerMessage_CompilationErrorSendsDiagnostics_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_TestBody_Lambda {
    pub writer_called: *mut bool,
}

impl LanguageServerMessage_CompilationErrorSendsDiagnostics_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::local!(notification, Request<PublishDiagnosticsParams>);
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_response);
            Request::<PublishDiagnosticsParams>::ls_ctor_JsonValue_6bad8(notification, t_1.live());
        }
        let _notification = rt::guard(notification);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<32>(
                &raw mut gtest_ar,
                c"notification.method()".as_ptr(),
                c"\"textDocument/publishDiagnostics\"".as_ptr(),
                Request::<PublishDiagnosticsParams>::ls_method_const_ee617(notification),
                c"textDocument/publishDiagnostics".as_ptr() as *const [i8; 32],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_2,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_2.p(),
                    );
                    let a_3 = t_2.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"params".as_ptr(), rt::zeroed!(allocator<i8>));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BaseJsonAccessor::IsNull(
                        notification as *const BaseJsonAccessor,
                        t_5.live(),
                    )),
                    expected_result: false,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_6,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_6.p(),
                    );
                    let a_7 = t_6.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"notification.IsNull(\"params\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_10 = rt::room!(PublishDiagnosticsParams);
                EqHelper::Compare_string_ref::<10>(
                    &raw mut gtest_ar,
                    c"notification.params().uri()".as_ptr(),
                    c"\"<unknown>\"".as_ptr(),
                    PublishDiagnosticsParams::uri({
                        Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_10, notification);
                        &raw mut t_10
                    }),
                    c"<unknown>".as_ptr() as *const [i8; 10],
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_11,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_13, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_11.p(),
                    );
                    let a_12 = t_11.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_14 = rt::room!(PublishDiagnosticsParams);
                CmpHelperGT_usize_usize(
                    &raw mut gtest_ar,
                    c"notification.params().diagnostics_size()".as_ptr(),
                    c"static_cast<size_t>(0)".as_ptr(),
                    &PublishDiagnosticsParams::diagnostics_size({
                        Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_14, notification);
                        &raw mut t_14
                    }),
                    &0,
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_15,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_17, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_15.p(),
                    );
                    let a_16 = t_15.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        let mut diagnostic = rt::room!(Diagnostic);
        {
            let mut t_18 = rt::room!(PublishDiagnosticsParams);
            Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_18, notification);
            PublishDiagnosticsParams::diagnostics(&raw mut diagnostic, &raw mut t_18, 0);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_ref(
                &raw mut gtest_ar,
                c"diagnostic.severity()".as_ptr(),
                c"Diagnostic::kError".as_ptr(),
                &Diagnostic::severity(&raw const diagnostic),
                &Diagnostic::kError,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_19,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_21, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_19.p(),
                    );
                    let a_20 = t_19.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<27>(
                &raw mut gtest_ar,
                c"diagnostic.message()".as_ptr(),
                c"\"compilation failed somehow\"".as_ptr(),
                Diagnostic::message(&raw const diagnostic),
                c"compilation failed somehow".as_ptr() as *const [i8; 27],
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_22,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_24, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_22.p(),
                    );
                    let a_23 = t_22.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_LintErrorSendsDiagnostics_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_LintErrorSendsDiagnostics_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerMessage_LintErrorSendsDiagnostics_Test),
    pub delete: unsafe fn(*mut LanguageServerMessage_LintErrorSendsDiagnostics_Test),
    pub SetUp: unsafe fn(*mut LanguageServerMessage_LintErrorSendsDiagnostics_Test),
    pub TearDown: unsafe fn(*mut LanguageServerMessage_LintErrorSendsDiagnostics_Test),
    pub TestBody: unsafe fn(*mut LanguageServerMessage_LintErrorSendsDiagnostics_Test),
    pub Setup:
        unsafe fn(*mut LanguageServerMessage_LintErrorSendsDiagnostics_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerMessage_LintErrorSendsDiagnostics_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessage_LintErrorSendsDiagnostics_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessage_LintErrorSendsDiagnostics_Test_vtable {
        destroy: LanguageServerMessage_LintErrorSendsDiagnostics_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerMessage_LintErrorSendsDiagnostics_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerMessage_LintErrorSendsDiagnostics_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerMessage_LintErrorSendsDiagnostics_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServerMessage_LintErrorSendsDiagnostics_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(diagnostic_files_scope, ContextualVariable_Scope<DiagnosticsFiles, vector_SourceId>);
        ContextualVariable_Scope::<DiagnosticsFiles, vector_SourceId>::base_ctor_39_a7155(diagnostic_files_scope);
        let _diagnostic_files_scope = rt::guard(diagnostic_files_scope);
        rt::local!(messages_scope, ContextualVariable_Scope<TorqueMessages, vector_TorqueMessage>);
        ContextualVariable_Scope::<TorqueMessages, vector_TorqueMessage>::base_ctor_39_7a2ca(messages_scope);
        let _messages_scope = rt::guard(messages_scope);
        rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
        let _server_data_scope = rt::guard(server_data_scope);
        rt::local!(sourc_file_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            sourc_file_map_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        let _sourc_file_map_scope = rt::guard(sourc_file_map_scope);
        let test_id: SourceId = {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            SourceFileMap::AddSource(t_1.live())
        };
        // No compilation errors but two lint warnings.
        let pos1 = SourcePosition {
            source: test_id,
            start: LineAndColumn::WithUnknownOffset(0, 0),
            end: LineAndColumn::WithUnknownOffset(0, 1),
        };
        let pos2 = SourcePosition {
            source: test_id,
            start: LineAndColumn::WithUnknownOffset(1, 0),
            end: LineAndColumn::WithUnknownOffset(1, 1),
        };
        {
            rt::temp!(t_2, MessageBuilder);
            Lint_i8_array_ref(t_2.p(), c"lint error 1".as_ptr() as *const [i8; 13]);
            MessageBuilder::Position(t_2.live(), pos1);
        }
        {
            rt::temp!(t_3, MessageBuilder);
            Lint_i8_array_ref(t_3.p(), c"lint error 2".as_ptr() as *const [i8; 13]);
            MessageBuilder::Position(t_3.live(), pos2);
        }
        rt::local!(result, TorqueCompilerResult);
        TorqueCompilerResult::ctor(result);
        let _result = rt::guard(result);
        vector_TorqueMessage::__Cr_op_assign_vector_TorqueMessage_ref_b6ce2(
            &raw mut (*result).messages,
            ContextualVariable::<TorqueMessages, vector_TorqueMessage>::base_Get_fa0e3(),
        );
        __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_bf580(&raw mut (*result).source_file_map, ContextualVariable::<SourceFileMap, SourceFileMap>::base_Get_644c8());
        let mut writer_called = false;
        {
            rt::temp!(t_4, TorqueCompilerResult);
            rt::temp!(t_5, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            TorqueCompilerResult::ctor_TorqueCompilerResult_ref(t_4.p(), result);
            CompilationFinished(t_4.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_327b7(
                    t_5.p(),
                    LanguageServerMessage_LintErrorSendsDiagnostics_Test_TestBody_Lambda {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_5.live()
            });
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(writer_called),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_6,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_6.p(),
                    );
                    let a_7 = t_6.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        208,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
        }
    }
}

pub static LanguageServerMessage_LintErrorSendsDiagnostics_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LanguageServerMessage_LintErrorSendsDiagnostics_Test_test_info_() {
    *LanguageServerMessage_LintErrorSendsDiagnostics_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_db49);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LintErrorSendsDiagnostics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_db49::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerMessage_LintErrorSendsDiagnostics_Test>>(
                    TestFactoryImpl::<LanguageServerMessage_LintErrorSendsDiagnostics_Test>::internal_new_9f69a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerMessage_LintErrorSendsDiagnostics_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_LintErrorSendsDiagnostics_Test_TestBody_Lambda {
    pub writer_called: *mut bool,
}

impl LanguageServerMessage_LintErrorSendsDiagnostics_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::local!(notification, Request<PublishDiagnosticsParams>);
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_response);
            Request::<PublishDiagnosticsParams>::ls_ctor_JsonValue_6bad8(notification, t_1.live());
        }
        let _notification = rt::guard(notification);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<32>(
                &raw mut gtest_ar,
                c"notification.method()".as_ptr(),
                c"\"textDocument/publishDiagnostics\"".as_ptr(),
                Request::<PublishDiagnosticsParams>::ls_method_const_ee617(notification),
                c"textDocument/publishDiagnostics".as_ptr() as *const [i8; 32],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_2,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_2.p(),
                    );
                    let a_3 = t_2.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_are_: AssertionResultExpectation = {
                rt::temp!(t_5, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_5.p(), c"params".as_ptr(), rt::zeroed!(allocator<i8>));
                AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(BaseJsonAccessor::IsNull(
                        notification as *const BaseJsonAccessor,
                        t_5.live(),
                    )),
                    expected_result: false,
                }
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_6,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_9, basic_string<i8>);
                    rt::temp!(t_8, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_6.p(),
                    );
                    let a_7 = t_6.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        194,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_9.p(),
                                &raw const gtest_are_.assertion_result,
                                c"notification.IsNull(\"params\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_9.live()
                        }),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_10 = rt::room!(PublishDiagnosticsParams);
                EqHelper::Compare_string_ref::<15>(
                    &raw mut gtest_ar,
                    c"notification.params().uri()".as_ptr(),
                    c"\"file://test.tq\"".as_ptr(),
                    PublishDiagnosticsParams::uri({
                        Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_10, notification);
                        &raw mut t_10
                    }),
                    c"file://test.tq".as_ptr() as *const [i8; 15],
                );
            }
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_11,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_13, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_11.p(),
                    );
                    let a_12 = t_11.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t_14 = rt::room!(PublishDiagnosticsParams);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"notification.params().diagnostics_size()".as_ptr(),
                    c"static_cast<size_t>(2)".as_ptr(),
                    &PublishDiagnosticsParams::diagnostics_size({
                        Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_14, notification);
                        &raw mut t_14
                    }),
                    &2,
                );
            }
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_15,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_17, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_15.p(),
                    );
                    let a_16 = t_15.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
                return;
            }
        }
        let mut diagnostic1 = rt::room!(Diagnostic);
        {
            let mut t_18 = rt::room!(PublishDiagnosticsParams);
            Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_18, notification);
            PublishDiagnosticsParams::diagnostics(&raw mut diagnostic1, &raw mut t_18, 0);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_ref(
                &raw mut gtest_ar,
                c"diagnostic1.severity()".as_ptr(),
                c"Diagnostic::kWarning".as_ptr(),
                &Diagnostic::severity(&raw const diagnostic1),
                &Diagnostic::kWarning,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_19,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_21, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_19.p(),
                    );
                    let a_20 = t_19.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<13>(
                &raw mut gtest_ar,
                c"diagnostic1.message()".as_ptr(),
                c"\"lint error 1\"".as_ptr(),
                Diagnostic::message(&raw const diagnostic1),
                c"lint error 1".as_ptr() as *const [i8; 13],
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_22,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_24, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_22.p(),
                    );
                    let a_23 = t_22.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let mut diagnostic2 = rt::room!(Diagnostic);
        {
            let mut t_25 = rt::room!(PublishDiagnosticsParams);
            Request::<PublishDiagnosticsParams>::ls_params_ced9b(&raw mut t_25, notification);
            PublishDiagnosticsParams::diagnostics(&raw mut diagnostic2, &raw mut t_25, 1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_ref(
                &raw mut gtest_ar,
                c"diagnostic2.severity()".as_ptr(),
                c"Diagnostic::kWarning".as_ptr(),
                &Diagnostic::severity(&raw const diagnostic2),
                &Diagnostic::kWarning,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_26,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_28, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_26.p(),
                    );
                    let a_27 = t_26.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_string_ref::<13>(
                &raw mut gtest_ar,
                c"diagnostic2.message()".as_ptr(),
                c"\"lint error 2\"".as_ptr(),
                Diagnostic::message(&raw const diagnostic2),
                c"lint error 2".as_ptr() as *const [i8; 13],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_29,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_31, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_29.p(),
                    );
                    let a_30 = t_29.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_31.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_31.live(), a_30);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test),
    pub delete: unsafe fn(*mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test),
    pub SetUp: unsafe fn(*mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test),
    pub TearDown: unsafe fn(*mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test),
    pub TestBody: unsafe fn(*mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test),
    pub Setup: unsafe fn(
        *mut LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_vtable {
        destroy: LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
        let _server_data_scope = rt::guard(server_data_scope);
        rt::local!(sourc_file_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            sourc_file_map_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        let _sourc_file_map_scope = rt::guard(sourc_file_map_scope);
        rt::local!(result, TorqueCompilerResult);
        TorqueCompilerResult::ctor(result);
        let _result = rt::guard(result);
        __Cr_optional_695cf::<SourceFileMap, __optional_move_base_SourceFileMap_0>::__Cr_op_assign_SourceFileMap_ref_0_SourceFileMap_ref_444_bf580(&raw mut (*result).source_file_map, ContextualVariable::<SourceFileMap, SourceFileMap>::base_Get_644c8());
        {
            rt::temp!(t_1, TorqueCompilerResult);
            rt::temp!(t_2, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            TorqueCompilerResult::ctor_TorqueCompilerResult_ref(t_1.p(), result);
            CompilationFinished(t_1.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_359bb(
                    t_2.p(),
                    LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_TestBody_Lambda { _empty: 0 },
                );
                t_2.live()
            });
        }
    }
}

pub static LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_test_info_() {
    *LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b9a5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CleanCompileSendsNoDiagnostics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_b9a5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test>,
                >(TestFactoryImpl::<
                    LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test,
                >::internal_new_87fbc());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LanguageServerMessage_CleanCompileSendsNoDiagnostics_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        {
            rt::temp!(t_1, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
            rt::temp!(t_3, AssertHelper);
            crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(t_1.p());
            let a_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::op_shl_i8_array_ref::<29>(t_1.live(), c"Sending unexpected response!".as_ptr() as *const [i8; 29]) as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
            AssertHelper::ctor(
                t_3.p(),
                TestPartResult::kFatalFailure,
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                219,
                c"Failed".as_ptr(),
            );
            AssertHelper::op_assign(t_3.live(), a_2);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_vtable {
    pub destroy: unsafe fn(*mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test),
    pub delete: unsafe fn(*mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test),
    pub SetUp: unsafe fn(*mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test),
    pub TearDown: unsafe fn(*mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test),
    pub TestBody: unsafe fn(*mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test),
    pub Setup: unsafe fn(
        *mut LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_vtable {
        destroy: LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test::dtor,
        delete: |p0| unsafe {
            LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(server_data_scope, ContextualVariable_Scope<LanguageServerData, LanguageServerData>);
        ContextualVariable_Scope::<LanguageServerData, LanguageServerData>::base_ctor_39_f6370(server_data_scope);
        let _server_data_scope = rt::guard(server_data_scope);
        rt::local!(sourc_file_map_scope, ContextualVariable_Scope<SourceFileMap, SourceFileMap>);
        ContextualVariable_Scope::<SourceFileMap, SourceFileMap>::ctor_i8_array_ref(
            sourc_file_map_scope,
            rt::EMPTY.as_ptr() as *const [i8; 1],
        );
        let _sourc_file_map_scope = rt::guard(sourc_file_map_scope);
        rt::local!(request, Request<DocumentSymbolParams>);
        Request::<DocumentSymbolParams>::ls_ctor_82f66(request);
        let _request = rt::guard(request);
        Request::<DocumentSymbolParams>::ls_set_id_i32_afc97(request, 42);
        {
            rt::temp!(t_1, basic_string<i8>);
            <basic_string<i8>>::ctor_0(t_1.p(), c"textDocument/documentSymbol".as_ptr(), rt::zeroed!(allocator<i8>));
            Request::<DocumentSymbolParams>::ls_set_method_string_ref_8d63d(request, t_1.live());
        }
        {
            let mut t_3 = rt::room!(DocumentSymbolParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            rt::temp!(t_4, basic_string<i8>);
            Request::<DocumentSymbolParams>::ls_params_e6254(&raw mut t_3, request);
            DocumentSymbolParams::textDocument(&raw mut t_2, &raw mut t_3);
            <basic_string<i8>>::ctor_0(t_4.p(), c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>));
            TextDocumentIdentifier::set_uri(&raw mut t_2, t_4.live());
        }
        let mut writer_called = false;
        {
            rt::temp!(t_5, JsonValue);
            rt::temp!(t_6, __Cr_function_703b7<*const __policy_storage, *mut JsonValue>);
            JsonValue::ctor_JsonValue_ref(t_5.p(), Message::GetJsonValue(request as *mut Message));
            HandleMessage(t_5.live(), {
                __Cr_function_703b7::<*const __policy_storage, *mut JsonValue>::__Cr_ctor_Lambda_void_Lambda_647_5d516(
                    t_6.p(),
                    LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_TestBody_Lambda {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_6.live()
            });
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(writer_called),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(
                        t_7,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_7.p(),
                    );
                    let a_8 = t_7.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_test_info_() {
    *LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_fcb2_cfcb2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NoSymbolsSendsEmptyResponse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    223,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                223,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                223,
            ),
            __Cr_unique_ptr_fcb2_cfcb2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test>>(
                    TestFactoryImpl::<LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test>::internal_new_588de(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_TestBody_Lambda {
    pub writer_called: *mut bool,
}

impl LanguageServerMessage_NoSymbolsSendsEmptyResponse_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::local!(response, DocumentSymbolResponse);
        {
            rt::temp!(t_1, JsonValue);
            JsonValue::ctor_JsonValue_ref(t_1.p(), raw_response);
            DocumentSymbolResponse::ctor_JsonValue(response, t_1.live());
        }
        let _response = rt::guard(response);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"42".as_ptr(),
                &DocumentSymbolResponse::id(response),
                &42,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_2,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_4, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_2.p(),
                    );
                    let a_3 = t_2.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"response.result_size()".as_ptr(),
                c"static_cast<size_t>(0)".as_ptr(),
                &DocumentSymbolResponse::result_size(response),
                &0,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(
                        t_5,
                        crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message
                    );
                    rt::temp!(t_7, AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::ctor(
                        t_5.p(),
                    );
                    let a_6 = t_5.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        *(*this).writer_called = true;
    }
}
