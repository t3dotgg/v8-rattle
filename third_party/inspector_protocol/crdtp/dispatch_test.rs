// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/dispatch_test.cc

use std::ptr;
use crate::lib::array::array;
use crate::lib::functional::function_28;
use crate::lib::initializer_list::InitializerListU8;
use crate::lib::memory::{
    UniquePtrCreateErrorNotificationTestSmokeTestTest, UniquePtrCreateErrorResponseTestSmokeTestTest,
    UniquePtrCreateNotificationTestSmokeTestTest, UniquePtrCreateResponseTestSmokeTestTest,
    UniquePtrDispatchResponseTestFallThroughTest, UniquePtrDispatchResponseTestFallThroughWithAssociatedDataTest,
    UniquePtrDispatchResponseTestInternalErrorTest, UniquePtrDispatchResponseTestInvalidParamsTest,
    UniquePtrDispatchResponseTestOKTest, UniquePtrDispatchResponseTestServerErrorTest,
    UniquePtrDispatchResponseTestSessionNotFoundTest, UniquePtrDispatchableTestDuplicateMapKeyTest,
    UniquePtrDispatchableTestFaultyCBORTrailingJunkTest,
    UniquePtrDispatchableTestMessageMayHaveObjectParamsPropertyTest,
    UniquePtrDispatchableTestMessageMayHaveStringSessionIdPropertyTest,
    UniquePtrDispatchableTestMessageMustBeAnObjectTest,
    UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest,
    UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyTest,
    UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest,
    UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyTest,
    UniquePtrDispatchableTestMessageWithUnknownPropertyTest, UniquePtrDispatchableTestValidMessageParsesOKNoParamsTest,
    UniquePtrDispatchableTestValidMessageParsesOKWithParamsTest,
    UniquePtrUberDispatcherTestDispatchingToDomainWithRedirectsTest, UniquePtrUberDispatcherTestMethodNotFoundTest,
    allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::{add_str_copy, string};
use crate::lib::string_view::string_view;
use crate::lib::tuple::tuple_1_2;
use crate::lib::utility::pair;
use crate::lib::vector::{VectorU8PairU8, vector};
use crate::test_::unittests::copies::lib::memory::make_unique_test_domain;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    StartsWithMatcher, starts_with,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, elements_are, elements_are_with_matcher, make_predicate_formatter_from_matcher,
    make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_eq, assert_true,
    expect_eq, expect_false, expect_true, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Matcher, MatcherString, PolymorphicMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::cbor::{
    CBORTokenTag, CBORTokenizer, EnvelopeEncoder, encode_indefinite_length_map_start, encode_int32, encode_stop,
    encode_string8,
};
use crate::third_party::inspector_protocol::crdtp::dispatch::{
    DispatchResponse, Dispatchable, DomainDispatcher, UberDispatcher, create_error_notification, create_error_response,
    create_notification, create_response, dispatch_code,
};
use crate::third_party::inspector_protocol::crdtp::frontend_channel::FrontendChannel;
use crate::third_party::inspector_protocol::crdtp::json::{convert_cbor_to_json_string, convert_json_to_cbor};
use crate::third_party::inspector_protocol::crdtp::serializable::Serializable;
use crate::third_party::inspector_protocol::crdtp::span::{span_from, span_from_string, span_from_vector};
use crate::third_party::inspector_protocol::crdtp::status::Status;
use rt::{Place as _, Ptr, Text as _};

/// =============================================================================
/// DispatchResponse - Error status and chaining / fall through
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestOKTest {
    pub base: Test,
}

rt::derives!(DispatchResponseTestOKTest, base: Test);

impl DispatchResponseTestOKTest {
    pub unsafe fn test_body(&self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::SUCCESS".p(),
                    c"DispatchResponse::Success().Code()".p(),
                    Ptr::to(&mut dispatch_code::SUCCESS),
                    Ptr::to(
                        &mut ({
                            DispatchResponse::success(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        19,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::scoped!(
            AssertionResultExpectation,
            gtest_are_ = {
                rt::temp!(t, DispatchResponse);
                DispatchResponse::success(t.p());
                AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(t.live().is_success()),
                    expected_result: true,
                }
            }
        );
        if !gtest_are_.to_bool() {
            rt::object!(t = Message::construct());
            let a = string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc");
            rt::object!(
                string,
                t_2 = get_bool_assertion_failure_message(
                    gtest_are_.assertion_result.p(),
                    c"DispatchResponse::Success().IsSuccess()".p(),
                    c"false".p(),
                    c"true".p()
                )
            );
            rt::object!(
                t_3 = AssertHelper::construct_string_view(
                    TestPartResultType::NonFatalFailure,
                    a,
                    20,
                    t_2.to_basic_string_view()
                )
            );
            t_3.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"DispatchResponseTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"OK".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    18,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                18,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrDispatchResponseTestOKTest>(
                    TestFactoryImpl::<DispatchResponseTestOKTest>::new_dispatch_response_test_ok_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl DispatchResponseTestOKTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TEST_OK_TEST_VTABLE));
        // =============================================================================
        // DispatchResponse - Error status and chaining / fall through
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestOKTestVtable {
    pub destroy: unsafe fn(*mut DispatchResponseTestOKTest),
    pub delete: unsafe fn(*mut DispatchResponseTestOKTest),
    pub set_up: unsafe fn(*mut DispatchResponseTestOKTest),
    pub tear_down: unsafe fn(*mut DispatchResponseTestOKTest),
    pub test_body: unsafe fn(*mut DispatchResponseTestOKTest),
    pub setup: unsafe fn(*mut DispatchResponseTestOKTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCH_RESPONSE_TEST_OK_TEST_VTABLE: rt::Const<(rt::VTable<DispatchResponseTestOKTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DispatchResponseTestOKTestVtable {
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
pub struct DispatchResponseTestServerErrorTest {
    pub base: Test,
}

rt::derives!(DispatchResponseTestServerErrorTest, base: Test);

impl DispatchResponseTestServerErrorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            error = DispatchResponse::server_error(Ptr::to(
                &mut rt::scoped(string::with_value(c"Oops!".p(), rt::zeroed!(allocator<i8>))).0
            ))
        );
        expect_false!(
            error.is_success(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"error.IsSuccess()",
            25
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_dispatch_code(c"DispatchCode::SERVER_ERROR".p(), c"error.Code()".p(), Ptr::to(&mut dispatch_code::SERVER_ERROR), Ptr::to(&mut error.code())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        26,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 6], string, ()>(c"\"Oops!\"".p(), c"error.Message()".p(), Ptr::new(rt::literal(b"Oops!\0")), error.message()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    27,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_SERVER_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_server_error_test_test_info() {
    *DISPATCH_RESPONSE_TEST_SERVER_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchResponseTest".p(), rt::zeroed!(allocator<i8>))).0), c"ServerError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 23)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 23), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 23), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchResponseTestServerErrorTest>(TestFactoryImpl::<DispatchResponseTestServerErrorTest>::new_dispatch_response_test_server_error_test())).0).release().cast())
    };
}

impl DispatchResponseTestServerErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TEST_SERVER_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestServerErrorTestVtable {
    pub destroy: unsafe fn(*mut DispatchResponseTestServerErrorTest),
    pub delete: unsafe fn(*mut DispatchResponseTestServerErrorTest),
    pub set_up: unsafe fn(*mut DispatchResponseTestServerErrorTest),
    pub tear_down: unsafe fn(*mut DispatchResponseTestServerErrorTest),
    pub test_body: unsafe fn(*mut DispatchResponseTestServerErrorTest),
    pub setup: unsafe fn(*mut DispatchResponseTestServerErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCH_RESPONSE_TEST_SERVER_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTestServerErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchResponseTestServerErrorTestVtable {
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
pub struct DispatchResponseTestSessionNotFoundTest {
    pub base: Test,
}

rt::derives!(DispatchResponseTestSessionNotFoundTest, base: Test);

impl DispatchResponseTestSessionNotFoundTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            error = DispatchResponse::session_not_found(Ptr::to(
                &mut rt::scoped(string::with_value(c"OMG!".p(), rt::zeroed!(allocator<i8>))).0
            ))
        );
        expect_false!(
            error.is_success(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"error.IsSuccess()",
            32
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_dispatch_code(c"DispatchCode::SESSION_NOT_FOUND".p(), c"error.Code()".p(), Ptr::to(&mut dispatch_code::SESSION_NOT_FOUND), Ptr::to(&mut error.code())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        33,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 5], string, ()>(c"\"OMG!\"".p(), c"error.Message()".p(), Ptr::new(rt::literal(b"OMG!\0")), error.message()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    34,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_SESSION_NOT_FOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_session_not_found_test_test_info() {
    *DISPATCH_RESPONSE_TEST_SESSION_NOT_FOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchResponseTest".p(), rt::zeroed!(allocator<i8>))).0), c"SessionNotFound".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 30)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 30), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 30), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchResponseTestSessionNotFoundTest>(TestFactoryImpl::<DispatchResponseTestSessionNotFoundTest>::new_dispatch_response_test_session_not_found_test())).0).release().cast())
    };
}

impl DispatchResponseTestSessionNotFoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TEST_SESSION_NOT_FOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestSessionNotFoundTestVtable {
    pub destroy: unsafe fn(*mut DispatchResponseTestSessionNotFoundTest),
    pub delete: unsafe fn(*mut DispatchResponseTestSessionNotFoundTest),
    pub set_up: unsafe fn(*mut DispatchResponseTestSessionNotFoundTest),
    pub tear_down: unsafe fn(*mut DispatchResponseTestSessionNotFoundTest),
    pub test_body: unsafe fn(*mut DispatchResponseTestSessionNotFoundTest),
    pub setup: unsafe fn(*mut DispatchResponseTestSessionNotFoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCH_RESPONSE_TEST_SESSION_NOT_FOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTestSessionNotFoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchResponseTestSessionNotFoundTestVtable {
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
pub struct DispatchResponseTestInternalErrorTest {
    pub base: Test,
}

rt::derives!(DispatchResponseTestInternalErrorTest, base: Test);

impl DispatchResponseTestInternalErrorTest {
    pub unsafe fn test_body(&self) {
        rt::object!(error = DispatchResponse::internal_error());
        expect_false!(
            error.is_success(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"error.IsSuccess()",
            39
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_dispatch_code(c"DispatchCode::INTERNAL_ERROR".p(), c"error.Code()".p(), Ptr::to(&mut dispatch_code::INTERNAL_ERROR), Ptr::to(&mut error.code())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        40,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 15], string, ()>(c"\"Internal error\"".p(), c"error.Message()".p(), Ptr::new(rt::literal(b"Internal error\0")), error.message()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    41,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_INTERNAL_ERROR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_internal_error_test_test_info() {
    *DISPATCH_RESPONSE_TEST_INTERNAL_ERROR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchResponseTest".p(), rt::zeroed!(allocator<i8>))).0), c"InternalError".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 37)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 37), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 37), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchResponseTestInternalErrorTest>(TestFactoryImpl::<DispatchResponseTestInternalErrorTest>::new_dispatch_response_test_internal_error_test())).0).release().cast())
    };
}

impl DispatchResponseTestInternalErrorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TEST_INTERNAL_ERROR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestInternalErrorTestVtable {
    pub destroy: unsafe fn(*mut DispatchResponseTestInternalErrorTest),
    pub delete: unsafe fn(*mut DispatchResponseTestInternalErrorTest),
    pub set_up: unsafe fn(*mut DispatchResponseTestInternalErrorTest),
    pub tear_down: unsafe fn(*mut DispatchResponseTestInternalErrorTest),
    pub test_body: unsafe fn(*mut DispatchResponseTestInternalErrorTest),
    pub setup: unsafe fn(*mut DispatchResponseTestInternalErrorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCH_RESPONSE_TEST_INTERNAL_ERROR_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTestInternalErrorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchResponseTestInternalErrorTestVtable {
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
pub struct DispatchResponseTestInvalidParamsTest {
    pub base: Test,
}

rt::derives!(DispatchResponseTestInvalidParamsTest, base: Test);

impl DispatchResponseTestInvalidParamsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            error = DispatchResponse::invalid_params(Ptr::to(
                &mut rt::scoped(string::with_value(c"too cool".p(), rt::zeroed!(allocator<i8>))).0
            ))
        );
        expect_false!(
            error.is_success(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"error.IsSuccess()",
            46
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_dispatch_code(c"DispatchCode::INVALID_PARAMS".p(), c"error.Code()".p(), Ptr::to(&mut dispatch_code::INVALID_PARAMS), Ptr::to(&mut error.code())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        47,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 9], string, ()>(c"\"too cool\"".p(), c"error.Message()".p(), Ptr::new(rt::literal(b"too cool\0")), error.message()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    48,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_INVALID_PARAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_invalid_params_test_test_info() {
    *DISPATCH_RESPONSE_TEST_INVALID_PARAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchResponseTest".p(), rt::zeroed!(allocator<i8>))).0), c"InvalidParams".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 44)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 44), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 44), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchResponseTestInvalidParamsTest>(TestFactoryImpl::<DispatchResponseTestInvalidParamsTest>::new_dispatch_response_test_invalid_params_test())).0).release().cast())
    };
}

impl DispatchResponseTestInvalidParamsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TEST_INVALID_PARAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestInvalidParamsTestVtable {
    pub destroy: unsafe fn(*mut DispatchResponseTestInvalidParamsTest),
    pub delete: unsafe fn(*mut DispatchResponseTestInvalidParamsTest),
    pub set_up: unsafe fn(*mut DispatchResponseTestInvalidParamsTest),
    pub tear_down: unsafe fn(*mut DispatchResponseTestInvalidParamsTest),
    pub test_body: unsafe fn(*mut DispatchResponseTestInvalidParamsTest),
    pub setup: unsafe fn(*mut DispatchResponseTestInvalidParamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCH_RESPONSE_TEST_INVALID_PARAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTestInvalidParamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchResponseTestInvalidParamsTestVtable {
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
pub struct DispatchResponseTestFallThroughTest {
    pub base: Test,
}

rt::derives!(DispatchResponseTestFallThroughTest, base: Test);

impl DispatchResponseTestFallThroughTest {
    pub unsafe fn test_body(&self) {
        rt::object!(error = DispatchResponse::fall_through());
        expect_false!(
            error.is_success(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"error.IsSuccess()",
            53
        );
        expect_true!(
            error.is_fall_through(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"error.IsFallThrough()",
            54
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_dispatch_code(c"DispatchCode::FALL_THROUGH".p(), c"error.Code()".p(), Ptr::to(&mut dispatch_code::FALL_THROUGH), Ptr::to(&mut error.code())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    55,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_FALL_THROUGH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_fall_through_test_test_info() {
    *DISPATCH_RESPONSE_TEST_FALL_THROUGH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchResponseTest".p(), rt::zeroed!(allocator<i8>))).0), c"FallThrough".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 51)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 51), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 51), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchResponseTestFallThroughTest>(TestFactoryImpl::<DispatchResponseTestFallThroughTest>::new_dispatch_response_test_fall_through_test())).0).release().cast())
    };
}

impl DispatchResponseTestFallThroughTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TEST_FALL_THROUGH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestFallThroughTestVtable {
    pub destroy: unsafe fn(*mut DispatchResponseTestFallThroughTest),
    pub delete: unsafe fn(*mut DispatchResponseTestFallThroughTest),
    pub set_up: unsafe fn(*mut DispatchResponseTestFallThroughTest),
    pub tear_down: unsafe fn(*mut DispatchResponseTestFallThroughTest),
    pub test_body: unsafe fn(*mut DispatchResponseTestFallThroughTest),
    pub setup: unsafe fn(*mut DispatchResponseTestFallThroughTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCH_RESPONSE_TEST_FALL_THROUGH_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTestFallThroughTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchResponseTestFallThroughTestVtable {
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
pub struct DispatchResponseTestFallThroughWithAssociatedDataTest {
    pub base: Test,
}

rt::derives!(DispatchResponseTestFallThroughWithAssociatedDataTest, base: Test);

impl DispatchResponseTestFallThroughWithAssociatedDataTest {
    pub unsafe fn test_body(&self) {
        rt::object!(
            fall_through = DispatchResponse::fall_through_with_associated_data(Ptr::to(
                &mut rt::scoped(string::with_value(c"some details".p(), rt::zeroed!(allocator<i8>))).0
            ))
        );
        expect_false!(
            fall_through.is_success(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"fall_through.IsSuccess()",
            60
        );
        expect_true!(
            fall_through.is_fall_through(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"fall_through.IsFallThrough()",
            61
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_dispatch_code(c"DispatchCode::FALL_THROUGH".p(), c"fall_through.Code()".p(), Ptr::to(&mut dispatch_code::FALL_THROUGH), Ptr::to(&mut fall_through.code())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        62,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 13], string, ()>(c"\"some details\"".p(), c"fall_through.Message()".p(), Ptr::new(rt::literal(b"some details\0")), fall_through.message()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    63,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_FALL_THROUGH_WITH_ASSOCIATED_DATA_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_fall_through_with_associated_data_test_test_info() {
    *DISPATCH_RESPONSE_TEST_FALL_THROUGH_WITH_ASSOCIATED_DATA_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchResponseTest".p(), rt::zeroed!(allocator<i8>))).0), c"FallThroughWithAssociatedData".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 58)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 58), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 58), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchResponseTestFallThroughWithAssociatedDataTest>(TestFactoryImpl::<DispatchResponseTestFallThroughWithAssociatedDataTest>::new_dispatch_response_test_fall_through_with_associated_data_test())).0).release().cast())
    };
}

impl DispatchResponseTestFallThroughWithAssociatedDataTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCH_RESPONSE_TEST_FALL_THROUGH_WITH_ASSOCIATED_DATA_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestFallThroughWithAssociatedDataTestVtable {
    pub destroy: unsafe fn(*mut DispatchResponseTestFallThroughWithAssociatedDataTest),
    pub delete: unsafe fn(*mut DispatchResponseTestFallThroughWithAssociatedDataTest),
    pub set_up: unsafe fn(*mut DispatchResponseTestFallThroughWithAssociatedDataTest),
    pub tear_down: unsafe fn(*mut DispatchResponseTestFallThroughWithAssociatedDataTest),
    pub test_body: unsafe fn(*mut DispatchResponseTestFallThroughWithAssociatedDataTest),
    pub setup:
        unsafe fn(*mut DispatchResponseTestFallThroughWithAssociatedDataTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCH_RESPONSE_TEST_FALL_THROUGH_WITH_ASSOCIATED_DATA_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchResponseTestFallThroughWithAssociatedDataTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchResponseTestFallThroughWithAssociatedDataTestVtable {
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

/// =============================================================================
/// Dispatchable - a shallow parser for CBOR encoded DevTools messages
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustBeAnObjectTest {
    pub base: Test,
}

rt::derives!(DispatchableTestMessageMustBeAnObjectTest, base: Test);

impl DispatchableTestMessageMustBeAnObjectTest {
    pub unsafe fn test_body(&self) {
        // Provide no input whatsoever.
        let empty_span = span::<u8>::new();
        rt::object!(
            empty = Dispatchable::construct(
                empty_span,
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(empty.ok(), c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc", c"empty.ok()", 73);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::INVALID_REQUEST".p(),
                    c"empty.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::INVALID_REQUEST),
                    Ptr::to(
                        &mut ({
                            empty.dispatch_error(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        74,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, DispatchResponse);
            empty.dispatch_error(t.p());
            EqHelper::compare::<[i8; 26], _, ()>(
                gtest_ar.p(),
                c"\"Message must be an object\"".p(),
                c"empty.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"Message must be an object\0")),
                t.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    75,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_BE_AN_OBJECT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_be_an_object_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_BE_AN_OBJECT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageMustBeAnObject".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 69)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 69), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 69), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestMessageMustBeAnObjectTest>(TestFactoryImpl::<DispatchableTestMessageMustBeAnObjectTest>::new_dispatchable_test_message_must_be_an_object_test())).0).release().cast())
    };
}

impl DispatchableTestMessageMustBeAnObjectTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_BE_AN_OBJECT_TEST_VTABLE));
        // =============================================================================
        // Dispatchable - a shallow parser for CBOR encoded DevTools messages
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustBeAnObjectTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestMessageMustBeAnObjectTest),
    pub delete: unsafe fn(*mut DispatchableTestMessageMustBeAnObjectTest),
    pub set_up: unsafe fn(*mut DispatchableTestMessageMustBeAnObjectTest),
    pub tear_down: unsafe fn(*mut DispatchableTestMessageMustBeAnObjectTest),
    pub test_body: unsafe fn(*mut DispatchableTestMessageMustBeAnObjectTest),
    pub setup: unsafe fn(*mut DispatchableTestMessageMustBeAnObjectTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_BE_AN_OBJECT_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestMessageMustBeAnObjectTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestMessageMustBeAnObjectTestVtable {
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
pub struct DispatchableTestMessageMustHaveIntegerIdPropertyTest {
    pub base: Test,
}

rt::derives!(DispatchableTestMessageMustHaveIntegerIdPropertyTest, base: Test);

impl DispatchableTestMessageMustHaveIntegerIdPropertyTest {
    pub unsafe fn test_body(&self) {
        // Construct an empty map inside of an envelope.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        assert_true!(
            convert_json_to_cbor(span_from(c"{}".p()), cbor.p()).ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"json::ConvertJSONToCBOR(SpanFrom(\"{}\"), &cbor).ok()",
            81
        );
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            83
        );
        expect_false!(
            dispatchable.has_call_id(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()",
            84
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::INVALID_REQUEST".p(),
                    c"dispatchable.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::INVALID_REQUEST),
                    Ptr::to(
                        &mut ({
                            dispatchable.dispatch_error(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        85,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, DispatchResponse);
            dispatchable.dispatch_error(t.p());
            EqHelper::compare::<[i8; 40], _, ()>(
                gtest_ar.p(),
                c"\"Message must have integer 'id' property\"".p(),
                c"dispatchable.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"Message must have integer 'id' property\0")),
                t.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    87,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_have_integer_id_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageMustHaveIntegerIdProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 78)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 78), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 78), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyTest>(TestFactoryImpl::<DispatchableTestMessageMustHaveIntegerIdPropertyTest>::new_dispatchable_test_message_must_have_integer_id_property_test())).0).release().cast())
    };
}

impl DispatchableTestMessageMustHaveIntegerIdPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustHaveIntegerIdPropertyTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyTest),
    pub delete: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyTest),
    pub set_up: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyTest),
    pub tear_down: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyTest),
    pub test_body: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyTest),
    pub setup:
        unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestMessageMustHaveIntegerIdPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestMessageMustHaveIntegerIdPropertyTestVtable {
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
pub struct DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest {
    pub base: Test,
}

rt::derives!(DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest, base: Test);

impl DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest {
    pub unsafe fn test_body(&self) {
        // This time we set the id property, but fail to make it an int32.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        assert_true!(
            convert_json_to_cbor(span_from(c"{\"id\":\"foo\"}".p()), cbor.p()).ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":\\\"foo\\\"}\"), &cbor).ok()",
            94
        );
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            96
        );
        expect_false!(
            dispatchable.has_call_id(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()",
            97
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::INVALID_REQUEST".p(),
                    c"dispatchable.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::INVALID_REQUEST),
                    Ptr::to(
                        &mut ({
                            dispatchable.dispatch_error(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        98,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, DispatchResponse);
            dispatchable.dispatch_error(t.p());
            EqHelper::compare::<[i8; 40], _, ()>(
                gtest_ar.p(),
                c"\"Message must have integer 'id' property\"".p(),
                c"dispatchable.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"Message must have integer 'id' property\0")),
                t.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    100,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_INCORRECT_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_have_integer_id_property_incorrect_type_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_INCORRECT_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageMustHaveIntegerIdProperty_IncorrectType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 90)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 90), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 90), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest>(TestFactoryImpl::<DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest>::new_dispatchable_test_message_must_have_integer_id_property_incorrect_type_test())).0).release().cast())
    };
}

impl DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_INCORRECT_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest),
    pub delete: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest),
    pub set_up: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest),
    pub tear_down: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest),
    pub test_body: unsafe fn(*mut DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest),
    pub setup: unsafe fn(
        *mut DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_INCORRECT_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTestVtable {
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
pub struct DispatchableTestMessageMustHaveStringMethodPropertyTest {
    pub base: Test,
}

rt::derives!(DispatchableTestMessageMustHaveStringMethodPropertyTest, base: Test);

impl DispatchableTestMessageMustHaveStringMethodPropertyTest {
    pub unsafe fn test_body(&self) {
        // This time we set the id property, but not the method property.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        assert_true!(
            convert_json_to_cbor(span_from(c"{\"id\":42}".p()), cbor.p()).ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42}\"), &cbor).ok()",
            106
        );
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            108
        );
        expect_true!(
            dispatchable.has_call_id(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()",
            109
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::INVALID_REQUEST".p(),
                    c"dispatchable.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::INVALID_REQUEST),
                    Ptr::to(
                        &mut ({
                            dispatchable.dispatch_error(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        110,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, DispatchResponse);
            dispatchable.dispatch_error(t.p());
            EqHelper::compare::<[i8; 43], _, ()>(
                gtest_ar.p(),
                c"\"Message must have string 'method' property\"".p(),
                c"dispatchable.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"Message must have string 'method' property\0")),
                t.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    112,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_have_string_method_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageMustHaveStringMethodProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 103)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 103), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 103), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyTest>(TestFactoryImpl::<DispatchableTestMessageMustHaveStringMethodPropertyTest>::new_dispatchable_test_message_must_have_string_method_property_test())).0).release().cast())
    };
}

impl DispatchableTestMessageMustHaveStringMethodPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustHaveStringMethodPropertyTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyTest),
    pub delete: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyTest),
    pub set_up: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyTest),
    pub tear_down: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyTest),
    pub test_body: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyTest),
    pub setup:
        unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestMessageMustHaveStringMethodPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestMessageMustHaveStringMethodPropertyTestVtable {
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
pub struct DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest {
    pub base: Test,
}

rt::derives!(DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest, base: Test);

impl DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest {
    pub unsafe fn test_body(&self) {
        // This time we set the method property, but fail to make it a string.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        assert_true!(
            convert_json_to_cbor(span_from(c"{\"id\":42,\"method\":42}".p()), cbor.p()).ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":42}\"), &cbor) .ok()",
            120
        );
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            122
        );
        expect_true!(
            dispatchable.has_call_id(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()",
            123
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::INVALID_REQUEST".p(),
                    c"dispatchable.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::INVALID_REQUEST),
                    Ptr::to(
                        &mut ({
                            dispatchable.dispatch_error(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        124,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, DispatchResponse);
            dispatchable.dispatch_error(t.p());
            EqHelper::compare::<[i8; 43], _, ()>(
                gtest_ar.p(),
                c"\"Message must have string 'method' property\"".p(),
                c"dispatchable.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"Message must have string 'method' property\0")),
                t.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    126,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_INCORRECT_TYPE_TEST_TEST_INFO: rt::Late<
    Ptr<TestInfo>,
> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_have_string_method_property_incorrect_type_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_INCORRECT_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageMustHaveStringMethodProperty_IncorrectType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 115)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 115), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 115), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest>(TestFactoryImpl::<DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest>::new_dispatchable_test_message_must_have_string_method_property_incorrect_type_test())).0).release().cast())
    };
}

impl DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr =
            Ptr::new(rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_INCORRECT_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest),
    pub delete: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest),
    pub set_up: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest),
    pub tear_down: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest),
    pub test_body: unsafe fn(*mut DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest),
    pub setup: unsafe fn(
        *mut DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest,
    ) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_INCORRECT_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTestVtable {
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
pub struct DispatchableTestMessageMayHaveStringSessionIdPropertyTest {
    pub base: Test,
}

rt::derives!(DispatchableTestMessageMayHaveStringSessionIdPropertyTest, base: Test);

impl DispatchableTestMessageMayHaveStringSessionIdPropertyTest {
    pub unsafe fn test_body(&self) {
        // This time, the session id is an int but it should be a string. Method and
        // call id are present.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(
                            span_from(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":42}".p()),
                            cbor.p()
                        )
                        .ok()
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                // int32 is wrong type
                {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc");
                    rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"json::ConvertJSONToCBOR( SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":\\\"Foo.executeBar\\\",\" \"\\\"sessionId\\\":42\" \"}\"), &cbor) .ok()".p(), c"false".p(), c"true".p()));
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a,
                            138,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            140
        );
        expect_true!(
            dispatchable.has_call_id(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()",
            141
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::INVALID_REQUEST".p(),
                    c"dispatchable.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::INVALID_REQUEST),
                    Ptr::to(
                        &mut ({
                            dispatchable.dispatch_error(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        142,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, DispatchResponse);
            dispatchable.dispatch_error(t.p());
            EqHelper::compare::<[i8; 45], _, ()>(
                gtest_ar.p(),
                c"\"Message may have string 'sessionId' property\"".p(),
                c"dispatchable.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"Message may have string 'sessionId' property\0")),
                t.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    144,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_may_have_string_session_id_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageMayHaveStringSessionIdProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 129)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 129), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 129), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestMessageMayHaveStringSessionIdPropertyTest>(TestFactoryImpl::<DispatchableTestMessageMayHaveStringSessionIdPropertyTest>::new_dispatchable_test_message_may_have_string_session_id_property_test())).0).release().cast())
    };
}

impl DispatchableTestMessageMayHaveStringSessionIdPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMayHaveStringSessionIdPropertyTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestMessageMayHaveStringSessionIdPropertyTest),
    pub delete: unsafe fn(*mut DispatchableTestMessageMayHaveStringSessionIdPropertyTest),
    pub set_up: unsafe fn(*mut DispatchableTestMessageMayHaveStringSessionIdPropertyTest),
    pub tear_down: unsafe fn(*mut DispatchableTestMessageMayHaveStringSessionIdPropertyTest),
    pub test_body: unsafe fn(*mut DispatchableTestMessageMayHaveStringSessionIdPropertyTest),
    pub setup:
        unsafe fn(*mut DispatchableTestMessageMayHaveStringSessionIdPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestMessageMayHaveStringSessionIdPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestMessageMayHaveStringSessionIdPropertyTestVtable {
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
pub struct DispatchableTestMessageMayHaveObjectParamsPropertyTest {
    pub base: Test,
}

rt::derives!(DispatchableTestMessageMayHaveObjectParamsPropertyTest, base: Test);

impl DispatchableTestMessageMayHaveObjectParamsPropertyTest {
    pub unsafe fn test_body(&self) {
        // This time, we fail to use the correct type for the params property.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(
                            span_from(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"params\":42}".p()),
                            cbor.p()
                        )
                        .ok()
                    ),
                    expected_result: true
                }
            );
            if !gtest_are_.to_bool() {
                // int32 is wrong type
                {
                    rt::object!(t = Message::construct());
                    let a = string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc");
                    rt::object!(string, t_2 = get_bool_assertion_failure_message(gtest_are_.assertion_result.p(), c"json::ConvertJSONToCBOR( SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":\\\"Foo.executeBar\\\",\" \"\\\"params\\\":42\" \"}\"), &cbor) .ok()".p(), c"false".p(), c"true".p()));
                    rt::object!(
                        t_3 = AssertHelper::construct_string_view(
                            TestPartResultType::FatalFailure,
                            a,
                            155,
                            t_2.to_basic_string_view()
                        )
                    );
                    t_3.assign(t);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            157
        );
        expect_true!(
            dispatchable.has_call_id(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()",
            158
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::INVALID_REQUEST".p(),
                    c"dispatchable.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::INVALID_REQUEST),
                    Ptr::to(
                        &mut ({
                            dispatchable.dispatch_error(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        159,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, DispatchResponse);
            dispatchable.dispatch_error(t.p());
            EqHelper::compare::<[i8; 42], _, ()>(
                gtest_ar.p(),
                c"\"Message may have object 'params' property\"".p(),
                c"dispatchable.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"Message may have object 'params' property\0")),
                t.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    161,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_may_have_object_params_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageMayHaveObjectParamsProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 147)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 147), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 147), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestMessageMayHaveObjectParamsPropertyTest>(TestFactoryImpl::<DispatchableTestMessageMayHaveObjectParamsPropertyTest>::new_dispatchable_test_message_may_have_object_params_property_test())).0).release().cast())
    };
}

impl DispatchableTestMessageMayHaveObjectParamsPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMayHaveObjectParamsPropertyTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestMessageMayHaveObjectParamsPropertyTest),
    pub delete: unsafe fn(*mut DispatchableTestMessageMayHaveObjectParamsPropertyTest),
    pub set_up: unsafe fn(*mut DispatchableTestMessageMayHaveObjectParamsPropertyTest),
    pub tear_down: unsafe fn(*mut DispatchableTestMessageMayHaveObjectParamsPropertyTest),
    pub test_body: unsafe fn(*mut DispatchableTestMessageMayHaveObjectParamsPropertyTest),
    pub setup:
        unsafe fn(*mut DispatchableTestMessageMayHaveObjectParamsPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestMessageMayHaveObjectParamsPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestMessageMayHaveObjectParamsPropertyTestVtable {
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
pub struct DispatchableTestMessageWithUnknownPropertyTest {
    pub base: Test,
}

rt::derives!(DispatchableTestMessageWithUnknownPropertyTest, base: Test);

impl DispatchableTestMessageWithUnknownPropertyTest {
    pub unsafe fn test_body(&self) {
        // This time we set the 'unknown' property, so we are told what's allowed.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        assert_true!(
            convert_json_to_cbor(span_from(c"{\"id\":42,\"unknown\":42}".p()), cbor.p()).ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42,\\\"unknown\\\":42}\"), &cbor) .ok()",
            169
        );
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            171
        );
        expect_true!(
            dispatchable.has_call_id(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()",
            172
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::INVALID_REQUEST".p(),
                    c"dispatchable.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::INVALID_REQUEST),
                    Ptr::to(
                        &mut ({
                            dispatchable.dispatch_error(t.p());
                            t.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        173,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, DispatchResponse);
            dispatchable.dispatch_error(t.p());
            EqHelper::compare::<[i8; 70], _, ()>(
                gtest_ar.p(),
                c"\"Message has property other than 'id', 'method', 'sessionId', 'params'\"".p(),
                c"dispatchable.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"Message has property other than 'id', 'method', 'sessionId', 'params'\0")),
                t.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    176,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_WITH_UNKNOWN_PROPERTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_with_unknown_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_WITH_UNKNOWN_PROPERTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"MessageWithUnknownProperty".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 164)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 164), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 164), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestMessageWithUnknownPropertyTest>(TestFactoryImpl::<DispatchableTestMessageWithUnknownPropertyTest>::new_dispatchable_test_message_with_unknown_property_test())).0).release().cast())
    };
}

impl DispatchableTestMessageWithUnknownPropertyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_MESSAGE_WITH_UNKNOWN_PROPERTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageWithUnknownPropertyTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestMessageWithUnknownPropertyTest),
    pub delete: unsafe fn(*mut DispatchableTestMessageWithUnknownPropertyTest),
    pub set_up: unsafe fn(*mut DispatchableTestMessageWithUnknownPropertyTest),
    pub tear_down: unsafe fn(*mut DispatchableTestMessageWithUnknownPropertyTest),
    pub test_body: unsafe fn(*mut DispatchableTestMessageWithUnknownPropertyTest),
    pub setup: unsafe fn(*mut DispatchableTestMessageWithUnknownPropertyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_MESSAGE_WITH_UNKNOWN_PROPERTY_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestMessageWithUnknownPropertyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestMessageWithUnknownPropertyTestVtable {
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
pub struct DispatchableTestDuplicateMapKeyTest {
    pub base: Test,
}

rt::derives!(DispatchableTestDuplicateMapKeyTest, base: Test);

impl DispatchableTestDuplicateMapKeyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(array<string, 4>, jsons = array::<string, 4> { __elems: [string::with_value(c"{\"id\":42,\"id\":42}".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"{\"params\":null,\"params\":null}".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"{\"method\":\"foo\",\"method\":\"foo\"}".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"{\"sessionId\":\"42\",\"sessionId\":\"42\"}".p(), rt::zeroed!(allocator<i8>))] });
        for json in rt::each(jsons.begin().__i, jsons.end().__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::object!(string, t = add_str_copy(c"json = ".p(), json));
                gtest_trace.construct_string(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    185,
                    t,
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            assert_true!(
                convert_json_to_cbor(span_from_string(json), cbor.p()).ok(),
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                c"json::ConvertJSONToCBOR(SpanFrom(json), &cbor).ok()",
                187
            );
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector(cbor.p()),
                    string_view::new(),
                    Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
                )
            );
            expect_false!(
                dispatchable.ok(),
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                c"dispatchable.ok()",
                189
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, DispatchResponse);
                    EqHelper::compare_dispatch_code(
                        gtest_ar.p(),
                        c"DispatchCode::PARSE_ERROR".p(),
                        c"dispatchable.DispatchError().Code()".p(),
                        Ptr::to(&mut dispatch_code::PARSE_ERROR),
                        Ptr::to(
                            &mut ({
                                dispatchable.dispatch_error(t.p());
                                t.live()
                            })
                            .code(),
                        ),
                    );
                }
                let _gtest_ar = rt::guard(gtest_ar.p());
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                            190,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    PolymorphicMatcher<StartsWithMatcher>,
                    t = starts_with(Ptr::new(rt::literal(b"CBOR: duplicate map key at position \0")))
                );
                rt::object!(
                    PredicateFormatterFromMatcher<PolymorphicMatcher<StartsWithMatcher>>,
                    t_2 = make_predicate_formatter_from_matcher_2::<PolymorphicMatcher<StartsWithMatcher>>(t)
                );
                rt::temp!(t_3, DispatchResponse);
                t_2.call_string::<false>(
                    gtest_ar.p(),
                    c"dispatchable.DispatchError().Message()".p(),
                    ({
                        dispatchable.dispatch_error(t_3.p());
                        t_3.live()
                    })
                    .message(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        192,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
    }
}

pub static DISPATCHABLE_TEST_DUPLICATE_MAP_KEY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_duplicate_map_key_test_test_info() {
    *DISPATCHABLE_TEST_DUPLICATE_MAP_KEY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"DuplicateMapKey".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 179)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 179), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 179), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestDuplicateMapKeyTest>(TestFactoryImpl::<DispatchableTestDuplicateMapKeyTest>::new_dispatchable_test_duplicate_map_key_test())).0).release().cast())
    };
}

impl DispatchableTestDuplicateMapKeyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_DUPLICATE_MAP_KEY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestDuplicateMapKeyTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestDuplicateMapKeyTest),
    pub delete: unsafe fn(*mut DispatchableTestDuplicateMapKeyTest),
    pub set_up: unsafe fn(*mut DispatchableTestDuplicateMapKeyTest),
    pub tear_down: unsafe fn(*mut DispatchableTestDuplicateMapKeyTest),
    pub test_body: unsafe fn(*mut DispatchableTestDuplicateMapKeyTest),
    pub setup: unsafe fn(*mut DispatchableTestDuplicateMapKeyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_DUPLICATE_MAP_KEY_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestDuplicateMapKeyTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestDuplicateMapKeyTestVtable {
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
pub struct DispatchableTestValidMessageParsesOKNoParamsTest {
    pub base: Test,
}

rt::derives!(DispatchableTestValidMessageParsesOKNoParamsTest, base: Test);

impl DispatchableTestValidMessageParsesOKNoParamsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(array<string, 2>, jsons = array::<string, 2> { __elems: [string::with_value(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":\"f421ssvaz4\"}".p(), rt::zeroed!(allocator<i8>)), string::with_value(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":\"f421ssvaz4\",\"params\":null}".p(), rt::zeroed!(allocator<i8>))] });
        for json in rt::each(jsons.begin().__i, jsons.end().__i) {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::object!(string, t = add_str_copy(c"json = ".p(), json));
                gtest_trace.construct_string(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    203,
                    t,
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            assert_true!(
                convert_json_to_cbor(span_from_string(json), cbor.p()).ok(),
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                c"json::ConvertJSONToCBOR(SpanFrom(json), &cbor).ok()",
                205
            );
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector(cbor.p()),
                    string_view::new(),
                    Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
                )
            );
            expect_true!(
                dispatchable.ok(),
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                c"dispatchable.ok()",
                207
            );
            expect_true!(
                dispatchable.has_call_id(),
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                c"dispatchable.HasCallId()",
                208
            );
            expect_eq!(
                Ptr::to(&mut 42),
                Ptr::to(&mut dispatchable.call_id()),
                i32,
                i32,
                c"42",
                c"dispatchable.CallId()",
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                209
            );
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 15], string, ()>(c"\"Foo.executeBar\"".p(), c"std::string(dispatchable.Method().begin(), dispatchable.Method().end())".p(), Ptr::new(rt::literal(b"Foo.executeBar\0")), Ptr::to(&mut rt::scoped(string::with_first(dispatchable.method().begin(), dispatchable.method().end(), rt::zeroed!(allocator<i8>))).0)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                            211,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 11], string, ()>(c"\"f421ssvaz4\"".p(), c"std::string(dispatchable.SessionId().begin(), dispatchable.SessionId().end())".p(), Ptr::new(rt::literal(b"f421ssvaz4\0")), Ptr::to(&mut rt::scoped(string::with_first(dispatchable.session_id().begin(), dispatchable.session_id().end(), rt::zeroed!(allocator<i8>))).0)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                            213,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_true_2!(
                dispatchable.params().empty(),
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                c"dispatchable.Params().empty()",
                214
            );
        }
    }
}

pub static DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_NO_PARAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_valid_message_parses_ok_no_params_test_test_info() {
    *DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_NO_PARAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ValidMessageParsesOK_NoParams".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 196)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 196), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 196), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestValidMessageParsesOKNoParamsTest>(TestFactoryImpl::<DispatchableTestValidMessageParsesOKNoParamsTest>::new_dispatchable_test_valid_message_parses_ok_no_params_test())).0).release().cast())
    };
}

impl DispatchableTestValidMessageParsesOKNoParamsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_NO_PARAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestValidMessageParsesOKNoParamsTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestValidMessageParsesOKNoParamsTest),
    pub delete: unsafe fn(*mut DispatchableTestValidMessageParsesOKNoParamsTest),
    pub set_up: unsafe fn(*mut DispatchableTestValidMessageParsesOKNoParamsTest),
    pub tear_down: unsafe fn(*mut DispatchableTestValidMessageParsesOKNoParamsTest),
    pub test_body: unsafe fn(*mut DispatchableTestValidMessageParsesOKNoParamsTest),
    pub setup: unsafe fn(*mut DispatchableTestValidMessageParsesOKNoParamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_NO_PARAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestValidMessageParsesOKNoParamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestValidMessageParsesOKNoParamsTestVtable {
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
pub struct DispatchableTestValidMessageParsesOKWithParamsTest {
    pub base: Test,
}

rt::derives!(DispatchableTestValidMessageParsesOKWithParamsTest, base: Test);

impl DispatchableTestValidMessageParsesOKWithParamsTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(cbor.p());
        cbor.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"id".p()), cbor.p());
        encode_int32(42, cbor.p());
        encode_string8(span_from(c"method".p()), cbor.p());
        encode_string8(span_from(c"Foo.executeBar".p()), cbor.p());
        encode_string8(span_from(c"params".p()), cbor.p());
        let params_envelope = EnvelopeEncoder::new();
        params_envelope.encode_start(cbor.p());
        // The |Dispatchable| class does not parse into the "params" envelope,
        // so we can stick anything into there for the purpose of this test.
        // For convenience, we use a String8.
        encode_string8(span_from(c"params payload".p()), cbor.p());
        params_envelope.encode_stop(cbor.p());
        encode_string8(span_from(c"sessionId".p()), cbor.p());
        encode_string8(span_from(c"f421ssvaz4".p()), cbor.p());
        cbor.push_back_move(encode_stop());
        envelope.encode_stop(cbor.p());
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::of(c"associated data"),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_true!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            240
        );
        expect_true!(
            dispatchable.has_call_id(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()",
            241
        );
        expect_eq!(
            Ptr::to(&mut 42),
            Ptr::to(&mut dispatchable.call_id()),
            i32,
            i32,
            c"42",
            c"dispatchable.CallId()",
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            242
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 15], string, ()>(c"\"Foo.executeBar\"".p(), c"std::string(dispatchable.Method().begin(), dispatchable.Method().end())".p(), Ptr::new(rt::literal(b"Foo.executeBar\0")), Ptr::to(&mut rt::scoped(string::with_first(dispatchable.method().begin(), dispatchable.method().end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        244,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 11], string, ()>(c"\"f421ssvaz4\"".p(), c"std::string(dispatchable.SessionId().begin(), dispatchable.SessionId().end())".p(), Ptr::new(rt::literal(b"f421ssvaz4\0")), Ptr::to(&mut rt::scoped(string::with_first(dispatchable.session_id().begin(), dispatchable.session_id().end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        246,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(params_tokenizer = CBORTokenizer::construct(dispatchable.params()));
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::ENVELOPE),
            Ptr::to(&mut params_tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"cbor::CBORTokenTag::ENVELOPE",
            c"params_tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            248
        );
        params_tokenizer.enter_envelope();
        assert_eq!(
            Ptr::to(&mut CBORTokenTag::STRING8),
            Ptr::to(&mut params_tokenizer.token_tag()),
            CBORTokenTag,
            CBORTokenTag,
            c"cbor::CBORTokenTag::STRING8",
            c"params_tokenizer.TokenTag()",
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            250
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 15], string, ()>(c"\"params payload\"".p(), c"std::string(params_tokenizer.GetString8().begin(), params_tokenizer.GetString8().end())".p(), Ptr::new(rt::literal(b"params payload\0")), Ptr::to(&mut rt::scoped(string::with_first(params_tokenizer.get_string8().begin(), params_tokenizer.get_string8().end(), rt::zeroed!(allocator<i8>))).0)));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        252,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<string_view, [i8; 16], ()>(c"dispatchable.AssociatedData()".p(), c"\"associated data\"".p(), Ptr::to(&mut dispatchable.associated_data()), Ptr::new(rt::literal(b"associated data\0"))));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    253,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_WITH_PARAMS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_valid_message_parses_ok_with_params_test_test_info() {
    *DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_WITH_PARAMS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"ValidMessageParsesOK_WithParams".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 218)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 218), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 218), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestValidMessageParsesOKWithParamsTest>(TestFactoryImpl::<DispatchableTestValidMessageParsesOKWithParamsTest>::new_dispatchable_test_valid_message_parses_ok_with_params_test())).0).release().cast())
    };
}

impl DispatchableTestValidMessageParsesOKWithParamsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_WITH_PARAMS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestValidMessageParsesOKWithParamsTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestValidMessageParsesOKWithParamsTest),
    pub delete: unsafe fn(*mut DispatchableTestValidMessageParsesOKWithParamsTest),
    pub set_up: unsafe fn(*mut DispatchableTestValidMessageParsesOKWithParamsTest),
    pub tear_down: unsafe fn(*mut DispatchableTestValidMessageParsesOKWithParamsTest),
    pub test_body: unsafe fn(*mut DispatchableTestValidMessageParsesOKWithParamsTest),
    pub setup: unsafe fn(*mut DispatchableTestValidMessageParsesOKWithParamsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_WITH_PARAMS_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestValidMessageParsesOKWithParamsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestValidMessageParsesOKWithParamsTestVtable {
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
pub struct DispatchableTestFaultyCBORTrailingJunkTest {
    pub base: Test,
}

rt::derives!(DispatchableTestFaultyCBORTrailingJunkTest, base: Test);

impl DispatchableTestFaultyCBORTrailingJunkTest {
    pub unsafe fn test_body(&self) {
        // In addition to the higher level parsing errors, we also catch CBOR
        // structural corruption. E.g., in this case, the message would be
        // OK but has some extra trailing bytes.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        let envelope = EnvelopeEncoder::new();
        envelope.encode_start(cbor.p());
        cbor.push_back_move(encode_indefinite_length_map_start());
        encode_string8(span_from(c"id".p()), cbor.p());
        encode_int32(42, cbor.p());
        encode_string8(span_from(c"method".p()), cbor.p());
        encode_string8(span_from(c"Foo.executeBar".p()), cbor.p());
        encode_string8(span_from(c"sessionId".p()), cbor.p());
        encode_string8(span_from(c"f421ssvaz4".p()), cbor.p());
        cbor.push_back_move(encode_stop());
        envelope.encode_stop(cbor.p());
        let trailing_junk_pos = cbor.size();
        cbor.push_back_move(b't');
        cbor.push_back_move(b'r');
        cbor.push_back_move(b'a');
        cbor.push_back_move(b'i');
        cbor.push_back_move(b'l');
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(cbor.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        expect_false!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            279
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    gtest_ar.p(),
                    c"DispatchCode::PARSE_ERROR".p(),
                    c"dispatchable.DispatchError().Code()".p(),
                    Ptr::to(&mut dispatch_code::PARSE_ERROR),
                    Ptr::to(
                        &mut ({
                            dispatchable.dispatch_error(t_2.p());
                            t_2.live()
                        })
                        .code(),
                    ),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t_2 = Message::construct());
                rt::object!(
                    t_3 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        280,
                        gtest_ar.failure_message()
                    )
                );
                t_3.assign(t_2);
            }
        }
        expect_eq!(
            Ptr::to(&mut 57),
            trailing_junk_pos.p(),
            u32,
            usize,
            c"57u",
            c"trailing_junk_pos",
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            281
        );
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t_2, DispatchResponse);
            dispatchable.dispatch_error(t_2.p());
            EqHelper::compare::<[i8; 35], _, ()>(
                gtest_ar.p(),
                c"\"CBOR: trailing junk at position 57\"".p(),
                c"dispatchable.DispatchError().Message()".p(),
                Ptr::new(rt::literal(b"CBOR: trailing junk at position 57\0")),
                t_2.live().message(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t_2 = Message::construct());
            rt::object!(
                t_3 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    283,
                    gtest_ar.failure_message()
                )
            );
            t_3.assign(t_2);
        }
    }
}

