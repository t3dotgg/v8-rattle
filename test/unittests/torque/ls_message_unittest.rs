// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/torque/ls-message-unittest.cc

use std::ptr;
use crate::lib::functional::{__policy_storage, function};
use crate::lib::memory::{
    UniquePtrLanguageServerMessageCleanCompileSendsNoDiagnosticsTest,
    UniquePtrLanguageServerMessageCompilationErrorSendsDiagnosticsTest,
    UniquePtrLanguageServerMessageGotoDefinitionTest, UniquePtrLanguageServerMessageGotoDefinitionUnkownFileTest,
    UniquePtrLanguageServerMessageInitializeRequestTest, UniquePtrLanguageServerMessageLintErrorSendsDiagnosticsTest,
    UniquePtrLanguageServerMessageNoSymbolsSendsEmptyResponseTest,
    UniquePtrLanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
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
use crate::src::torque::utils::{MessageBuilder, error_with_arg};
use crate::test_::unittests::copies::src::torque::utils::lint;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_gt_usize_usize;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_false, expect_eq,
    expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageInitializeRequestTest {
    pub base: Test,
}

rt::derives!(LanguageServerMessageInitializeRequestTest, base: Test);

impl LanguageServerMessageInitializeRequestTest {
    pub unsafe fn test_body(&self) {
        rt::object!(request = InitializeRequest::construct());
        request.set_id(5);
        request
            .set_method(Ptr::to(&mut rt::scoped(string::with_value(c"initialize".p(), rt::zeroed!(allocator<i8>))).0));
        {
            rt::local!(InitializeParams, mut t = request.params());
        }
        let mut writer_called = false;
        {
            rt::scoped!(JsonValue, t = JsonValue::new_move(Message::get_json_value(&*request)));
            rt::object!(
                function<*const __policy_storage, *mut JsonValue>,
                t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageInitializeRequestTestTestBodyClosure,
                >(LanguageServerMessageInitializeRequestTestTestBodyClosure {
                    writer_called: writer_called.p()
                })
            );
            handle_message(t.p(), t_2);
        }
        expect_true_2!(writer_called, c"../../test/unittests/torque/ls-message-unittest.cc", c"writer_called", 35);
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerMessage".p(), rt::zeroed!(allocator<i8>))).0), c"InitializeRequest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-message-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 17)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 17), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 17), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerMessageInitializeRequestTest>(TestFactoryImpl::<LanguageServerMessageInitializeRequestTest>::new_language_server_message_initialize_request_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageInitializeRequestTestTestBodyClosure {
    pub writer_called: Ptr<bool>,
}

impl LanguageServerMessageInitializeRequestTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, raw_response: Ptr<JsonValue>) {
        rt::scoped!(
            InitializeResponse,
            response = InitializeResponse::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_response)).0))
        );
        // Check that the response id matches up with the request id, and that
        // the language server signals its support for definitions.
        expect_eq!(
            Ptr::to(&mut response.id()),
            Ptr::to(&mut 5),
            i32,
            i32,
            c"response.id()",
            c"5",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            29
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(InitializeResult);
                    let mut t_2 = rt::room!(ServerCapabilities);
                    response.result(t.p());
                    t.capabilities(t_2.p());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t_2.definition_provider()),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                let a = string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"response.result().capabilities().definitionProvider()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        30,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = {
                    let mut t = rt::room!(InitializeResult);
                    let mut t_2 = rt::room!(ServerCapabilities);
                    response.result(t.p());
                    t.capabilities(t_2.p());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(t_2.document_symbol_provider()),
                        expected_result: true,
                    }
                }
            );
            if !gtest_are_.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                let a = string_view::of(c"../../test/unittests/torque/ls-message-unittest.cc");
                rt::object!(
                    string,
                    t_2 = get_bool_assertion_failure_message(
                        gtest_are_.assertion_result.p(),
                        c"response.result().capabilities().documentSymbolProvider()".p(),
                        c"false".p(),
                        c"true".p()
                    )
                );
                rt::object!(
                    t_3 = AssertHelper::construct_string_view(
                        TestPartResultType::NonFatalFailure,
                        a,
                        31,
                        t_2.to_basic_string_view()
                    )
                );
                t_3.assign(t);
            }
        }
        *self.writer_called.m() = true;
    }
}

impl LanguageServerMessageInitializeRequestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_MESSAGE_INITIALIZE_REQUEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerMessageInitializeRequestTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest {
    pub base: Test,
}

rt::derives!(LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest, base: Test);

impl LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest {
    pub unsafe fn test_body(&self) {
        rt::object!(notification = Request::<bool>::construct());
        notification
            .set_method(Ptr::to(&mut rt::scoped(string::with_value(c"initialized".p(), rt::zeroed!(allocator<i8>))).0));
        let mut writer_called = false;
        {
            rt::scoped!(JsonValue, t = JsonValue::new_move(notification.get_json_value()));
            rt::object!(
                function<*const __policy_storage, *mut JsonValue>,
                t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure,
                >(
                    LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure {
                        writer_called: writer_called.p()
                    }
                )
            );
            handle_message(t.p(), t_2);
        }
        expect_true_2!(writer_called, c"../../test/unittests/torque/ls-message-unittest.cc", c"writer_called", 61);
    }
}

pub static LANGUAGE_SERVER_MESSAGE_REGISTER_DYNAMIC_CAPABILITIES_AFTER_INITIALIZED_NOTIFICATION_TEST_TEST_INFO:
    rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_message_register_dynamic_capabilities_after_initialized_notification_test_test_info()
 {
    *LANGUAGE_SERVER_MESSAGE_REGISTER_DYNAMIC_CAPABILITIES_AFTER_INITIALIZED_NOTIFICATION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerMessage".p(), rt::zeroed!(allocator<i8>))).0), c"RegisterDynamicCapabilitiesAfterInitializedNotification".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-message-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 39)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 39), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 39), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest>(TestFactoryImpl::<LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest>::new_language_server_message_register_dynamic_capabilities_after_initialized_notification_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure {
    pub writer_called: Ptr<bool>,
}

impl LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, raw_request: Ptr<JsonValue>) {
        rt::scoped!(
            RegistrationRequest,
            request = RegistrationRequest::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_request)).0))
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 26], ()>(c"request.method()".p(), c"\"client/registerCapability\"".p(), request.method(), Ptr::new(rt::literal(b"client/registerCapability\0"))));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = gtest_message::Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                            48,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(RegistrationParams);
                request.params(t.p());
                EqHelper::compare::<_, usize, ()>(
                    gtest_ar.p(),
                    c"request.params().registrations_size()".p(),
                    c"(size_t)1".p(),
                    Ptr::to(&mut t.registrations_size()),
                    Ptr::to(&mut 1),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = gtest_message::Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                            49,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        let mut registration = rt::room!(Registration);
        {
            rt::local!(RegistrationParams, mut t = request.params());
            t.registrations(registration.p(), 0);
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 32], ()>(c"registration.method()".p(), c"\"workspace/didChangeWatchedFiles\"".p(), registration.method(), Ptr::new(rt::literal(b"workspace/didChangeWatchedFiles\0"))));
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = gtest_message::Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                            52,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        rt::local!(DidChangeWatchedFilesRegistrationOptions, mut options = registration.register_options());
        assert_eq!(
            Ptr::to(&mut options.watchers_size()),
            Ptr::to(&mut 1),
            usize,
            usize,
            c"options.watchers_size()",
            c"(size_t)1",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            57
        );
        *self.writer_called.m() = true;
    }
}

impl LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(
            LANGUAGE_SERVER_MESSAGE_REGISTER_DYNAMIC_CAPABILITIES_AFTER_INITIALIZED_NOTIFICATION_TEST_VTABLE
        ));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerMessageRegisterDynamicCapabilitiesAfterInitializedNotificationTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionUnkownFileTest {
    pub base: Test,
}

rt::derives!(LanguageServerMessageGotoDefinitionUnkownFileTest, base: Test);

