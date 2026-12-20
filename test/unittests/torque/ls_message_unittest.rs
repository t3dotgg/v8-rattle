// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-message-unittest.cc

use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    UniquePtrLanguageServerMessageCleanCompileSendsNoDiagnosticsTest,
    UniquePtrLanguageServerMessageCompilationErrorSendsDiagnosticsTest,
    UniquePtrLanguageServerMessageGotoDefinitionTest, UniquePtrLanguageServerMessageGotoDefinitionUnkownFileTest,
    UniquePtrLanguageServerMessageInitializeRequestTest, UniquePtrLanguageServerMessageLintErrorSendsDiagnosticsTest,
    UniquePtrLanguageServerMessageNoSymbolsSendsEmptyResponseTest,
    UniquePtrLanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest, allocator, make_unique,
};
use crate::lib::optional::OptionalSourceFileMap;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::type_traits::CallWithCompiledWasmModule;
use crate::lib::vector::vector;
use crate::src::base::contextual::{
    ContextualVariable, ContextualVariableScope, ContextualVariableScopeDiagnosticsFiles,
    ContextualVariableScopeTorqueMessages, ContextualVariableTorqueMessages,
};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::{
    BaseJsonAccessor, Diagnostic, DiagnosticSeverity, DidChangeWatchedFilesRegistrationOptions, DocumentSymbolParams,
    DocumentSymbolRequest, DocumentSymbolResponse, GotoDefinitionRequest, GotoDefinitionResponse, InitializeParams,
    InitializeRequest, InitializeResponse, InitializeResult, JsonPosition, Location, Message,
    PublishDiagnosticsNotification, PublishDiagnosticsParams, Range, Registration, RegistrationParams,
    RegistrationRequest, Request, ServerCapabilities, TextDocumentIdentifier, TextDocumentPositionParams,
};
use crate::src::torque::ls::message_handler::{compilation_finished, handle_message};
use crate::src::torque::server_data::LanguageServerData;
use crate::src::torque::source_positions::{LineAndColumn, SourceFileMap, SourcePosition};
use crate::src::torque::torque_compiler::TorqueCompilerResult;
use crate::src::torque::utils::{MessageBuilder, TorqueMessage, error};
use crate::test_::unittests::copies::src::torque::utils::lint;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_usize_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageInitializeRequestTest {
    pub base: Test,
}

impl LanguageServerMessageInitializeRequestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(request = InitializeRequest::construct());
        InitializeRequest::set_id(request, 5);
        InitializeRequest::set_method(
            request,
            &rt::scoped(string::with_s(c"initialize".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut t = rt::room!(InitializeParams);
            InitializeRequest::params(&raw mut t, request);
        }
        let mut writer_called = false;
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            *t.p() = JsonValue::new_move(Message::get_json_value(request as *mut Message));
            handle_message(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageInitializeRequestTestTestBodyClosure,
                >(
                    t_2.p(),
                    LanguageServerMessageInitializeRequestTestTestBodyClosure { writer_called: &raw mut writer_called },
                );
                t_2.live()
            });
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(writer_called),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        35,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InitializeRequest".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 17)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 17), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 17), UniquePtrLanguageServerMessageInitializeRequestTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LanguageServerMessageInitializeRequestTest>, UniquePtrLanguageServerMessageInitializeRequestTest>(TestFactoryImpl::<LanguageServerMessageInitializeRequestTest>::new_language_server_message_initialize_request_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageInitializeRequestTestTestBodyClosure {
    pub writer_called: *mut bool,
}

impl LanguageServerMessageInitializeRequestTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::scoped!(
            InitializeResponse,
            response = InitializeResponse::new(&mut rt::scoped(JsonValue::new_move(raw_response)).0)
        );
        // Check that the response id matches up with the request id, and that
        // the language server signals its support for definitions.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"5".as_ptr(),
                &InitializeResponse::id(&raw const response),
                &5,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(InitializeResult);
                    let mut t_2 = rt::room!(ServerCapabilities);
                    InitializeResponse::result(&raw mut t, &raw mut response);
                    InitializeResult::capabilities(&raw mut t_2, &raw mut t);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ServerCapabilities::definition_provider(
                            &raw mut t_2,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        30,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.result().capabilities().definitionProvider()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(InitializeResult);
                    let mut t_2 = rt::room!(ServerCapabilities);
                    InitializeResponse::result(&raw mut t, &raw mut response);
                    InitializeResult::capabilities(&raw mut t_2, &raw mut t);
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(ServerCapabilities::document_symbol_provider(
                            &raw mut t_2,
                        )),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        31,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.result().capabilities().documentSymbolProvider()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

impl LanguageServerMessageInitializeRequestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LANGUAGE_SERVER_MESSAGE_INITIALIZE_REQUEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageInitializeRequestTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerMessageInitializeRequestTest),
    pub delete: unsafe fn(*mut LanguageServerMessageInitializeRequestTest),
    pub set_up: unsafe fn(*mut LanguageServerMessageInitializeRequestTest),
    pub tear_down: unsafe fn(*mut LanguageServerMessageInitializeRequestTest),
    pub test_body: unsafe fn(*mut LanguageServerMessageInitializeRequestTest),
    pub setup: unsafe fn(*mut LanguageServerMessageInitializeRequestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_MESSAGE_INITIALIZE_REQUEST_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessageInitializeRequestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessageInitializeRequestTestVtable {
        destroy: LanguageServerMessageInitializeRequestTest::destroy,
        delete: |p0| unsafe {
            LanguageServerMessageInitializeRequestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerMessageInitializeRequestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(LanguageServerMessageInitializeRequestTestTestBodyClosure as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_response: *mut JsonValue) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest {
    pub base: Test,
}

impl LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(notification = Request::<bool>::construct());
        Request::<bool>::set_method(
            notification,
            &rt::scoped(string::with_s(c"initialized".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        let mut writer_called = false;
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            *t.p() = JsonValue::new_move(Message::get_json_value(notification as *mut Message));
            handle_message(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
                >(
                    t_2.p(),
                    LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_2.live()
            });
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(writer_called),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        61,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_MESSAGE_REGISTER_DYNAMIC_CAPABILITIES_AFTER_INITIALIZED_NOTIFICATION_TEST_TEST_INFO:
    rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_message_register_dynamic_capabilities_after_initialized_notification_test_test_info()
 {
    *LANGUAGE_SERVER_MESSAGE_REGISTER_DYNAMIC_CAPABILITIES_AFTER_INITIALIZED_NOTIFICATION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"RegisterDynamicCapabilitiesAfterInitializedNotification".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 39)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 39), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 39), UniquePtrLanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest>, UniquePtrLanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest>(TestFactoryImpl::<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest>::new_language_server_message_register_dynamic_capabilities_after_initialized_notification_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure {
    pub writer_called: *mut bool,
}

impl LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_request: *mut JsonValue) {
        rt::scoped!(
            RegistrationRequest,
            request = RegistrationRequest::new(&mut rt::scoped(JsonValue::new_move(raw_request)).0)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 26]>(
                &raw mut gtest_ar,
                c"request.method()".as_ptr(),
                c"\"client/registerCapability\"".as_ptr(),
                RegistrationRequest::method(&raw const request),
                rt::literal(b"client/registerCapability\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(RegistrationParams);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"request.params().registrations_size()".as_ptr(),
                    c"(size_t)1".as_ptr(),
                    &RegistrationParams::registrations_size({
                        RegistrationRequest::params(&raw mut t, &raw mut request);
                        &raw mut t
                    }),
                    &1,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut registration = rt::room!(Registration);
        {
            let mut t = rt::room!(RegistrationParams);
            RegistrationRequest::params(&raw mut t, &raw mut request);
            RegistrationParams::registrations(&raw mut registration, &raw mut t, 0);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 32]>(
                &raw mut gtest_ar,
                c"registration.method()".as_ptr(),
                c"\"workspace/didChangeWatchedFiles\"".as_ptr(),
                Registration::method(&raw const registration),
                rt::literal(b"workspace/didChangeWatchedFiles\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut options = rt::room!(DidChangeWatchedFilesRegistrationOptions);
        Registration::register_options(&raw mut options, &raw mut registration);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"options.watchers_size()".as_ptr(),
                c"(size_t)1".as_ptr(),
                &DidChangeWatchedFilesRegistrationOptions::watchers_size(&raw mut options),
                &1,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        *(*this).writer_called = true;
    }
}

impl LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(
            LANGUAGE_SERVER_MESSAGE_REGISTER_DYNAMIC_CAPABILITIES_AFTER_INITIALIZED_NOTIFICATION_TEST_VTABLE
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest),
    pub delete: unsafe fn(*mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest),
    pub set_up: unsafe fn(*mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest),
    pub tear_down: unsafe fn(*mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest),
    pub test_body: unsafe fn(*mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest),
    pub setup: unsafe fn(
        *mut LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_MESSAGE_REGISTER_DYNAMIC_CAPABILITIES_AFTER_INITIALIZED_NOTIFICATION_TEST_VTABLE: rt::Const<
    (rt::VTable<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestVtable {
        destroy: LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest::destroy,
        delete: |p0| unsafe {
            LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_request: *mut JsonValue) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionUnkownFileTest {
    pub base: Test,
}

impl LanguageServerMessageGotoDefinitionUnkownFileTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            source_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        rt::object!(request = GotoDefinitionRequest::construct());
        GotoDefinitionRequest::set_id(request, 42);
        GotoDefinitionRequest::set_method(
            request,
            &rt::scoped(string::with_s(c"textDocument/definition".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            GotoDefinitionRequest::params(&raw mut t, request);
            TextDocumentPositionParams::text_document(&raw mut t_2, &raw mut t);
            TextDocumentIdentifier::set_uri(
                &raw mut t_2,
                &rt::scoped(string::with_s(c"file:///unknown.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        let mut writer_called = false;
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            *t.p() = JsonValue::new_move(Message::get_json_value(request as *mut Message));
            handle_message(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure,
                >(
                    t_2.p(),
                    LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_2.live()
            });
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(writer_called),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        80,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_UNKOWN_FILE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_goto_definition_unkown_file_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_UNKOWN_FILE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GotoDefinitionUnkownFile".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 64)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 64), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 64), UniquePtrLanguageServerMessageGotoDefinitionUnkownFileTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LanguageServerMessageGotoDefinitionUnkownFileTest>, UniquePtrLanguageServerMessageGotoDefinitionUnkownFileTest>(TestFactoryImpl::<LanguageServerMessageGotoDefinitionUnkownFileTest>::new_language_server_message_goto_definition_unkown_file_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure {
    pub writer_called: *mut bool,
}

impl LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::scoped!(
            GotoDefinitionResponse,
            response = GotoDefinitionResponse::new(&mut rt::scoped(JsonValue::new_move(raw_response)).0)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"42".as_ptr(),
                &GotoDefinitionResponse::id(&raw const response),
                &42,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseJsonAccessor::is_null(
                        &raw const response.base.base,
                        &rt::scoped(string::with_s(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        76,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.IsNull(\"result\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

impl LanguageServerMessageGotoDefinitionUnkownFileTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_UNKOWN_FILE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionUnkownFileTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerMessageGotoDefinitionUnkownFileTest),
    pub delete: unsafe fn(*mut LanguageServerMessageGotoDefinitionUnkownFileTest),
    pub set_up: unsafe fn(*mut LanguageServerMessageGotoDefinitionUnkownFileTest),
    pub tear_down: unsafe fn(*mut LanguageServerMessageGotoDefinitionUnkownFileTest),
    pub test_body: unsafe fn(*mut LanguageServerMessageGotoDefinitionUnkownFileTest),
    pub setup: unsafe fn(*mut LanguageServerMessageGotoDefinitionUnkownFileTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_UNKOWN_FILE_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessageGotoDefinitionUnkownFileTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessageGotoDefinitionUnkownFileTestVtable {
        destroy: LanguageServerMessageGotoDefinitionUnkownFileTest::destroy,
        delete: |p0| unsafe {
            LanguageServerMessageGotoDefinitionUnkownFileTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerMessageGotoDefinitionUnkownFileTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_response: *mut JsonValue) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionTest {
    pub base: Test,
}

impl LanguageServerMessageGotoDefinitionTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            source_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        let test_id = SourceFileMap::add_source(
            &mut rt::scoped(string::with_s(c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        let definition_id = SourceFileMap::add_source(
            &mut rt::scoped(string::with_s(c"file://base.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        rt::object!(
            server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2()
        );
        LanguageServerData::add_definition(
            SourcePosition {
                source: test_id,
                start: LineAndColumn::with_unknown_offset(1, 0),
                end: LineAndColumn::with_unknown_offset(1, 10),
            },
            SourcePosition {
                source: definition_id,
                start: LineAndColumn::with_unknown_offset(4, 1),
                end: LineAndColumn::with_unknown_offset(4, 5),
            },
        );
        // First, check an unknown definition. The result must be null.
        rt::object!(request = GotoDefinitionRequest::construct());
        GotoDefinitionRequest::set_id(request, 42);
        GotoDefinitionRequest::set_method(
            request,
            &rt::scoped(string::with_s(c"textDocument/definition".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            GotoDefinitionRequest::params(&raw mut t, request);
            TextDocumentPositionParams::text_document(&raw mut t_2, &raw mut t);
            TextDocumentIdentifier::set_uri(
                &raw mut t_2,
                &rt::scoped(string::with_s(c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(JsonPosition);
            GotoDefinitionRequest::params(&raw mut t, request);
            TextDocumentPositionParams::position(&raw mut t_2, &raw mut t);
            JsonPosition::set_line(&raw mut t_2, 2);
        }
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(JsonPosition);
            GotoDefinitionRequest::params(&raw mut t, request);
            TextDocumentPositionParams::position(&raw mut t_2, &raw mut t);
            JsonPosition::set_character(&raw mut t_2, 0);
        }
        let mut writer_called = false;
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            *t.p() = JsonValue::new_move(Message::get_json_value(request as *mut Message));
            handle_message(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageGotoDefinitionTestTestBodyClosure,
                >(
                    t_2.p(),
                    LanguageServerMessageGotoDefinitionTestTestBodyClosure { writer_called: &raw mut writer_called },
                );
                t_2.live()
            });
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(writer_called),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        111,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        // Second, check a known defintion.
        {
            rt::temp!(t, GotoDefinitionRequest);
            GotoDefinitionRequest::construct(t.p());
            GotoDefinitionRequest::assign_move(request, t.live());
        }
        GotoDefinitionRequest::set_id(request, 43);
        GotoDefinitionRequest::set_method(
            request,
            &rt::scoped(string::with_s(c"textDocument/definition".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            GotoDefinitionRequest::params(&raw mut t, request);
            TextDocumentPositionParams::text_document(&raw mut t_2, &raw mut t);
            TextDocumentIdentifier::set_uri(
                &raw mut t_2,
                &rt::scoped(string::with_s(c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(JsonPosition);
            GotoDefinitionRequest::params(&raw mut t, request);
            TextDocumentPositionParams::position(&raw mut t_2, &raw mut t);
            JsonPosition::set_line(&raw mut t_2, 1);
        }
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(JsonPosition);
            GotoDefinitionRequest::params(&raw mut t, request);
            TextDocumentPositionParams::position(&raw mut t_2, &raw mut t);
            JsonPosition::set_character(&raw mut t_2, 5);
        }
        writer_called = false;
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            *t.p() = JsonValue::new_move(Message::get_json_value(request as *mut Message));
            handle_message(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageGotoDefinitionTestTestBodyClosure_2,
                >(
                    t_2.p(),
                    LanguageServerMessageGotoDefinitionTestTestBodyClosure_2 { writer_called: &raw mut writer_called },
                );
                t_2.live()
            });
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(writer_called),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        136,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_language_server_message_goto_definition_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GotoDefinition".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 83)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 83), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 83), UniquePtrLanguageServerMessageGotoDefinitionTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LanguageServerMessageGotoDefinitionTest>, UniquePtrLanguageServerMessageGotoDefinitionTest>(TestFactoryImpl::<LanguageServerMessageGotoDefinitionTest>::new_language_server_message_goto_definition_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionTestTestBodyClosure {
    pub writer_called: *mut bool,
}

impl LanguageServerMessageGotoDefinitionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::scoped!(
            GotoDefinitionResponse,
            response = GotoDefinitionResponse::new(&mut rt::scoped(JsonValue::new_move(raw_response)).0)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"42".as_ptr(),
                &GotoDefinitionResponse::id(&raw const response),
                &42,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseJsonAccessor::is_null(
                        &raw const response.base.base,
                        &rt::scoped(string::with_s(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        107,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.IsNull(\"result\")".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionTestTestBodyClosure_2 {
    pub writer_called: *mut bool,
}

impl LanguageServerMessageGotoDefinitionTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::scoped!(
            GotoDefinitionResponse,
            response = GotoDefinitionResponse::new(&mut rt::scoped(JsonValue::new_move(raw_response)).0)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"43".as_ptr(),
                &GotoDefinitionResponse::id(&raw const response),
                &43,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseJsonAccessor::is_null(
                        &raw const response.base.base,
                        &rt::scoped(string::with_s(c"result".as_ptr(), rt::zeroed!(allocator<i8>))).0
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        125,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"response.IsNull(\"result\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        let mut location = rt::room!(Location);
        GotoDefinitionResponse::result(&raw mut location, &raw mut response);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 15]>(
                &raw mut gtest_ar,
                c"location.uri()".as_ptr(),
                c"\"file://base.tq\"".as_ptr(),
                Location::uri(&raw const location),
                rt::literal(b"file://base.tq\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Range);
                let mut t_2 = rt::room!(JsonPosition);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"location.range().start().line()".as_ptr(),
                    c"4".as_ptr(),
                    &JsonPosition::line({
                        Location::range(&raw mut t, &raw mut location);
                        Range::start(&raw mut t_2, &raw mut t);
                        &raw mut t_2
                    }),
                    &4,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Range);
                let mut t_2 = rt::room!(JsonPosition);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"location.range().start().character()".as_ptr(),
                    c"1".as_ptr(),
                    &JsonPosition::character({
                        Location::range(&raw mut t, &raw mut location);
                        Range::start(&raw mut t_2, &raw mut t);
                        &raw mut t_2
                    }),
                    &1,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Range);
                let mut t_2 = rt::room!(JsonPosition);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"location.range().end().line()".as_ptr(),
                    c"4".as_ptr(),
                    &JsonPosition::line({
                        Location::range(&raw mut t, &raw mut location);
                        Range::end(&raw mut t_2, &raw mut t);
                        &raw mut t_2
                    }),
                    &4,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Range);
                let mut t_2 = rt::room!(JsonPosition);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"location.range().end().character()".as_ptr(),
                    c"5".as_ptr(),
                    &JsonPosition::character({
                        Location::range(&raw mut t, &raw mut location);
                        Range::end(&raw mut t_2, &raw mut t);
                        &raw mut t_2
                    }),
                    &5,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

impl LanguageServerMessageGotoDefinitionTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerMessageGotoDefinitionTest),
    pub delete: unsafe fn(*mut LanguageServerMessageGotoDefinitionTest),
    pub set_up: unsafe fn(*mut LanguageServerMessageGotoDefinitionTest),
    pub tear_down: unsafe fn(*mut LanguageServerMessageGotoDefinitionTest),
    pub test_body: unsafe fn(*mut LanguageServerMessageGotoDefinitionTest),
    pub setup: unsafe fn(*mut LanguageServerMessageGotoDefinitionTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessageGotoDefinitionTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessageGotoDefinitionTestVtable {
        destroy: LanguageServerMessageGotoDefinitionTest::destroy,
        delete: |p0| unsafe {
            LanguageServerMessageGotoDefinitionTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerMessageGotoDefinitionTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(LanguageServerMessageGotoDefinitionTestTestBodyClosure as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_response: *mut JsonValue) = Self::call);
rt::forward!(LanguageServerMessageGotoDefinitionTestTestBodyClosure_2 as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_response: *mut JsonValue) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCompilationErrorSendsDiagnosticsTest {
    pub base: Test,
}

impl LanguageServerMessageCompilationErrorSendsDiagnosticsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(diagnostic_files_scope = ContextualVariableScopeDiagnosticsFiles::construct_3());
        rt::object!(
            server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2()
        );
        rt::object!(messages_scope = ContextualVariableScopeTorqueMessages::construct_3());
        rt::object!(
            source_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        rt::object!(result = TorqueCompilerResult::construct());
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 27], *const [i8; 27]>(t.p(), rt::literal(b"compilation failed somehow\0"));
            t.live();
        }
        vector::<TorqueMessage, allocator<TorqueMessage>>::assign_move_move(
            &raw mut (*result).messages,
            ContextualVariableTorqueMessages::get(),
        );
        OptionalSourceFileMap::assign_v_ref(
            &raw mut (*result).source_file_map,
            ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
        );
        let mut writer_called = false;
        {
            rt::temp!(t, TorqueCompilerResult);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            TorqueCompilerResult::construct_move(t.p(), result);
            compilation_finished(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure,
                >(
                    t_2.p(),
                    LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_2.live()
            });
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(writer_called),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        165,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_MESSAGE_COMPILATION_ERROR_SENDS_DIAGNOSTICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_compilation_error_sends_diagnostics_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_COMPILATION_ERROR_SENDS_DIAGNOSTICS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"CompilationErrorSendsDiagnostics".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 139)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 139), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 139), UniquePtrLanguageServerMessageCompilationErrorSendsDiagnosticsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LanguageServerMessageCompilationErrorSendsDiagnosticsTest>, UniquePtrLanguageServerMessageCompilationErrorSendsDiagnosticsTest>(TestFactoryImpl::<LanguageServerMessageCompilationErrorSendsDiagnosticsTest>::new_language_server_message_compilation_error_sends_diagnostics_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure {
    pub writer_called: *mut bool,
}

impl LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::scoped!(
            PublishDiagnosticsNotification,
            notification = PublishDiagnosticsNotification::new(&mut rt::scoped(JsonValue::new_move(raw_response)).0)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 32]>(
                &raw mut gtest_ar,
                c"notification.method()".as_ptr(),
                c"\"textDocument/publishDiagnostics\"".as_ptr(),
                PublishDiagnosticsNotification::method(&raw const notification),
                rt::literal(b"textDocument/publishDiagnostics\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        154,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseJsonAccessor::is_null(
                        &raw const notification.base.base,
                        &rt::scoped(string::with_s(c"params".as_ptr(), rt::zeroed!(allocator<i8>))).0
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        155,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"notification.IsNull(\"params\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(PublishDiagnosticsParams);
                EqHelper::compare::<string, [i8; 10]>(
                    &raw mut gtest_ar,
                    c"notification.params().uri()".as_ptr(),
                    c"\"<unknown>\"".as_ptr(),
                    PublishDiagnosticsParams::uri({
                        PublishDiagnosticsNotification::params(&raw mut t, &raw mut notification);
                        &raw mut t
                    }),
                    rt::literal(b"<unknown>\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(PublishDiagnosticsParams);
                cmp_helper_gt_usize_usize(
                    &raw mut gtest_ar,
                    c"notification.params().diagnostics_size()".as_ptr(),
                    c"static_cast<size_t>(0)".as_ptr(),
                    &PublishDiagnosticsParams::diagnostics_size({
                        PublishDiagnosticsNotification::params(&raw mut t, &raw mut notification);
                        &raw mut t
                    }),
                    &0,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut diagnostic = rt::room!(Diagnostic);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsNotification::params(&raw mut t, &raw mut notification);
            PublishDiagnosticsParams::diagnostics(&raw mut diagnostic, &raw mut t, 0);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, DiagnosticSeverity>(
                &raw mut gtest_ar,
                c"diagnostic.severity()".as_ptr(),
                c"Diagnostic::kError".as_ptr(),
                &Diagnostic::severity(&raw const diagnostic),
                &Diagnostic::ERROR,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 27]>(
                &raw mut gtest_ar,
                c"diagnostic.message()".as_ptr(),
                c"\"compilation failed somehow\"".as_ptr(),
                Diagnostic::message(&raw const diagnostic),
                rt::literal(b"compilation failed somehow\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

impl LanguageServerMessageCompilationErrorSendsDiagnosticsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LANGUAGE_SERVER_MESSAGE_COMPILATION_ERROR_SENDS_DIAGNOSTICS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCompilationErrorSendsDiagnosticsTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerMessageCompilationErrorSendsDiagnosticsTest),
    pub delete: unsafe fn(*mut LanguageServerMessageCompilationErrorSendsDiagnosticsTest),
    pub set_up: unsafe fn(*mut LanguageServerMessageCompilationErrorSendsDiagnosticsTest),
    pub tear_down: unsafe fn(*mut LanguageServerMessageCompilationErrorSendsDiagnosticsTest),
    pub test_body: unsafe fn(*mut LanguageServerMessageCompilationErrorSendsDiagnosticsTest),
    pub setup:
        unsafe fn(*mut LanguageServerMessageCompilationErrorSendsDiagnosticsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_MESSAGE_COMPILATION_ERROR_SENDS_DIAGNOSTICS_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessageCompilationErrorSendsDiagnosticsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessageCompilationErrorSendsDiagnosticsTestVtable {
        destroy: LanguageServerMessageCompilationErrorSendsDiagnosticsTest::destroy,
        delete: |p0| unsafe {
            LanguageServerMessageCompilationErrorSendsDiagnosticsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerMessageCompilationErrorSendsDiagnosticsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_response: *mut JsonValue) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageLintErrorSendsDiagnosticsTest {
    pub base: Test,
}

impl LanguageServerMessageLintErrorSendsDiagnosticsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(diagnostic_files_scope = ContextualVariableScopeDiagnosticsFiles::construct_3());
        rt::object!(messages_scope = ContextualVariableScopeTorqueMessages::construct_3());
        rt::object!(
            server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2()
        );
        rt::object!(
            sourc_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        let test_id = SourceFileMap::add_source(
            &mut rt::scoped(string::with_s(c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        // No compilation errors but two lint warnings.
        let pos1 = SourcePosition {
            source: test_id,
            start: LineAndColumn::with_unknown_offset(0, 0),
            end: LineAndColumn::with_unknown_offset(0, 1),
        };
        let pos2 = SourcePosition {
            source: test_id,
            start: LineAndColumn::with_unknown_offset(1, 0),
            end: LineAndColumn::with_unknown_offset(1, 1),
        };
        {
            rt::temp!(t, MessageBuilder);
            lint(t.p(), rt::literal(b"lint error 1\0"));
            MessageBuilder::position(t.live(), pos1);
        }
        {
            rt::temp!(t, MessageBuilder);
            lint(t.p(), rt::literal(b"lint error 2\0"));
            MessageBuilder::position(t.live(), pos2);
        }
        rt::object!(result = TorqueCompilerResult::construct());
        vector::<TorqueMessage, allocator<TorqueMessage>>::assign_move_move(
            &raw mut (*result).messages,
            ContextualVariableTorqueMessages::get(),
        );
        OptionalSourceFileMap::assign_v_ref(
            &raw mut (*result).source_file_map,
            ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
        );
        let mut writer_called = false;
        {
            rt::temp!(t, TorqueCompilerResult);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            TorqueCompilerResult::construct_move(t.p(), result);
            compilation_finished(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure,
                >(
                    t_2.p(),
                    LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_2.live()
            });
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(writer_called),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        208,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_MESSAGE_LINT_ERROR_SENDS_DIAGNOSTICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_lint_error_sends_diagnostics_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_LINT_ERROR_SENDS_DIAGNOSTICS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"LintErrorSendsDiagnostics".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 168)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 168), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(), 168), UniquePtrLanguageServerMessageLintErrorSendsDiagnosticsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<LanguageServerMessageLintErrorSendsDiagnosticsTest>, UniquePtrLanguageServerMessageLintErrorSendsDiagnosticsTest>(TestFactoryImpl::<LanguageServerMessageLintErrorSendsDiagnosticsTest>::new_language_server_message_lint_error_sends_diagnostics_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure {
    pub writer_called: *mut bool,
}

impl LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::scoped!(
            PublishDiagnosticsNotification,
            notification = PublishDiagnosticsNotification::new(&mut rt::scoped(JsonValue::new_move(raw_response)).0)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 32]>(
                &raw mut gtest_ar,
                c"notification.method()".as_ptr(),
                c"\"textDocument/publishDiagnostics\"".as_ptr(),
                PublishDiagnosticsNotification::method(&raw const notification),
                rt::literal(b"textDocument/publishDiagnostics\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        193,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(BaseJsonAccessor::is_null(
                        &raw const notification.base.base,
                        &rt::scoped(string::with_s(c"params".as_ptr(), rt::zeroed!(allocator<i8>))).0
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        194,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"notification.IsNull(\"params\")".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(PublishDiagnosticsParams);
                EqHelper::compare::<string, [i8; 15]>(
                    &raw mut gtest_ar,
                    c"notification.params().uri()".as_ptr(),
                    c"\"file://test.tq\"".as_ptr(),
                    PublishDiagnosticsParams::uri({
                        PublishDiagnosticsNotification::params(&raw mut t, &raw mut notification);
                        &raw mut t
                    }),
                    rt::literal(b"file://test.tq\0"),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        195,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(PublishDiagnosticsParams);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"notification.params().diagnostics_size()".as_ptr(),
                    c"static_cast<size_t>(2)".as_ptr(),
                    &PublishDiagnosticsParams::diagnostics_size({
                        PublishDiagnosticsNotification::params(&raw mut t, &raw mut notification);
                        &raw mut t
                    }),
                    &2,
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        let mut diagnostic1 = rt::room!(Diagnostic);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsNotification::params(&raw mut t, &raw mut notification);
            PublishDiagnosticsParams::diagnostics(&raw mut diagnostic1, &raw mut t, 0);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, DiagnosticSeverity>(
                &raw mut gtest_ar,
                c"diagnostic1.severity()".as_ptr(),
                c"Diagnostic::kWarning".as_ptr(),
                &Diagnostic::severity(&raw const diagnostic1),
                &Diagnostic::WARNING,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 13]>(
                &raw mut gtest_ar,
                c"diagnostic1.message()".as_ptr(),
                c"\"lint error 1\"".as_ptr(),
                Diagnostic::message(&raw const diagnostic1),
                rt::literal(b"lint error 1\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut diagnostic2 = rt::room!(Diagnostic);
        {
            let mut t = rt::room!(PublishDiagnosticsParams);
            PublishDiagnosticsNotification::params(&raw mut t, &raw mut notification);
            PublishDiagnosticsParams::diagnostics(&raw mut diagnostic2, &raw mut t, 1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, DiagnosticSeverity>(
                &raw mut gtest_ar,
                c"diagnostic2.severity()".as_ptr(),
                c"Diagnostic::kWarning".as_ptr(),
                &Diagnostic::severity(&raw const diagnostic2),
                &Diagnostic::WARNING,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string, [i8; 13]>(
                &raw mut gtest_ar,
                c"diagnostic2.message()".as_ptr(),
                c"\"lint error 2\"".as_ptr(),
                Diagnostic::message(&raw const diagnostic2),
                rt::literal(b"lint error 2\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        204,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

impl LanguageServerMessageLintErrorSendsDiagnosticsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LANGUAGE_SERVER_MESSAGE_LINT_ERROR_SENDS_DIAGNOSTICS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageLintErrorSendsDiagnosticsTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerMessageLintErrorSendsDiagnosticsTest),
    pub delete: unsafe fn(*mut LanguageServerMessageLintErrorSendsDiagnosticsTest),
    pub set_up: unsafe fn(*mut LanguageServerMessageLintErrorSendsDiagnosticsTest),
    pub tear_down: unsafe fn(*mut LanguageServerMessageLintErrorSendsDiagnosticsTest),
    pub test_body: unsafe fn(*mut LanguageServerMessageLintErrorSendsDiagnosticsTest),
    pub setup: unsafe fn(*mut LanguageServerMessageLintErrorSendsDiagnosticsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_MESSAGE_LINT_ERROR_SENDS_DIAGNOSTICS_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessageLintErrorSendsDiagnosticsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessageLintErrorSendsDiagnosticsTestVtable {
        destroy: LanguageServerMessageLintErrorSendsDiagnosticsTest::destroy,
        delete: |p0| unsafe {
            LanguageServerMessageLintErrorSendsDiagnosticsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerMessageLintErrorSendsDiagnosticsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_response: *mut JsonValue) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCleanCompileSendsNoDiagnosticsTest {
    pub base: Test,
}

impl LanguageServerMessageCleanCompileSendsNoDiagnosticsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2()
        );
        rt::object!(
            sourc_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        rt::object!(result = TorqueCompilerResult::construct());
        OptionalSourceFileMap::assign_v_ref(
            &raw mut (*result).source_file_map,
            ContextualVariable::<SourceFileMap, SourceFileMap>::get(),
        );
        {
            rt::temp!(t, TorqueCompilerResult);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            TorqueCompilerResult::construct_move(t.p(), result);
            compilation_finished(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure,
                >(
                    t_2.p(), LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure { _empty: 0 }
                );
                t_2.live()
            });
        }
    }
}

pub static LANGUAGE_SERVER_MESSAGE_CLEAN_COMPILE_SENDS_NO_DIAGNOSTICS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_clean_compile_sends_no_diagnostics_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_CLEAN_COMPILE_SENDS_NO_DIAGNOSTICS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"CleanCompileSendsNoDiagnostics".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                211,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                211,
            ),
            UniquePtrLanguageServerMessageCleanCompileSendsNoDiagnosticsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<LanguageServerMessageCleanCompileSendsNoDiagnosticsTest>,
                    UniquePtrLanguageServerMessageCleanCompileSendsNoDiagnosticsTest,
                >(TestFactoryImpl::<
                    LanguageServerMessageCleanCompileSendsNoDiagnosticsTest,
                >::new_language_server_message_clean_compile_sends_no_diagnostics_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure {
    pub _empty: u8,
}

impl LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        {
            rt::temp!(t, gtest_message::Message);
            rt::temp!(t_2, AssertHelper);
            gtest_message::Message::construct(t.p());
            let a = gtest_message::Message::shl_i8_array::<29>(t.live(), rt::literal(b"Sending unexpected response!\0"))
                as *const gtest_message::Message;
            AssertHelper::construct(
                t_2.p(),
                TestPartResultType::FatalFailure,
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                219,
                c"Failed".as_ptr(),
            );
            AssertHelper::assign(t_2.live(), a);
        }
    }
}

impl LanguageServerMessageCleanCompileSendsNoDiagnosticsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LANGUAGE_SERVER_MESSAGE_CLEAN_COMPILE_SENDS_NO_DIAGNOSTICS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCleanCompileSendsNoDiagnosticsTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTest),
    pub delete: unsafe fn(*mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTest),
    pub set_up: unsafe fn(*mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTest),
    pub tear_down: unsafe fn(*mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTest),
    pub test_body: unsafe fn(*mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTest),
    pub setup:
        unsafe fn(*mut LanguageServerMessageCleanCompileSendsNoDiagnosticsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_MESSAGE_CLEAN_COMPILE_SENDS_NO_DIAGNOSTICS_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessageCleanCompileSendsNoDiagnosticsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessageCleanCompileSendsNoDiagnosticsTestVtable {
        destroy: LanguageServerMessageCleanCompileSendsNoDiagnosticsTest::destroy,
        delete: |p0| unsafe {
            LanguageServerMessageCleanCompileSendsNoDiagnosticsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerMessageCleanCompileSendsNoDiagnosticsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_response: *mut JsonValue) = Self::call);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageNoSymbolsSendsEmptyResponseTest {
    pub base: Test,
}

impl LanguageServerMessageNoSymbolsSendsEmptyResponseTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct_2()
        );
        rt::object!(
            sourc_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(
                rt::EMPTY.as_ptr() as *const [i8; 1]
            )
        );
        rt::object!(request = DocumentSymbolRequest::construct());
        DocumentSymbolRequest::set_id(request, 42);
        DocumentSymbolRequest::set_method(
            request,
            &rt::scoped(string::with_s(c"textDocument/documentSymbol".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
        {
            let mut t = rt::room!(DocumentSymbolParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            DocumentSymbolRequest::params(&raw mut t, request);
            DocumentSymbolParams::text_document(&raw mut t_2, &raw mut t);
            TextDocumentIdentifier::set_uri(
                &raw mut t_2,
                &rt::scoped(string::with_s(c"file://test.tq".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
        let mut writer_called = false;
        {
            rt::temp!(t, JsonValue);
            rt::temp!(t_2, function<*const __policy_storage, *mut JsonValue>);
            *t.p() = JsonValue::new_move(Message::get_json_value(request as *mut Message));
            handle_message(t.live(), {
                function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
                >(
                    t_2.p(),
                    LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure {
                        writer_called: &raw mut writer_called,
                    },
                );
                t_2.live()
            });
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(writer_called),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc"),
                        240,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"writer_called".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static LANGUAGE_SERVER_MESSAGE_NO_SYMBOLS_SENDS_EMPTY_RESPONSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_no_symbols_sends_empty_response_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_NO_SYMBOLS_SENDS_EMPTY_RESPONSE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"LanguageServerMessage".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"NoSymbolsSendsEmptyResponse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                223,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                223,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                223,
            ),
            UniquePtrLanguageServerMessageNoSymbolsSendsEmptyResponseTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<LanguageServerMessageNoSymbolsSendsEmptyResponseTest>,
                    UniquePtrLanguageServerMessageNoSymbolsSendsEmptyResponseTest,
                >(TestFactoryImpl::<
                    LanguageServerMessageNoSymbolsSendsEmptyResponseTest,
                >::new_language_server_message_no_symbols_sends_empty_response_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure {
    pub writer_called: *mut bool,
}

impl LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, raw_response: *mut JsonValue) {
        rt::scoped!(
            DocumentSymbolResponse,
            response = DocumentSymbolResponse::new(&mut rt::scoped(JsonValue::new_move(raw_response)).0)
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"response.id()".as_ptr(),
                c"42".as_ptr(),
                &DocumentSymbolResponse::id(&raw const response),
                &42,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"response.result_size()".as_ptr(),
                c"static_cast<size_t>(0)".as_ptr(),
                &DocumentSymbolResponse::result_size(&raw mut response),
                &0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, gtest_message::Message);
                    rt::temp!(t_2, AssertHelper);
                    gtest_message::Message::construct(t.p());
                    let a = t.live() as *const gtest_message::Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        *(*this).writer_called = true;
    }
}

impl LanguageServerMessageNoSymbolsSendsEmptyResponseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LANGUAGE_SERVER_MESSAGE_NO_SYMBOLS_SENDS_EMPTY_RESPONSE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageNoSymbolsSendsEmptyResponseTestVtable {
    pub destroy: unsafe fn(*mut LanguageServerMessageNoSymbolsSendsEmptyResponseTest),
    pub delete: unsafe fn(*mut LanguageServerMessageNoSymbolsSendsEmptyResponseTest),
    pub set_up: unsafe fn(*mut LanguageServerMessageNoSymbolsSendsEmptyResponseTest),
    pub tear_down: unsafe fn(*mut LanguageServerMessageNoSymbolsSendsEmptyResponseTest),
    pub test_body: unsafe fn(*mut LanguageServerMessageNoSymbolsSendsEmptyResponseTest),
    pub setup:
        unsafe fn(*mut LanguageServerMessageNoSymbolsSendsEmptyResponseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LANGUAGE_SERVER_MESSAGE_NO_SYMBOLS_SENDS_EMPTY_RESPONSE_TEST_VTABLE: rt::Const<(
    rt::VTable<LanguageServerMessageNoSymbolsSendsEmptyResponseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LanguageServerMessageNoSymbolsSendsEmptyResponseTestVtable {
        destroy: LanguageServerMessageNoSymbolsSendsEmptyResponseTest::destroy,
        delete: |p0| unsafe {
            LanguageServerMessageNoSymbolsSendsEmptyResponseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LanguageServerMessageNoSymbolsSendsEmptyResponseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure as CallWithCompiledWasmModule<JsonValue>: call(this: *const Self, raw_response: *mut JsonValue) = Self::call);