pub static DISPATCHABLE_TEST_FAULTY_CBOR_TRAILING_JUNK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_faulty_cbor_trailing_junk_test_test_info() {
    *DISPATCHABLE_TEST_FAULTY_CBOR_TRAILING_JUNK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DispatchableTest".p(), rt::zeroed!(allocator<i8>))).0), c"FaultyCBORTrailingJunk".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 256)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 256), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 256), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDispatchableTestFaultyCBORTrailingJunkTest>(TestFactoryImpl::<DispatchableTestFaultyCBORTrailingJunkTest>::new_dispatchable_test_faulty_cbor_trailing_junk_test())).0).release().cast())
    };
}

impl DispatchableTestFaultyCBORTrailingJunkTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DISPATCHABLE_TEST_FAULTY_CBOR_TRAILING_JUNK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestFaultyCBORTrailingJunkTestVtable {
    pub destroy: unsafe fn(*mut DispatchableTestFaultyCBORTrailingJunkTest),
    pub delete: unsafe fn(*mut DispatchableTestFaultyCBORTrailingJunkTest),
    pub set_up: unsafe fn(*mut DispatchableTestFaultyCBORTrailingJunkTest),
    pub tear_down: unsafe fn(*mut DispatchableTestFaultyCBORTrailingJunkTest),
    pub test_body: unsafe fn(*mut DispatchableTestFaultyCBORTrailingJunkTest),
    pub setup: unsafe fn(*mut DispatchableTestFaultyCBORTrailingJunkTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DISPATCHABLE_TEST_FAULTY_CBOR_TRAILING_JUNK_TEST_VTABLE: rt::Const<(
    rt::VTable<DispatchableTestFaultyCBORTrailingJunkTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DispatchableTestFaultyCBORTrailingJunkTestVtable {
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

/// =============================================================================
/// Helpers for creating protocol cresponses and notifications.
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateErrorResponseTestSmokeTestTest {
    pub base: Test,
}

rt::derives!(CreateErrorResponseTestSmokeTestTest, base: Test);

impl CreateErrorResponseTestSmokeTestTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = {
            rt::scoped!(string, t = string::with_value(c"invalid params message".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(t_2 = DispatchResponse::invalid_params(t.p()));
            create_error_response(42, t_2)
        });
        rt::scoped!(string, json = string::new());
        let status: Status = {
            rt::object!(vector<u8, allocator<u8>>, t = serializable.serialize());
            convert_cbor_to_json_string(span_from_vector(t), json.p())
        };
        assert_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc", c"status.ok()", 295);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 69], string, ()>(c"\"{\\\"id\\\":42,\\\"error\\\":\" \"{\\\"code\\\":-32602,\" \"\\\"message\\\":\\\"invalid params message\\\"}}\"".p(), c"json".p(), Ptr::new(rt::literal(b"{\"id\":42,\"error\":{\"code\":-32602,\"message\":\"invalid params message\"}}\0")), json.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    300,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CREATE_ERROR_RESPONSE_TEST_SMOKE_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_create_error_response_test_smoke_test_test_test_info() {
    *CREATE_ERROR_RESPONSE_TEST_SMOKE_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CreateErrorResponseTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmokeTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 289)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 289), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCreateErrorResponseTestSmokeTestTest>(TestFactoryImpl::<CreateErrorResponseTestSmokeTestTest>::new_create_error_response_test_smoke_test_test())).0).release().cast())
    };
}