impl LanguageServerMessageGotoDefinitionUnkownFileTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            source_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(Ptr::new(
                rt::EMPTY.as_ptr() as *mut [i8; 1]
            ))
        );
        rt::object!(request = GotoDefinitionRequest::construct());
        request.set_id(42);
        request.set_method(Ptr::to(
            &mut rt::scoped(string::with_value(c"textDocument/definition".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            request.params(t.p());
            t.text_document(t_2.p());
            t_2.set_uri(Ptr::to(
                &mut rt::scoped(string::with_value(c"file:///unknown.tq".p(), rt::zeroed!(allocator<i8>))).0,
            ));
        }
        let mut writer_called = false;
        {
            rt::scoped!(JsonValue, t = JsonValue::new_move(Message::get_json_value(&*request)));
            rt::object!(
                function<*const __policy_storage, *mut JsonValue>,
                t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure,
                >(LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure {
                    writer_called: writer_called.p()
                })
            );
            handle_message(t.p(), t_2);
        }
        expect_true_2!(writer_called, c"../../test/unittests/torque/ls-message-unittest.cc", c"writer_called", 80);
    }
}

pub static LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_UNKOWN_FILE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_goto_definition_unkown_file_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_UNKOWN_FILE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerMessage".p(), rt::zeroed!(allocator<i8>))).0), c"GotoDefinitionUnkownFile".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-message-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 64), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerMessageGotoDefinitionUnkownFileTest>(TestFactoryImpl::<LanguageServerMessageGotoDefinitionUnkownFileTest>::new_language_server_message_goto_definition_unkown_file_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure {
    pub writer_called: Ptr<bool>,
}

impl LanguageServerMessageGotoDefinitionUnkownFileTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, raw_response: Ptr<JsonValue>) {
        rt::scoped!(
            GotoDefinitionResponse,
            response = GotoDefinitionResponse::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_response)).0))
        );
        expect_eq!(
            Ptr::to(&mut response.id()),
            Ptr::to(&mut 42),
            i32,
            i32,
            c"response.id()",
            c"42",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            75
        );
        expect_true!(
            BaseJsonAccessor::is_null(
                &response,
                Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"../../test/unittests/torque/ls-message-unittest.cc",
            c"response.IsNull(\"result\")",
            76
        );
        *self.writer_called.m() = true;
    }
}

impl LanguageServerMessageGotoDefinitionUnkownFileTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_UNKOWN_FILE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerMessageGotoDefinitionUnkownFileTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionTest {
    pub base: Test,
}

rt::derives!(LanguageServerMessageGotoDefinitionTest, base: Test);

impl LanguageServerMessageGotoDefinitionTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            source_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(Ptr::new(
                rt::EMPTY.as_ptr() as *mut [i8; 1]
            ))
        );
        let test_id = SourceFileMap::add_source(Ptr::to(
            &mut rt::scoped(string::with_value(c"file://test.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        let definition_id = SourceFileMap::add_source(Ptr::to(
            &mut rt::scoped(string::with_value(c"file://base.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        rt::object!(server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct());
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
        request.set_id(42);
        request.set_method(Ptr::to(
            &mut rt::scoped(string::with_value(c"textDocument/definition".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            request.params(t.p());
            t.text_document(t_2.p());
            t_2.set_uri(Ptr::to(
                &mut rt::scoped(string::with_value(c"file://test.tq".p(), rt::zeroed!(allocator<i8>))).0,
            ));
        }
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(JsonPosition);
            request.params(t.p());
            t.position(t_2.p());
            t_2.set_line(2);
        }
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(JsonPosition);
            request.params(t.p());
            t.position(t_2.p());
            t_2.set_character(0);
        }
        let mut writer_called = false;
        {
            rt::scoped!(JsonValue, t = JsonValue::new_move(Message::get_json_value(&*request)));
            rt::object!(
                function<*const __policy_storage, *mut JsonValue>,
                t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageGotoDefinitionTestTestBodyClosure,
                >(LanguageServerMessageGotoDefinitionTestTestBodyClosure {
                    writer_called: writer_called.p()
                })
            );
            handle_message(t.p(), t_2);
        }
        expect_true!(writer_called, c"../../test/unittests/torque/ls-message-unittest.cc", c"writer_called", 111);
        // Second, check a known defintion.
        {
            rt::object!(t = GotoDefinitionRequest::construct());
            request.assign_move(t);
        }
        request.set_id(43);
        request.set_method(Ptr::to(
            &mut rt::scoped(string::with_value(c"textDocument/definition".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            request.params(t.p());
            t.text_document(t_2.p());
            t_2.set_uri(Ptr::to(
                &mut rt::scoped(string::with_value(c"file://test.tq".p(), rt::zeroed!(allocator<i8>))).0,
            ));
        }
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(JsonPosition);
            request.params(t.p());
            t.position(t_2.p());
            t_2.set_line(1);
        }
        {
            let mut t = rt::room!(TextDocumentPositionParams);
            let mut t_2 = rt::room!(JsonPosition);
            request.params(t.p());
            t.position(t_2.p());
            t_2.set_character(5);
        }
        writer_called = false;
        {
            rt::scoped!(JsonValue, t = JsonValue::new_move(Message::get_json_value(&*request)));
            rt::object!(
                function<*const __policy_storage, *mut JsonValue>,
                t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageGotoDefinitionTestTestBodyClosure_2,
                >(LanguageServerMessageGotoDefinitionTestTestBodyClosure_2 {
                    writer_called: writer_called.p()
                })
            );
            handle_message(t.p(), t_2);
        }
        expect_true_2!(writer_called, c"../../test/unittests/torque/ls-message-unittest.cc", c"writer_called", 136);
    }
}

pub static LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_language_server_message_goto_definition_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerMessage".p(), rt::zeroed!(allocator<i8>))).0), c"GotoDefinition".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-message-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 83)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 83), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 83), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerMessageGotoDefinitionTest>(TestFactoryImpl::<LanguageServerMessageGotoDefinitionTest>::new_language_server_message_goto_definition_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionTestTestBodyClosure {
    pub writer_called: Ptr<bool>,
}

impl LanguageServerMessageGotoDefinitionTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, raw_response: Ptr<JsonValue>) {
        rt::scoped!(
            GotoDefinitionResponse,
            response = GotoDefinitionResponse::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_response)).0))
        );
        expect_eq!(
            Ptr::to(&mut response.id()),
            Ptr::to(&mut 42),
            i32,
            i32,
            c"response.id()",
            c"42",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            106
        );
        expect_true!(
            BaseJsonAccessor::is_null(
                &response,
                Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"../../test/unittests/torque/ls-message-unittest.cc",
            c"response.IsNull(\"result\")",
            107
        );
        *self.writer_called.m() = true;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageGotoDefinitionTestTestBodyClosure_2 {
    pub writer_called: Ptr<bool>,
}

impl LanguageServerMessageGotoDefinitionTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(&self, raw_response: Ptr<JsonValue>) {
        rt::scoped!(
            GotoDefinitionResponse,
            response = GotoDefinitionResponse::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_response)).0))
        );
        expect_eq!(
            Ptr::to(&mut response.id()),
            Ptr::to(&mut 43),
            i32,
            i32,
            c"response.id()",
            c"43",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            124
        );
        assert_false!(
            BaseJsonAccessor::is_null(
                &response,
                Ptr::to(&mut rt::scoped(string::with_value(c"result".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"../../test/unittests/torque/ls-message-unittest.cc",
            c"response.IsNull(\"result\")",
            125
        );
        rt::local!(Location, mut location = response.result());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 15], ()>(c"location.uri()".p(), c"\"file://base.tq\"".p(), location.uri(), Ptr::new(rt::literal(b"file://base.tq\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        128,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Range);
                let mut t_2 = rt::room!(JsonPosition);
                location.range(t.p());
                t.start(t_2.p());
                EqHelper::compare::<_, i32, ()>(
                    gtest_ar.p(),
                    c"location.range().start().line()".p(),
                    c"4".p(),
                    Ptr::to(&mut t_2.line()),
                    Ptr::to(&mut 4),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        129,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Range);
                let mut t_2 = rt::room!(JsonPosition);
                location.range(t.p());
                t.start(t_2.p());
                EqHelper::compare::<_, i32, ()>(
                    gtest_ar.p(),
                    c"location.range().start().character()".p(),
                    c"1".p(),
                    Ptr::to(&mut t_2.character()),
                    Ptr::to(&mut 1),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        130,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Range);
                let mut t_2 = rt::room!(JsonPosition);
                location.range(t.p());
                t.end(t_2.p());
                EqHelper::compare::<_, i32, ()>(
                    gtest_ar.p(),
                    c"location.range().end().line()".p(),
                    c"4".p(),
                    Ptr::to(&mut t_2.line()),
                    Ptr::to(&mut 4),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        131,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(Range);
                let mut t_2 = rt::room!(JsonPosition);
                location.range(t.p());
                t.end(t_2.p());
                EqHelper::compare::<_, i32, ()>(
                    gtest_ar.p(),
                    c"location.range().end().character()".p(),
                    c"5".p(),
                    Ptr::to(&mut t_2.character()),
                    Ptr::to(&mut 5),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        132,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        *self.writer_called.m() = true;
    }
}

impl LanguageServerMessageGotoDefinitionTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_MESSAGE_GOTO_DEFINITION_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerMessageGotoDefinitionTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCompilationErrorSendsDiagnosticsTest {
    pub base: Test,
}

rt::derives!(LanguageServerMessageCompilationErrorSendsDiagnosticsTest, base: Test);

impl LanguageServerMessageCompilationErrorSendsDiagnosticsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(diagnostic_files_scope = ContextualVariableScopeDiagnosticsFiles::construct_2());
        rt::object!(server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct());
        rt::object!(messages_scope = ContextualVariableScopeTorqueMessages::construct_2());
        rt::object!(
            source_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(Ptr::new(
                rt::EMPTY.as_ptr() as *mut [i8; 1]
            ))
        );
        rt::object!(result = TorqueCompilerResult::construct());
        {
            rt::object!(
                MessageBuilder,
                t = error_with_arg::<Ptr<[i8; 27]>, [i8; 27]>(Ptr::new(rt::literal(b"compilation failed somehow\0")))
            );
        }
        result.messages.assign_move_move(ContextualVariableTorqueMessages::get());
        result.source_file_map.assign_value_source_file_map(ContextualVariable::<SourceFileMap, SourceFileMap>::get());
        let mut writer_called = false;
        {
            rt::object!(t = TorqueCompilerResult::construct_move(result));
            rt::object!(
                function<*const __policy_storage, *mut JsonValue>,
                t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure,
                >(LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure {
                    writer_called: writer_called.p()
                })
            );
            compilation_finished(t, t_2);
        }
        expect_true_2!(writer_called, c"../../test/unittests/torque/ls-message-unittest.cc", c"writer_called", 165);
    }
}

pub static LANGUAGE_SERVER_MESSAGE_COMPILATION_ERROR_SENDS_DIAGNOSTICS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_compilation_error_sends_diagnostics_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_COMPILATION_ERROR_SENDS_DIAGNOSTICS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerMessage".p(), rt::zeroed!(allocator<i8>))).0), c"CompilationErrorSendsDiagnostics".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-message-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 139)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 139), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerMessageCompilationErrorSendsDiagnosticsTest>(TestFactoryImpl::<LanguageServerMessageCompilationErrorSendsDiagnosticsTest>::new_language_server_message_compilation_error_sends_diagnostics_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure {
    pub writer_called: Ptr<bool>,
}

impl LanguageServerMessageCompilationErrorSendsDiagnosticsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, raw_response: Ptr<JsonValue>) {
        rt::scoped!(
            PublishDiagnosticsNotification,
            notification =
                PublishDiagnosticsNotification::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_response)).0))
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 32], ()>(c"notification.method()".p(), c"\"textDocument/publishDiagnostics\"".p(), notification.method(), Ptr::new(rt::literal(b"textDocument/publishDiagnostics\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        154,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_false!(
            BaseJsonAccessor::is_null(
                &notification,
                Ptr::to(&mut rt::scoped(string::with_value(c"params".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"../../test/unittests/torque/ls-message-unittest.cc",
            c"notification.IsNull(\"params\")",
            155
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(PublishDiagnosticsParams);
                notification.params(t.p());
                EqHelper::compare::<_, [i8; 10], ()>(
                    gtest_ar.p(),
                    c"notification.params().uri()".p(),
                    c"\"<unknown>\"".p(),
                    t.uri(),
                    Ptr::new(rt::literal(b"<unknown>\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        156,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(PublishDiagnosticsParams);
                notification.params(t.p());
                cmp_helper_gt_usize_usize(
                    gtest_ar.p(),
                    c"notification.params().diagnostics_size()".p(),
                    c"static_cast<size_t>(0)".p(),
                    Ptr::to(&mut t.diagnostics_size()),
                    Ptr::to(&mut 0),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = gtest_message::Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                            158,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        let mut diagnostic = rt::room!(Diagnostic);
        {
            rt::local!(PublishDiagnosticsParams, mut t = notification.params());
            t.diagnostics(diagnostic.p(), 0);
        }
        expect_eq!(
            Ptr::to(&mut diagnostic.severity()),
            Ptr::to(&mut Diagnostic::ERROR),
            i32,
            DiagnosticSeverity,
            c"diagnostic.severity()",
            c"Diagnostic::kError",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            160
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 27], ()>(c"diagnostic.message()".p(), c"\"compilation failed somehow\"".p(), diagnostic.message(), Ptr::new(rt::literal(b"compilation failed somehow\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        161,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        *self.writer_called.m() = true;
    }
}

impl LanguageServerMessageCompilationErrorSendsDiagnosticsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_MESSAGE_COMPILATION_ERROR_SENDS_DIAGNOSTICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerMessageCompilationErrorSendsDiagnosticsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageLintErrorSendsDiagnosticsTest {
    pub base: Test,
}

rt::derives!(LanguageServerMessageLintErrorSendsDiagnosticsTest, base: Test);

impl LanguageServerMessageLintErrorSendsDiagnosticsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(diagnostic_files_scope = ContextualVariableScopeDiagnosticsFiles::construct_2());
        rt::object!(messages_scope = ContextualVariableScopeTorqueMessages::construct_2());
        rt::object!(server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct());
        rt::object!(
            sourc_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(Ptr::new(
                rt::EMPTY.as_ptr() as *mut [i8; 1]
            ))
        );
        let test_id = SourceFileMap::add_source(Ptr::to(
            &mut rt::scoped(string::with_value(c"file://test.tq".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        // No compilation errors but two lint warnings.
        {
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
                rt::object!(MessageBuilder, t = lint(Ptr::new(rt::literal(b"lint error 1\0"))));
                t.position(pos1);
            }
            rt::object!(MessageBuilder, t = lint(Ptr::new(rt::literal(b"lint error 2\0"))));
            t.position(pos2);
        }
        rt::object!(result = TorqueCompilerResult::construct());
        result.messages.assign_move_move(ContextualVariableTorqueMessages::get());
        result.source_file_map.assign_value_source_file_map(ContextualVariable::<SourceFileMap, SourceFileMap>::get());
        let mut writer_called = false;
        {
            rt::object!(t = TorqueCompilerResult::construct_move(result));
            rt::object!(
                function<*const __policy_storage, *mut JsonValue>,
                t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure,
                >(LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure {
                    writer_called: writer_called.p()
                })
            );
            compilation_finished(t, t_2);
        }
        expect_true_2!(writer_called, c"../../test/unittests/torque/ls-message-unittest.cc", c"writer_called", 208);
    }
}

pub static LANGUAGE_SERVER_MESSAGE_LINT_ERROR_SENDS_DIAGNOSTICS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_lint_error_sends_diagnostics_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_LINT_ERROR_SENDS_DIAGNOSTICS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerMessage".p(), rt::zeroed!(allocator<i8>))).0), c"LintErrorSendsDiagnostics".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-message-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 168), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerMessageLintErrorSendsDiagnosticsTest>(TestFactoryImpl::<LanguageServerMessageLintErrorSendsDiagnosticsTest>::new_language_server_message_lint_error_sends_diagnostics_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure {
    pub writer_called: Ptr<bool>,
}

impl LanguageServerMessageLintErrorSendsDiagnosticsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, raw_response: Ptr<JsonValue>) {
        rt::scoped!(
            PublishDiagnosticsNotification,
            notification =
                PublishDiagnosticsNotification::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_response)).0))
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 32], ()>(c"notification.method()".p(), c"\"textDocument/publishDiagnostics\"".p(), notification.method(), Ptr::new(rt::literal(b"textDocument/publishDiagnostics\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        193,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        assert_false!(
            BaseJsonAccessor::is_null(
                &notification,
                Ptr::to(&mut rt::scoped(string::with_value(c"params".p(), rt::zeroed!(allocator<i8>))).0)
            ),
            c"../../test/unittests/torque/ls-message-unittest.cc",
            c"notification.IsNull(\"params\")",
            194
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(PublishDiagnosticsParams);
                notification.params(t.p());
                EqHelper::compare::<_, [i8; 15], ()>(
                    gtest_ar.p(),
                    c"notification.params().uri()".p(),
                    c"\"file://test.tq\"".p(),
                    t.uri(),
                    Ptr::new(rt::literal(b"file://test.tq\0")),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        195,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let mut t = rt::room!(PublishDiagnosticsParams);
                notification.params(t.p());
                EqHelper::compare::<_, usize, ()>(
                    gtest_ar.p(),
                    c"notification.params().diagnostics_size()".p(),
                    c"static_cast<size_t>(2)".p(),
                    Ptr::to(&mut t.diagnostics_size()),
                    Ptr::to(&mut 2),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                {
                    rt::object!(t = gtest_message::Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                            197,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
        }
        let mut diagnostic1 = rt::room!(Diagnostic);
        {
            rt::local!(PublishDiagnosticsParams, mut t = notification.params());
            t.diagnostics(diagnostic1.p(), 0);
        }
        expect_eq!(
            Ptr::to(&mut diagnostic1.severity()),
            Ptr::to(&mut Diagnostic::WARNING),
            i32,
            DiagnosticSeverity,
            c"diagnostic1.severity()",
            c"Diagnostic::kWarning",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            199
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 13], ()>(c"diagnostic1.message()".p(), c"\"lint error 1\"".p(), diagnostic1.message(), Ptr::new(rt::literal(b"lint error 1\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        200,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut diagnostic2 = rt::room!(Diagnostic);
        {
            rt::local!(PublishDiagnosticsParams, mut t = notification.params());
            t.diagnostics(diagnostic2.p(), 1);
        }
        expect_eq!(
            Ptr::to(&mut diagnostic2.severity()),
            Ptr::to(&mut Diagnostic::WARNING),
            i32,
            DiagnosticSeverity,
            c"diagnostic2.severity()",
            c"Diagnostic::kWarning",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            203
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string, [i8; 13], ()>(c"diagnostic2.message()".p(), c"\"lint error 2\"".p(), diagnostic2.message(), Ptr::new(rt::literal(b"lint error 2\0"))));
            if !gtest_ar.to_bool() {
                rt::object!(t = gtest_message::Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                        204,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        *self.writer_called.m() = true;
    }
}

impl LanguageServerMessageLintErrorSendsDiagnosticsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_MESSAGE_LINT_ERROR_SENDS_DIAGNOSTICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerMessageLintErrorSendsDiagnosticsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCleanCompileSendsNoDiagnosticsTest {
    pub base: Test,
}

rt::derives!(LanguageServerMessageCleanCompileSendsNoDiagnosticsTest, base: Test);

impl LanguageServerMessageCleanCompileSendsNoDiagnosticsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct());
        rt::object!(
            sourc_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(Ptr::new(
                rt::EMPTY.as_ptr() as *mut [i8; 1]
            ))
        );
        rt::object!(result = TorqueCompilerResult::construct());
        result.source_file_map.assign_value_source_file_map(ContextualVariable::<SourceFileMap, SourceFileMap>::get());
        rt::object!(t = TorqueCompilerResult::construct_move(result));
        rt::object!(
            function<*const __policy_storage, *mut JsonValue>,
            t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure,
            >(LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure { _empty: 0 })
        );
        compilation_finished(t, t_2);
    }
}

pub static LANGUAGE_SERVER_MESSAGE_CLEAN_COMPILE_SENDS_NO_DIAGNOSTICS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_clean_compile_sends_no_diagnostics_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_CLEAN_COMPILE_SENDS_NO_DIAGNOSTICS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerMessage".p(), rt::zeroed!(allocator<i8>))).0), c"CleanCompileSendsNoDiagnostics".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-message-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 211)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 211), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 211), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerMessageCleanCompileSendsNoDiagnosticsTest>(TestFactoryImpl::<LanguageServerMessageCleanCompileSendsNoDiagnosticsTest>::new_language_server_message_clean_compile_sends_no_diagnostics_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure {
    pub _empty: u8,
}

impl LanguageServerMessageCleanCompileSendsNoDiagnosticsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, raw_response: Ptr<JsonValue>) {
        rt::object!(t = gtest_message::Message::construct());
        let a = t.shl_i8_array::<29>(Ptr::new(rt::literal(b"Sending unexpected response!\0")));
        rt::object!(
            t_2 = AssertHelper::construct(
                TestPartResultType::FatalFailure,
                c"../../test/unittests/torque/ls-message-unittest.cc".p(),
                219,
                c"Failed".p()
            )
        );
        t_2.assign(a);
    }
}

impl LanguageServerMessageCleanCompileSendsNoDiagnosticsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_MESSAGE_CLEAN_COMPILE_SENDS_NO_DIAGNOSTICS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerMessageCleanCompileSendsNoDiagnosticsTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageNoSymbolsSendsEmptyResponseTest {
    pub base: Test,
}

rt::derives!(LanguageServerMessageNoSymbolsSendsEmptyResponseTest, base: Test);

impl LanguageServerMessageNoSymbolsSendsEmptyResponseTest {
    pub unsafe fn test_body(&self) {
        rt::object!(server_data_scope = ContextualVariableScope::<LanguageServerData, LanguageServerData>::construct());
        rt::object!(
            sourc_file_map_scope = ContextualVariableScope::<SourceFileMap, SourceFileMap>::construct(Ptr::new(
                rt::EMPTY.as_ptr() as *mut [i8; 1]
            ))
        );
        rt::object!(request = DocumentSymbolRequest::construct());
        request.set_id(42);
        request.set_method(Ptr::to(
            &mut rt::scoped(string::with_value(c"textDocument/documentSymbol".p(), rt::zeroed!(allocator<i8>))).0,
        ));
        {
            let mut t = rt::room!(DocumentSymbolParams);
            let mut t_2 = rt::room!(TextDocumentIdentifier);
            request.params(t.p());
            t.text_document(t_2.p());
            t_2.set_uri(Ptr::to(
                &mut rt::scoped(string::with_value(c"file://test.tq".p(), rt::zeroed!(allocator<i8>))).0,
            ));
        }
        let mut writer_called = false;
        {
            rt::scoped!(JsonValue, t = JsonValue::new_move(Message::get_json_value(&*request)));
            rt::object!(
                function<*const __policy_storage, *mut JsonValue>,
                t_2 = function::<*const __policy_storage, *mut JsonValue>::construct::<
                    LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure,
                >(LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure {
                    writer_called: writer_called.p()
                })
            );
            handle_message(t.p(), t_2);
        }
        expect_true_2!(writer_called, c"../../test/unittests/torque/ls-message-unittest.cc", c"writer_called", 240);
    }
}

pub static LANGUAGE_SERVER_MESSAGE_NO_SYMBOLS_SENDS_EMPTY_RESPONSE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_language_server_message_no_symbols_sends_empty_response_test_test_info() {
    *LANGUAGE_SERVER_MESSAGE_NO_SYMBOLS_SENDS_EMPTY_RESPONSE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LanguageServerMessage".p(), rt::zeroed!(allocator<i8>))).0), c"NoSymbolsSendsEmptyResponse".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/torque/ls-message-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 223)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 223), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/torque/ls-message-unittest.cc".p(), 223), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLanguageServerMessageNoSymbolsSendsEmptyResponseTest>(TestFactoryImpl::<LanguageServerMessageNoSymbolsSendsEmptyResponseTest>::new_language_server_message_no_symbols_sends_empty_response_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure {
    pub writer_called: Ptr<bool>,
}

impl LanguageServerMessageNoSymbolsSendsEmptyResponseTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(&self, raw_response: Ptr<JsonValue>) {
        rt::scoped!(
            DocumentSymbolResponse,
            response = DocumentSymbolResponse::new(Ptr::to(&mut rt::scoped(JsonValue::new_move(raw_response)).0))
        );
        expect_eq!(
            Ptr::to(&mut response.id()),
            Ptr::to(&mut 42),
            i32,
            i32,
            c"response.id()",
            c"42",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            235
        );
        expect_eq!(
            Ptr::to(&mut response.result_size()),
            Ptr::to(&mut 0),
            usize,
            usize,
            c"response.result_size()",
            c"static_cast<size_t>(0)",
            c"../../test/unittests/torque/ls-message-unittest.cc",
            236
        );
        *self.writer_called.m() = true;
    }
}

impl LanguageServerMessageNoSymbolsSendsEmptyResponseTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LANGUAGE_SERVER_MESSAGE_NO_SYMBOLS_SENDS_EMPTY_RESPONSE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LanguageServerMessageNoSymbolsSendsEmptyResponseTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