impl CreateErrorResponseTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CREATE_ERROR_RESPONSE_TEST_SMOKE_TEST_TEST_VTABLE));
        // =============================================================================
        // Helpers for creating protocol cresponses and notifications.
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateErrorResponseTestSmokeTestTestVtable {
    pub destroy: unsafe fn(*mut CreateErrorResponseTestSmokeTestTest),
    pub delete: unsafe fn(*mut CreateErrorResponseTestSmokeTestTest),
    pub set_up: unsafe fn(*mut CreateErrorResponseTestSmokeTestTest),
    pub tear_down: unsafe fn(*mut CreateErrorResponseTestSmokeTestTest),
    pub test_body: unsafe fn(*mut CreateErrorResponseTestSmokeTestTest),
    pub setup: unsafe fn(*mut CreateErrorResponseTestSmokeTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CREATE_ERROR_RESPONSE_TEST_SMOKE_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<CreateErrorResponseTestSmokeTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CreateErrorResponseTestSmokeTestTestVtable {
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
pub struct CreateErrorNotificationTestSmokeTestTest {
    pub base: Test,
}

rt::derives!(CreateErrorNotificationTestSmokeTestTest, base: Test);

impl CreateErrorNotificationTestSmokeTestTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = {
            rt::scoped!(string, t = string::with_value(c"oops!".p(), rt::zeroed!(allocator<i8>)));
            rt::object!(t_2 = DispatchResponse::invalid_request(t.p()));
            create_error_notification(t_2)
        });
        rt::scoped!(string, json = string::new());
        let status: Status = {
            rt::object!(vector<u8, allocator<u8>>, t = serializable.serialize());
            convert_cbor_to_json_string(span_from_vector(t), json.p())
        };
        assert_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc", c"status.ok()", 309);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 44], string, ()>(c"\"{\\\"error\\\":{\\\"code\\\":-32600,\\\"message\\\":\\\"oops!\\\"}}\"".p(), c"json".p(), Ptr::new(rt::literal(b"{\"error\":{\"code\":-32600,\"message\":\"oops!\"}}\0")), json.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    310,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CREATE_ERROR_NOTIFICATION_TEST_SMOKE_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_create_error_notification_test_smoke_test_test_test_info() {
    *CREATE_ERROR_NOTIFICATION_TEST_SMOKE_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CreateErrorNotificationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmokeTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 303)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 303), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 303), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCreateErrorNotificationTestSmokeTestTest>(TestFactoryImpl::<CreateErrorNotificationTestSmokeTestTest>::new_create_error_notification_test_smoke_test_test())).0).release().cast())
    };
}

impl CreateErrorNotificationTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CREATE_ERROR_NOTIFICATION_TEST_SMOKE_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateErrorNotificationTestSmokeTestTestVtable {
    pub destroy: unsafe fn(*mut CreateErrorNotificationTestSmokeTestTest),
    pub delete: unsafe fn(*mut CreateErrorNotificationTestSmokeTestTest),
    pub set_up: unsafe fn(*mut CreateErrorNotificationTestSmokeTestTest),
    pub tear_down: unsafe fn(*mut CreateErrorNotificationTestSmokeTestTest),
    pub test_body: unsafe fn(*mut CreateErrorNotificationTestSmokeTestTest),
    pub setup: unsafe fn(*mut CreateErrorNotificationTestSmokeTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CREATE_ERROR_NOTIFICATION_TEST_SMOKE_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<CreateErrorNotificationTestSmokeTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CreateErrorNotificationTestSmokeTestTestVtable {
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
pub struct CreateResponseTestSmokeTestTest {
    pub base: Test,
}

rt::derives!(CreateResponseTestSmokeTestTest, base: Test);

impl CreateResponseTestSmokeTestTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = create_response(42, unique_ptr::from_ptrrtcvoid(Ptr::null())));
        rt::scoped!(string, json = string::new());
        let status: Status = {
            rt::object!(vector<u8, allocator<u8>>, t = serializable.serialize());
            convert_cbor_to_json_string(span_from_vector(t), json.p())
        };
        assert_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc", c"status.ok()", 318);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 22], string, ()>(c"\"{\\\"id\\\":42,\\\"result\\\":{}}\"".p(), c"json".p(), Ptr::new(rt::literal(b"{\"id\":42,\"result\":{}}\0")), json.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    319,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CREATE_RESPONSE_TEST_SMOKE_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_create_response_test_smoke_test_test_test_info() {
    *CREATE_RESPONSE_TEST_SMOKE_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"CreateResponseTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SmokeTest".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    313,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                313,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                313,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrCreateResponseTestSmokeTestTest>(
                    TestFactoryImpl::<CreateResponseTestSmokeTestTest>::new_create_response_test_smoke_test_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl CreateResponseTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CREATE_RESPONSE_TEST_SMOKE_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateResponseTestSmokeTestTestVtable {
    pub destroy: unsafe fn(*mut CreateResponseTestSmokeTestTest),
    pub delete: unsafe fn(*mut CreateResponseTestSmokeTestTest),
    pub set_up: unsafe fn(*mut CreateResponseTestSmokeTestTest),
    pub tear_down: unsafe fn(*mut CreateResponseTestSmokeTestTest),
    pub test_body: unsafe fn(*mut CreateResponseTestSmokeTestTest),
    pub setup: unsafe fn(*mut CreateResponseTestSmokeTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CREATE_RESPONSE_TEST_SMOKE_TEST_TEST_VTABLE: rt::Const<
    (rt::VTable<CreateResponseTestSmokeTestTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CreateResponseTestSmokeTestTestVtable {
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
pub struct CreateNotificationTestSmokeTestTest {
    pub base: Test,
}

rt::derives!(CreateNotificationTestSmokeTestTest, base: Test);

impl CreateNotificationTestSmokeTestTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = create_notification(c"Foo.bar".p(), unique_ptr::from_ptrrtcvoid(Ptr::null())));
        rt::scoped!(string, json = string::new());
        let status: Status = {
            rt::object!(vector<u8, allocator<u8>>, t = serializable.serialize());
            convert_cbor_to_json_string(span_from_vector(t), json.p())
        };
        assert_true!(status.ok(), c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc", c"status.ok()", 327);
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 33], string, ()>(c"\"{\\\"method\\\":\\\"Foo.bar\\\",\\\"params\\\":{}}\"".p(), c"json".p(), Ptr::new(rt::literal(b"{\"method\":\"Foo.bar\",\"params\":{}}\0")), json.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    328,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static CREATE_NOTIFICATION_TEST_SMOKE_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_create_notification_test_smoke_test_test_test_info() {
    *CREATE_NOTIFICATION_TEST_SMOKE_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"CreateNotificationTest".p(), rt::zeroed!(allocator<i8>))).0), c"SmokeTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 322)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 322), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 322), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrCreateNotificationTestSmokeTestTest>(TestFactoryImpl::<CreateNotificationTestSmokeTestTest>::new_create_notification_test_smoke_test_test())).0).release().cast())
    };
}

impl CreateNotificationTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(CREATE_NOTIFICATION_TEST_SMOKE_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateNotificationTestSmokeTestTestVtable {
    pub destroy: unsafe fn(*mut CreateNotificationTestSmokeTestTest),
    pub delete: unsafe fn(*mut CreateNotificationTestSmokeTestTest),
    pub set_up: unsafe fn(*mut CreateNotificationTestSmokeTestTest),
    pub tear_down: unsafe fn(*mut CreateNotificationTestSmokeTestTest),
    pub test_body: unsafe fn(*mut CreateNotificationTestSmokeTestTest),
    pub setup: unsafe fn(*mut CreateNotificationTestSmokeTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static CREATE_NOTIFICATION_TEST_SMOKE_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<CreateNotificationTestSmokeTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: CreateNotificationTestSmokeTestTestVtable {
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

/// =============================================================================
/// UberDispatcher - dispatches between domains (backends).
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestChannel {
    pub base: FrontendChannel,
    pub cbor: vector<u8, allocator<u8>>,
}

rt::derives!(TestChannel, base: FrontendChannel);

impl TestChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FrontendChannel::new(), cbor: vector::new() };
        this.vptr = Ptr::new(rt::table!(TEST_CHANNEL_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_CHANNEL_VTABLE));
        self.cbor.destroy();
        FrontendChannel::destroy(self);
    }

    #[inline]
    pub unsafe fn json(&self, ret: Ptr<string>) {
        *ret.m() = string::new();
        let _json = rt::guard(ret);
        convert_cbor_to_json_string(span_from_vector(self.cbor.p()), ret);
        core::mem::forget(_json);
    }

    #[inline]
    pub unsafe fn send_protocol_response(
        &self,
        call_id: i32,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(message.p());
        rt::object!(vector<u8, allocator<u8>>, t = message.serialize());
        self.cbor.assign_move(t);
    }

    #[inline]
    pub unsafe fn send_protocol_notification(
        &self,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(message.p());
        rt::object!(vector<u8, allocator<u8>>, t = message.serialize());
        self.cbor.assign_move(t);
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestChannelVtable {
    pub destroy: unsafe fn(*mut TestChannel),
    pub delete: unsafe fn(*mut TestChannel),
    pub send_protocol_response: unsafe fn(*mut TestChannel, i32, usize),
    pub send_protocol_notification: unsafe fn(*mut TestChannel, usize),
    pub flush_protocol_notifications: unsafe fn(*mut TestChannel),
}

impl rt::Destroy for TestChannel {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestChannel) { TestChannel::destroy(&*this) }
}

pub static TEST_CHANNEL_VTABLE: rt::Const<(rt::VTable<TestChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestChannelVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        send_protocol_response: |p0, p1, p2| unsafe { (*p0).send_protocol_response(p1, rt::same_bytes(p2)) },
        send_protocol_notification: |p0, p1| unsafe { (*p0).send_protocol_notification(rt::same_bytes(p1)) },
        flush_protocol_notifications: |p0| unsafe { (*p0).flush_protocol_notifications() },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTestMethodNotFoundTest {
    pub base: Test,
}

rt::derives!(UberDispatcherTestMethodNotFoundTest, base: Test);

impl UberDispatcherTestMethodNotFoundTest {
    pub unsafe fn test_body(&self) {
        // No domain dispatchers are registered, so unsuprisingly, we'll get a method
        // not found error and can see that DispatchResult::MethodFound() yields
        // false.
        rt::scoped!(TestChannel, channel = TestChannel::new());
        rt::object!(dispatcher = UberDispatcher::construct(channel.p().cast()));
        rt::scoped!(vector<u8, allocator<u8>>, message = vector::<u8, allocator<u8>>::new());
        convert_json_to_cbor(span_from(c"{\"id\":42,\"method\":\"Foo.bar\"}".p()), message.p());
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector(message.p()),
                string_view::new(),
                Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
            )
        );
        assert_true!(
            dispatchable.ok(),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.ok()",
            368
        );
        dispatcher.dispatch(dispatchable);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            channel.json(t.p());
            EqHelper::compare::<[i8; 69], string, ()>(gtest_ar.p(), c"\"{\\\"id\\\":42,\\\"error\\\":\" \"{\\\"code\\\":-32601,\\\"message\\\":\\\"'Foo.bar' wasn't found\\\"}}\"".p(), c"channel.JSON()".p(), Ptr::new(rt::literal(b"{\"id\":42,\"error\":{\"code\":-32601,\"message\":\"'Foo.bar' wasn't found\"}}\0")), t.live());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    373,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static UBER_DISPATCHER_TEST_METHOD_NOT_FOUND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_uber_dispatcher_test_method_not_found_test_test_info() {
    *UBER_DISPATCHER_TEST_METHOD_NOT_FOUND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UberDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"MethodNotFound".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 358)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 358), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 358), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUberDispatcherTestMethodNotFoundTest>(TestFactoryImpl::<UberDispatcherTestMethodNotFoundTest>::new_uber_dispatcher_test_method_not_found_test())).0).release().cast())
    };
}

impl UberDispatcherTestMethodNotFoundTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UBER_DISPATCHER_TEST_METHOD_NOT_FOUND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTestMethodNotFoundTestVtable {
    pub destroy: unsafe fn(*mut UberDispatcherTestMethodNotFoundTest),
    pub delete: unsafe fn(*mut UberDispatcherTestMethodNotFoundTest),
    pub set_up: unsafe fn(*mut UberDispatcherTestMethodNotFoundTest),
    pub tear_down: unsafe fn(*mut UberDispatcherTestMethodNotFoundTest),
    pub test_body: unsafe fn(*mut UberDispatcherTestMethodNotFoundTest),
    pub setup: unsafe fn(*mut UberDispatcherTestMethodNotFoundTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UBER_DISPATCHER_TEST_METHOD_NOT_FOUND_TEST_VTABLE: rt::Const<(
    rt::VTable<UberDispatcherTestMethodNotFoundTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UberDispatcherTestMethodNotFoundTestVtable {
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

/// A domain dispatcher which captured dispatched and executed commands in fields
/// for testing.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDomain {
    pub base: DomainDispatcher,
    pub dispatched_commands: vector<string, allocator<string>>,
    pub executed_commands: vector<i32, allocator<i32>>,
}

rt::derives!(TestDomain, base: DomainDispatcher);

impl TestDomain {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TestDomainVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(TEST_DOMAIN_VTABLE));
        self.executed_commands.destroy();
        self.dispatched_commands.destroy_2();
        DomainDispatcher::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, channel: Ptr<FrontendChannel>) {
        DomainDispatcher::construct(self, channel);
        self.m().vptr = Ptr::new(rt::table!(TEST_DOMAIN_VTABLE));
        self.m().dispatched_commands = vector::<string, allocator<string>>::new();
        self.m().executed_commands = vector::<i32, allocator<i32>>::new();
    }

    #[inline]
    pub unsafe fn dispatch(&self, command_name: span<u8>, dispatchable: Ptr<Dispatchable>) -> bool {
        self.dispatched_commands.push_back(Ptr::to(
            &mut rt::scoped(string::with_first(command_name.begin(), command_name.end(), rt::zeroed!(allocator<i8>))).0,
        ));
        self.executed_commands.push_back_move(dispatchable.call_id());
        true
    }

    /// Command names of the dispatched commands.
    #[inline]
    pub unsafe fn dispatched_commands(&self, ret: Ptr<vector<string, allocator<string>>>) {
        *ret.m() = vector::new_copy_vector(self.dispatched_commands.p());
    }

    /// Call ids of the executed commands.
    #[inline]
    pub unsafe fn executed_commands(&self, ret: Ptr<vector<i32, allocator<i32>>>) {
        *ret.m() = vector::new_copy(self.executed_commands.p());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDomainVtable {
    pub destroy: unsafe fn(*mut TestDomain),
    pub delete: unsafe fn(*mut TestDomain),
    pub dispatch: unsafe fn(*mut TestDomain, span<u8>, *mut Dispatchable) -> bool,
}

pub static TEST_DOMAIN_VTABLE: rt::Const<(rt::VTable<TestDomainVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: TestDomainVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        dispatch: |p0, p1, p2| unsafe { (*p0).dispatch(p1, Ptr::new(p2)) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTestDispatchingToDomainWithRedirectsTest {
    pub base: Test,
}

rt::derives!(UberDispatcherTestDispatchingToDomainWithRedirectsTest, base: Test);

impl UberDispatcherTestDispatchingToDomainWithRedirectsTest {
    pub unsafe fn test_body(&self) {
        // This time, we register two domain dispatchers (Foo and Bar) and issue one
        // command 'Foo.execute' which executes on Foo and one command 'Foo.redirect'
        // which executes as 'Bar.redirected'.
        rt::scoped!(TestChannel, channel = TestChannel::new());
        rt::object!(dispatcher = UberDispatcher::construct(channel.p().cast()));
        rt::scoped!(unique_ptr<TestDomain, default_delete<TestDomain>>, foo_dispatcher = make_unique_test_domain(channel.p().cast()));
        let foo = foo_dispatcher.get();
        rt::scoped!(unique_ptr<TestDomain, default_delete<TestDomain>>, bar_dispatcher = make_unique_test_domain(channel.p().cast()));
        let bar = bar_dispatcher.get();
        dispatcher.wire_backend(
            span_from(c"Foo".p()),
            Ptr::to(
                &mut rt::scoped(VectorU8PairU8::from_initializer_list_initializer_list(InitializerListU8::of(&[
                    pair::with_u1(span_from(c"Foo.redirect".p()), span_from(c"Bar.redirected".p())),
                ])))
                .0,
            ),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr(foo_dispatcher.p()),
        );
        dispatcher.wire_backend(
            span_from(c"Bar".p()),
            Ptr::to(&mut rt::scoped(VectorU8PairU8::new()).0),
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr(bar_dispatcher.p()),
        );
        {
            rt::scoped!(vector<u8, allocator<u8>>, message = vector::<u8, allocator<u8>>::new());
            convert_json_to_cbor(span_from(c"{\"id\":42,\"method\":\"Foo.execute\"}".p()), message.p());
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector(message.p()),
                    string_view::new(),
                    Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
                )
            );
            assert_true!(
                dispatchable.ok(),
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                c"dispatchable.ok()",
                424
            );
            dispatcher.dispatch(dispatchable);
        }
        {
            rt::scoped!(vector<u8, allocator<u8>>, message = vector::<u8, allocator<u8>>::new());
            convert_json_to_cbor(span_from(c"{\"id\":43,\"method\":\"Foo.redirect\"}".p()), message.p());
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector(message.p()),
                    string_view::new(),
                    Ptr::to(&mut rt::scoped(function_28::from_ptrrtcvoid(Ptr::null())).0)
                )
            );
            assert_true!(
                dispatchable.ok(),
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
                c"dispatchable.ok()",
                432
            );
            dispatcher.dispatch(dispatchable);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let a = make_predicate_formatter_from_matcher(elements_are::<8>(Ptr::new(rt::literal(b"execute\0"))));
                rt::temp!(t, vector<string, allocator<string>>);
                foo.dispatched_commands(t.p());
                a.call_2::<vector<string, allocator<string>>, MatcherString, string, 0>(
                    gtest_ar.p(),
                    c"foo->DispatchedCommands()".p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        435,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let a = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1_2>(42));
                rt::temp!(t, vector<i32, allocator<i32>>);
                foo.executed_commands(t.p());
                a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(
                    gtest_ar.p(),
                    c"foo->ExecutedCommands()".p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        436,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                let a =
                    make_predicate_formatter_from_matcher(elements_are::<11>(Ptr::new(rt::literal(b"redirected\0"))));
                rt::temp!(t, vector<string, allocator<string>>);
                bar.dispatched_commands(t.p());
                a.call_2::<vector<string, allocator<string>>, MatcherString, string, 0>(
                    gtest_ar.p(),
                    c"bar->DispatchedCommands()".p(),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                        437,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            let a = make_predicate_formatter_from_matcher(elements_are_with_matcher::<_, tuple_1_2>(43));
            rt::temp!(t, vector<i32, allocator<i32>>);
            bar.executed_commands(t.p());
            a.call_2::<vector<i32, allocator<i32>>, Matcher<Ptr<i32>, i32>, i32, 0>(
                gtest_ar.p(),
                c"bar->ExecutedCommands()".p(),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(),
                    438,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static UBER_DISPATCHER_TEST_DISPATCHING_TO_DOMAIN_WITH_REDIRECTS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_uber_dispatcher_test_dispatching_to_domain_with_redirects_test_test_info() {
    *UBER_DISPATCHER_TEST_DISPATCHING_TO_DOMAIN_WITH_REDIRECTS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"UberDispatcherTest".p(), rt::zeroed!(allocator<i8>))).0), c"DispatchingToDomainWithRedirects".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), rt::zeroed!(allocator<i8>))).0), 403)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 403), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".p(), 403), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrUberDispatcherTestDispatchingToDomainWithRedirectsTest>(TestFactoryImpl::<UberDispatcherTestDispatchingToDomainWithRedirectsTest>::new_uber_dispatcher_test_dispatching_to_domain_with_redirects_test())).0).release().cast())
    };
}

impl UberDispatcherTestDispatchingToDomainWithRedirectsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(UBER_DISPATCHER_TEST_DISPATCHING_TO_DOMAIN_WITH_REDIRECTS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTestDispatchingToDomainWithRedirectsTestVtable {
    pub destroy: unsafe fn(*mut UberDispatcherTestDispatchingToDomainWithRedirectsTest),
    pub delete: unsafe fn(*mut UberDispatcherTestDispatchingToDomainWithRedirectsTest),
    pub set_up: unsafe fn(*mut UberDispatcherTestDispatchingToDomainWithRedirectsTest),
    pub tear_down: unsafe fn(*mut UberDispatcherTestDispatchingToDomainWithRedirectsTest),
    pub test_body: unsafe fn(*mut UberDispatcherTestDispatchingToDomainWithRedirectsTest),
    pub setup:
        unsafe fn(*mut UberDispatcherTestDispatchingToDomainWithRedirectsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static UBER_DISPATCHER_TEST_DISPATCHING_TO_DOMAIN_WITH_REDIRECTS_TEST_VTABLE: rt::Const<(
    rt::VTable<UberDispatcherTestDispatchingToDomainWithRedirectsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: UberDispatcherTestDispatchingToDomainWithRedirectsTestVtable {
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
