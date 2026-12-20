// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/dispatch_test.cc

use crate::lib::array::array;
use crate::lib::functional::function_28;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    Delete, UniquePtrCreateErrorNotificationTestSmokeTestTest, UniquePtrCreateErrorResponseTestSmokeTestTest,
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
use crate::lib::tuple::{tuple_1, tuple_1_3};
use crate::lib::utility::PairU8SpanU8;
use crate::lib::vector::vector;
use crate::test_::unittests::copies::lib::memory::make_unique_0_test_domain;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    StartsWithMatcher, starts_with,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, PredicateFormatterFromMatcher, elements_are_3, elements_are_i8,
    make_predicate_formatter_from_matcher, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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

/// =============================================================================
/// DispatchResponse - Error status and chaining / fall through
/// =============================================================================
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestOKTest {
    pub base: Test,
}

impl DispatchResponseTestOKTest {
    pub unsafe fn test_body(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::SUCCESS".as_ptr(),
                    c"DispatchResponse::Success().Code()".as_ptr(),
                    &dispatch_code::SUCCESS,
                    &DispatchResponse::code({
                        DispatchResponse::success(t.p());
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        19,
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
                    rt::temp!(t, DispatchResponse);
                    DispatchResponse::success(t.p());
                    AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(DispatchResponse::is_success(t.live())),
                        expected_result: true,
                    }
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        20,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"DispatchResponse::Success().IsSuccess()".as_ptr(),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"OK".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                18,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                18,
            ),
            UniquePtrDispatchResponseTestOKTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DispatchResponseTestOKTest>,
                    UniquePtrDispatchResponseTestOKTest,
                >(
                    TestFactoryImpl::<DispatchResponseTestOKTest>::new_dispatch_response_test_ok_test()
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestOKTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCH_RESPONSE_TEST_OK_TEST_VTABLE);
        // =============================================================================
        // DispatchResponse - Error status and chaining / fall through
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: DispatchResponseTestOKTestVtable {
            destroy: DispatchResponseTestOKTest::destroy,
            delete: |p0| unsafe {
                DispatchResponseTestOKTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DispatchResponseTestOKTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestServerErrorTest {
    pub base: Test,
}

impl DispatchResponseTestServerErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            error = DispatchResponse::server_error(
                &mut rt::scoped(string::with_s(c"Oops!".as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        expect_false!(
            DispatchResponse::is_success(error),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"error.IsSuccess()"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_dispatch_code(
                &raw mut gtest_ar,
                c"DispatchCode::SERVER_ERROR".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::SERVER_ERROR,
                &DispatchResponse::code(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 6], string>(
                &raw mut gtest_ar,
                c"\"Oops!\"".as_ptr(),
                c"error.Message()".as_ptr(),
                rt::literal(b"Oops!\0"),
                DispatchResponse::message(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_SERVER_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_server_error_test_test_info() {
    *DISPATCH_RESPONSE_TEST_SERVER_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ServerError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 23)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 23), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 23), UniquePtrDispatchResponseTestServerErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchResponseTestServerErrorTest>, UniquePtrDispatchResponseTestServerErrorTest>(TestFactoryImpl::<DispatchResponseTestServerErrorTest>::new_dispatch_response_test_server_error_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchResponseTestServerErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCH_RESPONSE_TEST_SERVER_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchResponseTestServerErrorTestVtable {
        destroy: DispatchResponseTestServerErrorTest::destroy,
        delete: |p0| unsafe {
            DispatchResponseTestServerErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchResponseTestServerErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestSessionNotFoundTest {
    pub base: Test,
}

impl DispatchResponseTestSessionNotFoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            error = DispatchResponse::session_not_found(
                &mut rt::scoped(string::with_s(c"OMG!".as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DispatchResponse::is_success(error)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        32,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_dispatch_code(
                &raw mut gtest_ar,
                c"DispatchCode::SESSION_NOT_FOUND".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::SESSION_NOT_FOUND,
                &DispatchResponse::code(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 5], string>(
                &raw mut gtest_ar,
                c"\"OMG!\"".as_ptr(),
                c"error.Message()".as_ptr(),
                rt::literal(b"OMG!\0"),
                DispatchResponse::message(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_SESSION_NOT_FOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_session_not_found_test_test_info() {
    *DISPATCH_RESPONSE_TEST_SESSION_NOT_FOUND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SessionNotFound".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 30)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 30), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 30), UniquePtrDispatchResponseTestSessionNotFoundTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchResponseTestSessionNotFoundTest>, UniquePtrDispatchResponseTestSessionNotFoundTest>(TestFactoryImpl::<DispatchResponseTestSessionNotFoundTest>::new_dispatch_response_test_session_not_found_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchResponseTestSessionNotFoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCH_RESPONSE_TEST_SESSION_NOT_FOUND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchResponseTestSessionNotFoundTestVtable {
        destroy: DispatchResponseTestSessionNotFoundTest::destroy,
        delete: |p0| unsafe {
            DispatchResponseTestSessionNotFoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchResponseTestSessionNotFoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestInternalErrorTest {
    pub base: Test,
}

impl DispatchResponseTestInternalErrorTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(error = DispatchResponse::internal_error());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DispatchResponse::is_success(error)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        39,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_dispatch_code(
                &raw mut gtest_ar,
                c"DispatchCode::INTERNAL_ERROR".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::INTERNAL_ERROR,
                &DispatchResponse::code(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 15], string>(
                &raw mut gtest_ar,
                c"\"Internal error\"".as_ptr(),
                c"error.Message()".as_ptr(),
                rt::literal(b"Internal error\0"),
                DispatchResponse::message(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_INTERNAL_ERROR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_internal_error_test_test_info() {
    *DISPATCH_RESPONSE_TEST_INTERNAL_ERROR_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InternalError".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 37)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 37), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 37), UniquePtrDispatchResponseTestInternalErrorTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchResponseTestInternalErrorTest>, UniquePtrDispatchResponseTestInternalErrorTest>(TestFactoryImpl::<DispatchResponseTestInternalErrorTest>::new_dispatch_response_test_internal_error_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchResponseTestInternalErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCH_RESPONSE_TEST_INTERNAL_ERROR_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchResponseTestInternalErrorTestVtable {
        destroy: DispatchResponseTestInternalErrorTest::destroy,
        delete: |p0| unsafe {
            DispatchResponseTestInternalErrorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchResponseTestInternalErrorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestInvalidParamsTest {
    pub base: Test,
}

impl DispatchResponseTestInvalidParamsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            error = DispatchResponse::invalid_params(
                &mut rt::scoped(string::with_s(c"too cool".as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DispatchResponse::is_success(error)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        46,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_dispatch_code(
                &raw mut gtest_ar,
                c"DispatchCode::INVALID_PARAMS".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::INVALID_PARAMS,
                &DispatchResponse::code(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 9], string>(
                &raw mut gtest_ar,
                c"\"too cool\"".as_ptr(),
                c"error.Message()".as_ptr(),
                rt::literal(b"too cool\0"),
                DispatchResponse::message(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_INVALID_PARAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_invalid_params_test_test_info() {
    *DISPATCH_RESPONSE_TEST_INVALID_PARAMS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InvalidParams".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 44)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 44), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 44), UniquePtrDispatchResponseTestInvalidParamsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchResponseTestInvalidParamsTest>, UniquePtrDispatchResponseTestInvalidParamsTest>(TestFactoryImpl::<DispatchResponseTestInvalidParamsTest>::new_dispatch_response_test_invalid_params_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchResponseTestInvalidParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCH_RESPONSE_TEST_INVALID_PARAMS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchResponseTestInvalidParamsTestVtable {
        destroy: DispatchResponseTestInvalidParamsTest::destroy,
        delete: |p0| unsafe {
            DispatchResponseTestInvalidParamsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchResponseTestInvalidParamsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestFallThroughTest {
    pub base: Test,
}

impl DispatchResponseTestFallThroughTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(error = DispatchResponse::fall_through());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DispatchResponse::is_success(error)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        53,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DispatchResponse::is_fall_through(error)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        54,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"error.IsFallThrough()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_dispatch_code(
                &raw mut gtest_ar,
                c"DispatchCode::FALL_THROUGH".as_ptr(),
                c"error.Code()".as_ptr(),
                &dispatch_code::FALL_THROUGH,
                &DispatchResponse::code(error),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_FALL_THROUGH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_fall_through_test_test_info() {
    *DISPATCH_RESPONSE_TEST_FALL_THROUGH_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FallThrough".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 51)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 51), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 51), UniquePtrDispatchResponseTestFallThroughTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchResponseTestFallThroughTest>, UniquePtrDispatchResponseTestFallThroughTest>(TestFactoryImpl::<DispatchResponseTestFallThroughTest>::new_dispatch_response_test_fall_through_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchResponseTestFallThroughTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCH_RESPONSE_TEST_FALL_THROUGH_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchResponseTestFallThroughTestVtable {
        destroy: DispatchResponseTestFallThroughTest::destroy,
        delete: |p0| unsafe {
            DispatchResponseTestFallThroughTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchResponseTestFallThroughTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchResponseTestFallThroughWithAssociatedDataTest {
    pub base: Test,
}

impl DispatchResponseTestFallThroughWithAssociatedDataTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            fall_through = DispatchResponse::fall_through_with_associated_data(
                &mut rt::scoped(string::with_s(c"some details".as_ptr(), rt::zeroed!(allocator<i8>))).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DispatchResponse::is_success(fall_through)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        60,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fall_through.IsSuccess()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DispatchResponse::is_fall_through(fall_through)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        61,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"fall_through.IsFallThrough()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_dispatch_code(
                &raw mut gtest_ar,
                c"DispatchCode::FALL_THROUGH".as_ptr(),
                c"fall_through.Code()".as_ptr(),
                &dispatch_code::FALL_THROUGH,
                &DispatchResponse::code(fall_through),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 13], string>(
                &raw mut gtest_ar,
                c"\"some details\"".as_ptr(),
                c"fall_through.Message()".as_ptr(),
                rt::literal(b"some details\0"),
                DispatchResponse::message(fall_through),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCH_RESPONSE_TEST_FALL_THROUGH_WITH_ASSOCIATED_DATA_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dispatch_response_test_fall_through_with_associated_data_test_test_info() {
    *DISPATCH_RESPONSE_TEST_FALL_THROUGH_WITH_ASSOCIATED_DATA_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"FallThroughWithAssociatedData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                58,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                58,
            ),
            UniquePtrDispatchResponseTestFallThroughWithAssociatedDataTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DispatchResponseTestFallThroughWithAssociatedDataTest>,
                    UniquePtrDispatchResponseTestFallThroughWithAssociatedDataTest,
                >(TestFactoryImpl::<
                    DispatchResponseTestFallThroughWithAssociatedDataTest,
                >::new_dispatch_response_test_fall_through_with_associated_data_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestFallThroughWithAssociatedDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCH_RESPONSE_TEST_FALL_THROUGH_WITH_ASSOCIATED_DATA_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchResponseTestFallThroughWithAssociatedDataTestVtable {
        destroy: DispatchResponseTestFallThroughWithAssociatedDataTest::destroy,
        delete: |p0| unsafe {
            DispatchResponseTestFallThroughWithAssociatedDataTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchResponseTestFallThroughWithAssociatedDataTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl DispatchableTestMessageMustBeAnObjectTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Provide no input whatsoever.
        let empty_span = span::<u8, *const u8>::new();
        rt::object!(
            empty = Dispatchable::construct(
                empty_span,
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(empty)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        73,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"empty.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"empty.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t.p(), empty);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare::<[i8; 26], string>(
                    &raw mut gtest_ar,
                    c"\"Message must be an object\"".as_ptr(),
                    c"empty.DispatchError().Message()".as_ptr(),
                    rt::literal(b"Message must be an object\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t.p(), empty);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_BE_AN_OBJECT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_be_an_object_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_BE_AN_OBJECT_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MessageMustBeAnObject".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 69), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 69), UniquePtrDispatchableTestMessageMustBeAnObjectTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestMessageMustBeAnObjectTest>, UniquePtrDispatchableTestMessageMustBeAnObjectTest>(TestFactoryImpl::<DispatchableTestMessageMustBeAnObjectTest>::new_dispatchable_test_message_must_be_an_object_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestMessageMustBeAnObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_BE_AN_OBJECT_TEST_VTABLE);
        // =============================================================================
        // Dispatchable - a shallow parser for CBOR encoded DevTools messages
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestMessageMustBeAnObjectTestVtable {
        destroy: DispatchableTestMessageMustBeAnObjectTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestMessageMustBeAnObjectTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestMessageMustBeAnObjectTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustHaveIntegerIdPropertyTest {
    pub base: Test,
}

impl DispatchableTestMessageMustHaveIntegerIdPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // Construct an empty map inside of an envelope.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(span_from(c"{}".as_ptr()), &raw mut cbor).ok()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        81,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"json::ConvertJSONToCBOR(SpanFrom(\"{}\"), &cbor).ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        83,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::has_call_id(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        84,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare::<[i8; 40], string>(
                    &raw mut gtest_ar,
                    c"\"Message must have integer 'id' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    rt::literal(b"Message must have integer 'id' property\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_have_integer_id_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MessageMustHaveIntegerIdProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                78,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                78,
            ),
            UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DispatchableTestMessageMustHaveIntegerIdPropertyTest>,
                    UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyTest,
                >(TestFactoryImpl::<
                    DispatchableTestMessageMustHaveIntegerIdPropertyTest,
                >::new_dispatchable_test_message_must_have_integer_id_property_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMustHaveIntegerIdPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestMessageMustHaveIntegerIdPropertyTestVtable {
        destroy: DispatchableTestMessageMustHaveIntegerIdPropertyTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestMessageMustHaveIntegerIdPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestMessageMustHaveIntegerIdPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest {
    pub base: Test,
}

impl DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This time we set the id property, but fail to make it an int32.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(span_from(c"{\"id\":\"foo\"}".as_ptr()), &raw mut cbor).ok()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        94,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":\\\"foo\\\"}\"), &cbor).ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        96,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::has_call_id(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        97,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare::<[i8; 40], string>(
                    &raw mut gtest_ar,
                    c"\"Message must have integer 'id' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    rt::literal(b"Message must have integer 'id' property\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_INCORRECT_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_have_integer_id_property_incorrect_type_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_INCORRECT_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MessageMustHaveIntegerIdProperty_IncorrectType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 90)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 90), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 90), UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest>, UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest>(TestFactoryImpl::<DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest>::new_dispatchable_test_message_must_have_integer_id_property_incorrect_type_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_INCORRECT_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTestVtable {
        destroy: DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustHaveStringMethodPropertyTest {
    pub base: Test,
}

impl DispatchableTestMessageMustHaveStringMethodPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This time we set the id property, but not the method property.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(span_from(c"{\"id\":42}".as_ptr()), &raw mut cbor).ok()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        106,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42}\"), &cbor).ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        108,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::has_call_id(dispatchable)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        109,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare::<[i8; 43], string>(
                    &raw mut gtest_ar,
                    c"\"Message must have string 'method' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    rt::literal(b"Message must have string 'method' property\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        112,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_have_string_method_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MessageMustHaveStringMethodProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                103,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                103,
            ),
            UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DispatchableTestMessageMustHaveStringMethodPropertyTest>,
                    UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyTest,
                >(TestFactoryImpl::<
                    DispatchableTestMessageMustHaveStringMethodPropertyTest,
                >::new_dispatchable_test_message_must_have_string_method_property_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMustHaveStringMethodPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestMessageMustHaveStringMethodPropertyTestVtable {
        destroy: DispatchableTestMessageMustHaveStringMethodPropertyTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestMessageMustHaveStringMethodPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestMessageMustHaveStringMethodPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest {
    pub base: Test,
}

impl DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This time we set the method property, but fail to make it a string.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(span_from(c"{\"id\":42,\"method\":42}".as_ptr()), &raw mut cbor).ok()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        120,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":42}\"), &cbor) .ok()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        122,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        expect_true_2!(
            t,
            a,
            Dispatchable::has_call_id(dispatchable),
            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc",
            c"dispatchable.HasCallId()"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare::<[i8; 43], string>(
                    &raw mut gtest_ar,
                    c"\"Message must have string 'method' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    rt::literal(b"Message must have string 'method' property\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_INCORRECT_TYPE_TEST_TEST_INFO: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_must_have_string_method_property_incorrect_type_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_INCORRECT_TYPE_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MessageMustHaveStringMethodProperty_IncorrectType".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 115)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 115), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 115), UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest>, UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest>(TestFactoryImpl::<DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest>::new_dispatchable_test_message_must_have_string_method_property_incorrect_type_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            rt::table!(DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_INCORRECT_TYPE_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTestVtable {
        destroy: DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMayHaveStringSessionIdPropertyTest {
    pub base: Test,
}

impl DispatchableTestMessageMayHaveStringSessionIdPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This time, the session id is an int but it should be a string. Method and
        // call id are present.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(
                            span_from(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":42}".as_ptr()),
                            &raw mut cbor
                        )
                        .ok()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // int32 is wrong type
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        138,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"json::ConvertJSONToCBOR( SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":\\\"Foo.executeBar\\\",\" \"\\\"sessionId\\\":42\" \"}\"), &cbor) .ok()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        140,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::has_call_id(dispatchable)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        141,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare::<[i8; 45], string>(
                    &raw mut gtest_ar,
                    c"\"Message may have string 'sessionId' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    rt::literal(b"Message may have string 'sessionId' property\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_may_have_string_session_id_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MessageMayHaveStringSessionIdProperty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 129)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 129), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 129), UniquePtrDispatchableTestMessageMayHaveStringSessionIdPropertyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestMessageMayHaveStringSessionIdPropertyTest>, UniquePtrDispatchableTestMessageMayHaveStringSessionIdPropertyTest>(TestFactoryImpl::<DispatchableTestMessageMayHaveStringSessionIdPropertyTest>::new_dispatchable_test_message_may_have_string_session_id_property_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestMessageMayHaveStringSessionIdPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestMessageMayHaveStringSessionIdPropertyTestVtable {
        destroy: DispatchableTestMessageMayHaveStringSessionIdPropertyTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestMessageMayHaveStringSessionIdPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestMessageMayHaveStringSessionIdPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageMayHaveObjectParamsPropertyTest {
    pub base: Test,
}

impl DispatchableTestMessageMayHaveObjectParamsPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This time, we fail to use the correct type for the params property.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(
                            span_from(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"params\":42}".as_ptr()),
                            &raw mut cbor
                        )
                        .ok()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                // int32 is wrong type
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        155,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"json::ConvertJSONToCBOR( SpanFrom(\"{\\\"id\\\":42,\\\"method\\\":\\\"Foo.executeBar\\\",\" \"\\\"params\\\":42\" \"}\"), &cbor) .ok()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        157,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::has_call_id(dispatchable)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        158,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        159,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare::<[i8; 42], string>(
                    &raw mut gtest_ar,
                    c"\"Message may have object 'params' property\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    rt::literal(b"Message may have object 'params' property\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_may_have_object_params_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"MessageMayHaveObjectParamsProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                147,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                147,
            ),
            UniquePtrDispatchableTestMessageMayHaveObjectParamsPropertyTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<DispatchableTestMessageMayHaveObjectParamsPropertyTest>,
                    UniquePtrDispatchableTestMessageMayHaveObjectParamsPropertyTest,
                >(TestFactoryImpl::<
                    DispatchableTestMessageMayHaveObjectParamsPropertyTest,
                >::new_dispatchable_test_message_may_have_object_params_property_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMayHaveObjectParamsPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestMessageMayHaveObjectParamsPropertyTestVtable {
        destroy: DispatchableTestMessageMayHaveObjectParamsPropertyTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestMessageMayHaveObjectParamsPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestMessageMayHaveObjectParamsPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestMessageWithUnknownPropertyTest {
    pub base: Test,
}

impl DispatchableTestMessageWithUnknownPropertyTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This time we set the 'unknown' property, so we are told what's allowed.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(
                        convert_json_to_cbor(span_from(c"{\"id\":42,\"unknown\":42}".as_ptr()), &raw mut cbor).ok()
                    ),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        169,
                        string::to_string_view({
                            get_bool_assertion_failure_message(t_2.p(), &raw const gtest_are_.assertion_result, c"json::ConvertJSONToCBOR(SpanFrom(\"{\\\"id\\\":42,\\\"unknown\\\":42}\"), &cbor) .ok()".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        171,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::has_call_id(dispatchable)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        172,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::INVALID_REQUEST".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::INVALID_REQUEST,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        173,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, DispatchResponse);
                EqHelper::compare::<[i8; 70], string>(
                    &raw mut gtest_ar,
                    c"\"Message has property other than 'id', 'method', 'sessionId', 'params'\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    rt::literal(b"Message has property other than 'id', 'method', 'sessionId', 'params'\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t.p(), dispatchable);
                        t.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        176,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_MESSAGE_WITH_UNKNOWN_PROPERTY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_message_with_unknown_property_test_test_info() {
    *DISPATCHABLE_TEST_MESSAGE_WITH_UNKNOWN_PROPERTY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MessageWithUnknownProperty".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 164)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 164), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 164), UniquePtrDispatchableTestMessageWithUnknownPropertyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestMessageWithUnknownPropertyTest>, UniquePtrDispatchableTestMessageWithUnknownPropertyTest>(TestFactoryImpl::<DispatchableTestMessageWithUnknownPropertyTest>::new_dispatchable_test_message_with_unknown_property_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestMessageWithUnknownPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_MESSAGE_WITH_UNKNOWN_PROPERTY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestMessageWithUnknownPropertyTestVtable {
        destroy: DispatchableTestMessageWithUnknownPropertyTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestMessageWithUnknownPropertyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestMessageWithUnknownPropertyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestDuplicateMapKeyTest {
    pub base: Test,
}

impl DispatchableTestDuplicateMapKeyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(array<string, 4>, jsons = array::<string, 4> { __elems: [string::with_s(c"{\"id\":42,\"id\":42}".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"{\"params\":null,\"params\":null}".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"{\"method\":\"foo\",\"method\":\"foo\"}".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"{\"sessionId\":\"42\",\"sessionId\":\"42\"}".as_ptr(), rt::zeroed!(allocator<i8>))] });
        for json in
            rt::each(array::<string, 4>::begin(&raw const jsons).__i, array::<string, 4>::end(&raw const jsons).__i)
        {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, string);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    185,
                    {
                        add_str_copy(t.p(), c"json = ".as_ptr(), json);
                        t.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            convert_json_to_cbor(span_from_string(json), &raw mut cbor).ok()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                            187,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"json::ConvertJSONToCBOR(SpanFrom(json), &cbor).ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector::<u8>(&raw const cbor),
                    string_view::new(),
                    &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                        expected_result: false
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                            189,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.ok()".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, DispatchResponse);
                    EqHelper::compare_dispatch_code(
                        &raw mut gtest_ar,
                        c"DispatchCode::PARSE_ERROR".as_ptr(),
                        c"dispatchable.DispatchError().Code()".as_ptr(),
                        &dispatch_code::PARSE_ERROR,
                        &DispatchResponse::code({
                            Dispatchable::dispatch_error(t.p(), dispatchable);
                            t.live()
                        }),
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            190,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, PolymorphicMatcher<StartsWithMatcher>);
                    rt::temp!(t_2, PredicateFormatterFromMatcher<PolymorphicMatcher<StartsWithMatcher>>);
                    rt::temp!(t_3, DispatchResponse);
                    make_predicate_formatter_from_matcher::<PolymorphicMatcher<StartsWithMatcher>>(t_2.p(), {
                        starts_with(t.p(), rt::literal(b"CBOR: duplicate map key at position \0"));
                        t.live()
                    });
                    PredicateFormatterFromMatcher::<PolymorphicMatcher<StartsWithMatcher>>::call_string::<false>(
                        &raw mut gtest_ar,
                        t_2.live(),
                        c"dispatchable.DispatchError().Message()".as_ptr(),
                        DispatchResponse::message({
                            Dispatchable::dispatch_error(t_3.p(), dispatchable);
                            t_3.live()
                        }),
                    );
                }
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            192,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_DUPLICATE_MAP_KEY_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_duplicate_map_key_test_test_info() {
    *DISPATCHABLE_TEST_DUPLICATE_MAP_KEY_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"DuplicateMapKey".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 179)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 179), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 179), UniquePtrDispatchableTestDuplicateMapKeyTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestDuplicateMapKeyTest>, UniquePtrDispatchableTestDuplicateMapKeyTest>(TestFactoryImpl::<DispatchableTestDuplicateMapKeyTest>::new_dispatchable_test_duplicate_map_key_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestDuplicateMapKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_DUPLICATE_MAP_KEY_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestDuplicateMapKeyTestVtable {
        destroy: DispatchableTestDuplicateMapKeyTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestDuplicateMapKeyTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestDuplicateMapKeyTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestValidMessageParsesOKNoParamsTest {
    pub base: Test,
}

impl DispatchableTestValidMessageParsesOKNoParamsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(array<string, 2>, jsons = array::<string, 2> { __elems: [string::with_s(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":\"f421ssvaz4\"}".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":\"f421ssvaz4\",\"params\":null}".as_ptr(), rt::zeroed!(allocator<i8>))] });
        for json in
            rt::each(array::<string, 2>::begin(&raw const jsons).__i, array::<string, 2>::end(&raw const jsons).__i)
        {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, string);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    203,
                    {
                        add_str_copy(t.p(), c"json = ".as_ptr(), json);
                        t.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(
                            convert_json_to_cbor(span_from_string(json), &raw mut cbor).ok()
                        ),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                            205,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"json::ConvertJSONToCBOR(SpanFrom(json), &cbor).ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector::<u8>(&raw const cbor),
                    string_view::new(),
                    &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                            207,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.ok()".as_ptr(),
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
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Dispatchable::has_call_id(dispatchable)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                            208,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.HasCallId()".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"42".as_ptr(),
                    c"dispatchable.CallId()".as_ptr(),
                    &42,
                    &Dispatchable::call_id(dispatchable),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            209,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 15], string>(
                    &raw mut gtest_ar,
                    c"\"Foo.executeBar\"".as_ptr(),
                    c"std::string(dispatchable.Method().begin(), dispatchable.Method().end())".as_ptr(),
                    rt::literal(b"Foo.executeBar\0"),
                    &rt::scoped(string::with_first::<__wrap_iter<*const u8>, ()>(
                        Dispatchable::method(dispatchable).begin(),
                        Dispatchable::method(dispatchable).end(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            211,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<[i8; 11], string>(
                    &raw mut gtest_ar,
                    c"\"f421ssvaz4\"".as_ptr(),
                    c"std::string(dispatchable.SessionId().begin(), dispatchable.SessionId().end())".as_ptr(),
                    rt::literal(b"f421ssvaz4\0"),
                    &rt::scoped(string::with_first::<__wrap_iter<*const u8>, ()>(
                        Dispatchable::session_id(dispatchable).begin(),
                        Dispatchable::session_id(dispatchable).end(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            213,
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
                        assertion_result: AssertionResult::from_bool(Dispatchable::params(dispatchable).empty()),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                            214,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.Params().empty()".as_ptr(),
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
}

pub static DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_NO_PARAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_valid_message_parses_ok_no_params_test_test_info() {
    *DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_NO_PARAMS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ValidMessageParsesOK_NoParams".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 196)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 196), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 196), UniquePtrDispatchableTestValidMessageParsesOKNoParamsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestValidMessageParsesOKNoParamsTest>, UniquePtrDispatchableTestValidMessageParsesOKNoParamsTest>(TestFactoryImpl::<DispatchableTestValidMessageParsesOKNoParamsTest>::new_dispatchable_test_valid_message_parses_ok_no_params_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestValidMessageParsesOKNoParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_NO_PARAMS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestValidMessageParsesOKNoParamsTestVtable {
        destroy: DispatchableTestValidMessageParsesOKNoParamsTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestValidMessageParsesOKNoParamsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestValidMessageParsesOKNoParamsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestValidMessageParsesOKWithParamsTest {
    pub base: Test,
}

impl DispatchableTestValidMessageParsesOKWithParamsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut cbor);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, encode_indefinite_length_map_start());
        encode_string8(span_from(c"id".as_ptr()), &raw mut cbor);
        encode_int32(42, &raw mut cbor);
        encode_string8(span_from(c"method".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"Foo.executeBar".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"params".as_ptr()), &raw mut cbor);
        let mut params_envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut params_envelope, &raw mut cbor);
        // The |Dispatchable| class does not parse into the "params" envelope,
        // so we can stick anything into there for the purpose of this test.
        // For convenience, we use a String8.
        encode_string8(span_from(c"params payload".as_ptr()), &raw mut cbor);
        EnvelopeEncoder::encode_stop(&raw mut params_envelope, &raw mut cbor);
        encode_string8(span_from(c"sessionId".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"f421ssvaz4".as_ptr()), &raw mut cbor);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut cbor);
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::of(c"associated data"),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        240,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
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
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::has_call_id(dispatchable)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        241,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.HasCallId()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"dispatchable.CallId()".as_ptr(),
                &42,
                &Dispatchable::call_id(dispatchable),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 15], string>(
                &raw mut gtest_ar,
                c"\"Foo.executeBar\"".as_ptr(),
                c"std::string(dispatchable.Method().begin(), dispatchable.Method().end())".as_ptr(),
                rt::literal(b"Foo.executeBar\0"),
                &rt::scoped(string::with_first::<__wrap_iter<*const u8>, ()>(
                    Dispatchable::method(dispatchable).begin(),
                    Dispatchable::method(dispatchable).end(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 11], string>(
                &raw mut gtest_ar,
                c"\"f421ssvaz4\"".as_ptr(),
                c"std::string(dispatchable.SessionId().begin(), dispatchable.SessionId().end())".as_ptr(),
                rt::literal(b"f421ssvaz4\0"),
                &rt::scoped(string::with_first::<__wrap_iter<*const u8>, ()>(
                    Dispatchable::session_id(dispatchable).begin(),
                    Dispatchable::session_id(dispatchable).end(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        246,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::object!(params_tokenizer = CBORTokenizer::construct(Dispatchable::params(dispatchable)));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"cbor::CBORTokenTag::ENVELOPE".as_ptr(),
                c"params_tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::ENVELOPE,
                &CBORTokenizer::token_tag(params_tokenizer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        CBORTokenizer::enter_envelope(params_tokenizer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<CBORTokenTag, CBORTokenTag>(
                &raw mut gtest_ar,
                c"cbor::CBORTokenTag::STRING8".as_ptr(),
                c"params_tokenizer.TokenTag()".as_ptr(),
                &CBORTokenTag::STRING8,
                &CBORTokenizer::token_tag(params_tokenizer),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        250,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 15], string>(
                &raw mut gtest_ar,
                c"\"params payload\"".as_ptr(),
                c"std::string(params_tokenizer.GetString8().begin(), params_tokenizer.GetString8().end())".as_ptr(),
                rt::literal(b"params payload\0"),
                &rt::scoped(string::with_first::<__wrap_iter<*const u8>, ()>(
                    CBORTokenizer::get_string8(params_tokenizer).begin(),
                    CBORTokenizer::get_string8(params_tokenizer).end(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<string_view, [i8; 16]>(
                &raw mut gtest_ar,
                c"dispatchable.AssociatedData()".as_ptr(),
                c"\"associated data\"".as_ptr(),
                &Dispatchable::associated_data(dispatchable),
                rt::literal(b"associated data\0"),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        253,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_WITH_PARAMS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_valid_message_parses_ok_with_params_test_test_info() {
    *DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_WITH_PARAMS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"ValidMessageParsesOK_WithParams".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 218)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 218), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 218), UniquePtrDispatchableTestValidMessageParsesOKWithParamsTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestValidMessageParsesOKWithParamsTest>, UniquePtrDispatchableTestValidMessageParsesOKWithParamsTest>(TestFactoryImpl::<DispatchableTestValidMessageParsesOKWithParamsTest>::new_dispatchable_test_valid_message_parses_ok_with_params_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestValidMessageParsesOKWithParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_WITH_PARAMS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestValidMessageParsesOKWithParamsTestVtable {
        destroy: DispatchableTestValidMessageParsesOKWithParamsTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestValidMessageParsesOKWithParamsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestValidMessageParsesOKWithParamsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DispatchableTestFaultyCBORTrailingJunkTest {
    pub base: Test,
}

impl DispatchableTestFaultyCBORTrailingJunkTest {
    pub unsafe fn test_body(this: *mut Self) {
        // In addition to the higher level parsing errors, we also catch CBOR
        // structural corruption. E.g., in this case, the message would be
        // OK but has some extra trailing bytes.
        rt::scoped!(vector<u8, allocator<u8>>, cbor = vector::<u8, allocator<u8>>::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut cbor);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, encode_indefinite_length_map_start());
        encode_string8(span_from(c"id".as_ptr()), &raw mut cbor);
        encode_int32(42, &raw mut cbor);
        encode_string8(span_from(c"method".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"Foo.executeBar".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"sessionId".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"f421ssvaz4".as_ptr()), &raw mut cbor);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut cbor);
        let trailing_junk_pos = vector::<u8, allocator<u8>>::size(&raw const cbor);
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, b't');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, b'r');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, b'a');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, b'i');
        vector::<u8, allocator<u8>>::push_back_move_3(&raw mut cbor, b'l');
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        279,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, DispatchResponse);
                EqHelper::compare_dispatch_code(
                    &raw mut gtest_ar,
                    c"DispatchCode::PARSE_ERROR".as_ptr(),
                    c"dispatchable.DispatchError().Code()".as_ptr(),
                    &dispatch_code::PARSE_ERROR,
                    &DispatchResponse::code({
                        Dispatchable::dispatch_error(t_2.p(), dispatchable);
                        t_2.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        280,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"57u".as_ptr(),
                c"trailing_junk_pos".as_ptr(),
                &57,
                &raw const trailing_junk_pos,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        281,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t_2, DispatchResponse);
                EqHelper::compare::<[i8; 35], string>(
                    &raw mut gtest_ar,
                    c"\"CBOR: trailing junk at position 57\"".as_ptr(),
                    c"dispatchable.DispatchError().Message()".as_ptr(),
                    rt::literal(b"CBOR: trailing junk at position 57\0"),
                    DispatchResponse::message({
                        Dispatchable::dispatch_error(t_2.p(), dispatchable);
                        t_2.live()
                    }),
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static DISPATCHABLE_TEST_FAULTY_CBOR_TRAILING_JUNK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_dispatchable_test_faulty_cbor_trailing_junk_test_test_info() {
    *DISPATCHABLE_TEST_FAULTY_CBOR_TRAILING_JUNK_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"FaultyCBORTrailingJunk".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 256)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 256), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 256), UniquePtrDispatchableTestFaultyCBORTrailingJunkTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DispatchableTestFaultyCBORTrailingJunkTest>, UniquePtrDispatchableTestFaultyCBORTrailingJunkTest>(TestFactoryImpl::<DispatchableTestFaultyCBORTrailingJunkTest>::new_dispatchable_test_faulty_cbor_trailing_junk_test())).0) as *mut TestFactoryBase)
    };
}

impl DispatchableTestFaultyCBORTrailingJunkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(DISPATCHABLE_TEST_FAULTY_CBOR_TRAILING_JUNK_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: DispatchableTestFaultyCBORTrailingJunkTestVtable {
        destroy: DispatchableTestFaultyCBORTrailingJunkTest::destroy,
        delete: |p0| unsafe {
            DispatchableTestFaultyCBORTrailingJunkTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DispatchableTestFaultyCBORTrailingJunkTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl CreateErrorResponseTestSmokeTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = {
            rt::temp!(t, string);
            rt::temp!(t_2, DispatchResponse);
            DispatchResponse::invalid_params(t_2.p(), {
                *t.p() = string::with_s(c"invalid params message".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            create_error_response(42, t_2.live())
        });
        rt::scoped!(string, json = string::new());
        let status: Status = {
            rt::temp!(t, vector<u8, allocator<u8>>);
            Serializable::serialize(t.p(), serializable.arrow());
            convert_cbor_to_json_string(span_from_vector::<u8>(t.live()), &raw mut json)
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(status.ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        295,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
            EqHelper::compare::<[i8; 69], string>(&raw mut gtest_ar, c"\"{\\\"id\\\":42,\\\"error\\\":\" \"{\\\"code\\\":-32602,\" \"\\\"message\\\":\\\"invalid params message\\\"}}\"".as_ptr(), c"json".as_ptr(), rt::literal(b"{\"id\":42,\"error\":{\"code\":-32602,\"message\":\"invalid params message\"}}\0"), &raw const json);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        300,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CREATE_ERROR_RESPONSE_TEST_SMOKE_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_create_error_response_test_smoke_test_test_test_info() {
    *CREATE_ERROR_RESPONSE_TEST_SMOKE_TEST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CreateErrorResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SmokeTest".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 289)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 289), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 289), UniquePtrCreateErrorResponseTestSmokeTestTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CreateErrorResponseTestSmokeTestTest>, UniquePtrCreateErrorResponseTestSmokeTestTest>(TestFactoryImpl::<CreateErrorResponseTestSmokeTestTest>::new_create_error_response_test_smoke_test_test())).0) as *mut TestFactoryBase)
    };
}

impl CreateErrorResponseTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(CREATE_ERROR_RESPONSE_TEST_SMOKE_TEST_TEST_VTABLE);
        // =============================================================================
        // Helpers for creating protocol cresponses and notifications.
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CreateErrorResponseTestSmokeTestTestVtable {
        destroy: CreateErrorResponseTestSmokeTestTest::destroy,
        delete: |p0| unsafe {
            CreateErrorResponseTestSmokeTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CreateErrorResponseTestSmokeTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateErrorNotificationTestSmokeTestTest {
    pub base: Test,
}

impl CreateErrorNotificationTestSmokeTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = {
            rt::temp!(t, string);
            rt::temp!(t_2, DispatchResponse);
            DispatchResponse::invalid_request(t_2.p(), {
                *t.p() = string::with_s(c"oops!".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            });
            create_error_notification(t_2.live())
        });
        rt::scoped!(string, json = string::new());
        let status: Status = {
            rt::temp!(t, vector<u8, allocator<u8>>);
            Serializable::serialize(t.p(), serializable.arrow());
            convert_cbor_to_json_string(span_from_vector::<u8>(t.live()), &raw mut json)
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(status.ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        309,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
            EqHelper::compare::<[i8; 44], string>(
                &raw mut gtest_ar,
                c"\"{\\\"error\\\":{\\\"code\\\":-32600,\\\"message\\\":\\\"oops!\\\"}}\"".as_ptr(),
                c"json".as_ptr(),
                rt::literal(b"{\"error\":{\"code\":-32600,\"message\":\"oops!\"}}\0"),
                &raw const json,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        310,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CREATE_ERROR_NOTIFICATION_TEST_SMOKE_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_create_error_notification_test_smoke_test_test_test_info() {
    *CREATE_ERROR_NOTIFICATION_TEST_SMOKE_TEST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CreateErrorNotificationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SmokeTest".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 303)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 303), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 303), UniquePtrCreateErrorNotificationTestSmokeTestTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CreateErrorNotificationTestSmokeTestTest>, UniquePtrCreateErrorNotificationTestSmokeTestTest>(TestFactoryImpl::<CreateErrorNotificationTestSmokeTestTest>::new_create_error_notification_test_smoke_test_test())).0) as *mut TestFactoryBase)
    };
}

impl CreateErrorNotificationTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(CREATE_ERROR_NOTIFICATION_TEST_SMOKE_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CreateErrorNotificationTestSmokeTestTestVtable {
        destroy: CreateErrorNotificationTestSmokeTestTest::destroy,
        delete: |p0| unsafe {
            CreateErrorNotificationTestSmokeTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CreateErrorNotificationTestSmokeTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateResponseTestSmokeTestTest {
    pub base: Test,
}

impl CreateResponseTestSmokeTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = create_response(42, unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())));
        rt::scoped!(string, json = string::new());
        let status: Status = {
            rt::temp!(t, vector<u8, allocator<u8>>);
            Serializable::serialize(t.p(), serializable.arrow());
            convert_cbor_to_json_string(span_from_vector::<u8>(t.live()), &raw mut json)
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(status.ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        318,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
            EqHelper::compare::<[i8; 22], string>(
                &raw mut gtest_ar,
                c"\"{\\\"id\\\":42,\\\"result\\\":{}}\"".as_ptr(),
                c"json".as_ptr(),
                rt::literal(b"{\"id\":42,\"result\":{}}\0"),
                &raw const json,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CREATE_RESPONSE_TEST_SMOKE_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_create_response_test_smoke_test_test_test_info() {
    *CREATE_RESPONSE_TEST_SMOKE_TEST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"CreateResponseTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                313,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                313,
            ),
            UniquePtrCreateResponseTestSmokeTestTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<CreateResponseTestSmokeTestTest>,
                    UniquePtrCreateResponseTestSmokeTestTest,
                >(
                    TestFactoryImpl::<CreateResponseTestSmokeTestTest>::new_create_response_test_smoke_test_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl CreateResponseTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(CREATE_RESPONSE_TEST_SMOKE_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CreateResponseTestSmokeTestTestVtable {
        destroy: CreateResponseTestSmokeTestTest::destroy,
        delete: |p0| unsafe {
            CreateResponseTestSmokeTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CreateResponseTestSmokeTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateNotificationTestSmokeTestTest {
    pub base: Test,
}

impl CreateNotificationTestSmokeTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(unique_ptr<Serializable, default_delete<Serializable>>, serializable = create_notification(c"Foo.bar".as_ptr(), unique_ptr::<Serializable, default_delete<Serializable>>::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())));
        rt::scoped!(string, json = string::new());
        let status: Status = {
            rt::temp!(t, vector<u8, allocator<u8>>);
            Serializable::serialize(t.p(), serializable.arrow());
            convert_cbor_to_json_string(span_from_vector::<u8>(t.live()), &raw mut json)
        };
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(status.ok()),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        327,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"status.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
            EqHelper::compare::<[i8; 33], string>(
                &raw mut gtest_ar,
                c"\"{\\\"method\\\":\\\"Foo.bar\\\",\\\"params\\\":{}}\"".as_ptr(),
                c"json".as_ptr(),
                rt::literal(b"{\"method\":\"Foo.bar\",\"params\":{}}\0"),
                &raw const json,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static CREATE_NOTIFICATION_TEST_SMOKE_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_create_notification_test_smoke_test_test_test_info() {
    *CREATE_NOTIFICATION_TEST_SMOKE_TEST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"CreateNotificationTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"SmokeTest".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 322)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 322), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 322), UniquePtrCreateNotificationTestSmokeTestTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<CreateNotificationTestSmokeTestTest>, UniquePtrCreateNotificationTestSmokeTestTest>(TestFactoryImpl::<CreateNotificationTestSmokeTestTest>::new_create_notification_test_smoke_test_test())).0) as *mut TestFactoryBase)
    };
}

impl CreateNotificationTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(CREATE_NOTIFICATION_TEST_SMOKE_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: CreateNotificationTestSmokeTestTestVtable {
        destroy: CreateNotificationTestSmokeTestTest::destroy,
        delete: |p0| unsafe {
            CreateNotificationTestSmokeTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: CreateNotificationTestSmokeTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl TestChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FrontendChannel::new(), cbor: vector::<u8, allocator<u8>>::new() };
        this.base.vptr = rt::table!(TEST_CHANNEL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TEST_CHANNEL_VTABLE);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).cbor);
        FrontendChannel::destroy(this as *mut FrontendChannel);
    }

    #[inline]
    pub unsafe fn json(ret: *mut string, this: *const Self) {
        *ret = string::new();
        let _json = rt::guard(ret);
        convert_cbor_to_json_string(span_from_vector::<u8>(&raw const (*this).cbor), ret);
        core::mem::forget(_json);
    }

    #[inline]
    pub unsafe fn send_protocol_response(
        this: *mut Self,
        call_id: i32,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(&raw mut message);
        {
            rt::temp!(t, vector<u8, allocator<u8>>);
            Serializable::serialize(t.p(), message.arrow());
            vector::<u8, allocator<u8>>::assign_move(&raw mut (*this).cbor, t.live());
        }
    }

    #[inline]
    pub unsafe fn send_protocol_notification(
        this: *mut Self,
        mut message: unique_ptr<Serializable, default_delete<Serializable>>,
    ) {
        let _message = rt::guard(&raw mut message);
        {
            rt::temp!(t, vector<u8, allocator<u8>>);
            Serializable::serialize(t.p(), message.arrow());
            vector::<u8, allocator<u8>>::assign_move(&raw mut (*this).cbor, t.live());
        }
    }

    #[inline]
    pub unsafe fn flush_protocol_notifications(this: *mut Self) {}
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
    unsafe fn destroy(this: *mut TestChannel) { TestChannel::destroy(this) }
}

pub static TEST_CHANNEL_VTABLE: rt::Const<(rt::VTable<TestChannelVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestChannelVtable {
        destroy: TestChannel::destroy,
        delete: |p0| unsafe {
            TestChannel::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        send_protocol_response: |p0, p1, p2| unsafe { TestChannel::send_protocol_response(p0, p1, rt::same_bytes(p2)) },
        send_protocol_notification: |p0, p1| unsafe { TestChannel::send_protocol_notification(p0, rt::same_bytes(p1)) },
        flush_protocol_notifications: TestChannel::flush_protocol_notifications,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTestMethodNotFoundTest {
    pub base: Test,
}

impl UberDispatcherTestMethodNotFoundTest {
    pub unsafe fn test_body(this: *mut Self) {
        // No domain dispatchers are registered, so unsuprisingly, we'll get a method
        // not found error and can see that DispatchResult::MethodFound() yields
        // false.
        rt::scoped!(TestChannel, channel = TestChannel::new());
        rt::object!(dispatcher = UberDispatcher::construct(&raw mut channel as *mut FrontendChannel));
        rt::scoped!(vector<u8, allocator<u8>>, message = vector::<u8, allocator<u8>>::new());
        convert_json_to_cbor(span_from(c"{\"id\":42,\"method\":\"Foo.bar\"}".as_ptr()), &raw mut message);
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const message),
                string_view::new(),
                &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
            )
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                        368,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"dispatchable.ok()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
                return;
            }
        }
        UberDispatcher::dispatch(dispatcher, dispatchable);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                EqHelper::compare::<[i8; 69], string>(&raw mut gtest_ar, c"\"{\\\"id\\\":42,\\\"error\\\":\" \"{\\\"code\\\":-32601,\\\"message\\\":\\\"'Foo.bar' wasn't found\\\"}}\"".as_ptr(), c"channel.JSON()".as_ptr(), rt::literal(b"{\"id\":42,\"error\":{\"code\":-32601,\"message\":\"'Foo.bar' wasn't found\"}}\0"), {
                    TestChannel::json(t.p(), &raw const channel);
                    t.live()
                });
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        373,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UBER_DISPATCHER_TEST_METHOD_NOT_FOUND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_uber_dispatcher_test_method_not_found_test_test_info() {
    *UBER_DISPATCHER_TEST_METHOD_NOT_FOUND_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"UberDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"MethodNotFound".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 358)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 358), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(), 358), UniquePtrUberDispatcherTestMethodNotFoundTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<UberDispatcherTestMethodNotFoundTest>, UniquePtrUberDispatcherTestMethodNotFoundTest>(TestFactoryImpl::<UberDispatcherTestMethodNotFoundTest>::new_uber_dispatcher_test_method_not_found_test())).0) as *mut TestFactoryBase)
    };
}

impl UberDispatcherTestMethodNotFoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UBER_DISPATCHER_TEST_METHOD_NOT_FOUND_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: UberDispatcherTestMethodNotFoundTestVtable {
        destroy: UberDispatcherTestMethodNotFoundTest::destroy,
        delete: |p0| unsafe {
            UberDispatcherTestMethodNotFoundTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UberDispatcherTestMethodNotFoundTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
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

impl TestDomain {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TestDomainVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TEST_DOMAIN_VTABLE);
        vector::<i32, allocator<i32>>::destroy(&raw mut (*this).executed_commands);
        vector::<string, allocator<string>>::destroy_2(&raw mut (*this).dispatched_commands);
        DomainDispatcher::destroy(this as *mut DomainDispatcher);
    }
}

rt::forward!(TestDomain as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl TestDomain {
    #[inline]
    pub unsafe fn construct(this: *mut Self, channel: *mut FrontendChannel) {
        DomainDispatcher::construct(this as *mut DomainDispatcher, channel);
        (*this).base.vptr = rt::table!(TEST_DOMAIN_VTABLE);
        (*this).dispatched_commands = vector::<string, allocator<string>>::new();
        (*this).executed_commands = vector::<i32, allocator<i32>>::new();
    }

    #[inline]
    pub unsafe fn dispatch(
        this: *mut Self,
        command_name: span<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        vector::<string, allocator<string>>::push_back(
            &raw mut (*this).dispatched_commands,
            &mut rt::scoped(string::with_first::<__wrap_iter<*const u8>, ()>(
                command_name.begin(),
                command_name.end(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        );
        vector::<i32, allocator<i32>>::push_back_move(
            &raw mut (*this).executed_commands,
            Dispatchable::call_id(dispatchable),
        );
        true
    }

    /// Command names of the dispatched commands.
    #[inline]
    pub unsafe fn dispatched_commands(ret: *mut vector<string, allocator<string>>, this: *const Self) {
        *ret = vector::<string, allocator<string>>::new_copy_vector_2(&raw const (*this).dispatched_commands);
    }

    /// Call ids of the executed commands.
    #[inline]
    pub unsafe fn executed_commands(ret: *mut vector<i32, allocator<i32>>, this: *const Self) {
        *ret = vector::<i32, allocator<i32>>::new_copy(&raw const (*this).executed_commands);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestDomainVtable {
    pub destroy: unsafe fn(*mut TestDomain),
    pub delete: unsafe fn(*mut TestDomain),
    pub dispatch: unsafe fn(*mut TestDomain, span<u8, *const u8>, *mut Dispatchable) -> bool,
}

pub static TEST_DOMAIN_VTABLE: rt::Const<(rt::VTable<TestDomainVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: TestDomainVtable {
        destroy: TestDomain::destroy,
        delete: |p0| unsafe {
            TestDomain::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        dispatch: TestDomain::dispatch,
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UberDispatcherTestDispatchingToDomainWithRedirectsTest {
    pub base: Test,
}

impl UberDispatcherTestDispatchingToDomainWithRedirectsTest {
    pub unsafe fn test_body(this: *mut Self) {
        // This time, we register two domain dispatchers (Foo and Bar) and issue one
        // command 'Foo.execute' which executes on Foo and one command 'Foo.redirect'
        // which executes as 'Bar.redirected'.
        rt::scoped!(TestChannel, channel = TestChannel::new());
        rt::object!(dispatcher = UberDispatcher::construct(&raw mut channel as *mut FrontendChannel));
        rt::scoped!(unique_ptr<TestDomain, default_delete<TestDomain>>, foo_dispatcher = make_unique_0_test_domain(&raw mut channel as *mut FrontendChannel));
        let foo = foo_dispatcher.get();
        rt::scoped!(unique_ptr<TestDomain, default_delete<TestDomain>>, bar_dispatcher = make_unique_0_test_domain(&raw mut channel as *mut FrontendChannel));
        let bar = bar_dispatcher.get();
        UberDispatcher::wire_backend(
            dispatcher,
            span_from(c"Foo".as_ptr()),
            &rt::scoped(vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::from_initializer_list_initializer_list_5(
                initializer_list::of(&[PairU8SpanU8::with_u1(
                    span_from(c"Foo.redirect".as_ptr()),
                    span_from(c"Bar.redirected".as_ptr()),
                )]),
            ))
            .0,
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr::<
                unique_ptr<TestDomain, default_delete<TestDomain>>,
                TestDomain,
            >(&raw mut foo_dispatcher),
        );
        UberDispatcher::wire_backend(
            dispatcher,
            span_from(c"Bar".as_ptr()),
            &rt::scoped(vector::<PairU8SpanU8, allocator<PairU8SpanU8>>::new()).0,
            unique_ptr::<DomainDispatcher, default_delete<DomainDispatcher>>::from_unique_ptr::<
                unique_ptr<TestDomain, default_delete<TestDomain>>,
                TestDomain,
            >(&raw mut bar_dispatcher),
        );
        {
            rt::scoped!(vector<u8, allocator<u8>>, message = vector::<u8, allocator<u8>>::new());
            convert_json_to_cbor(span_from(c"{\"id\":42,\"method\":\"Foo.execute\"}".as_ptr()), &raw mut message);
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector::<u8>(&raw const message),
                    string_view::new(),
                    &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                            424,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            UberDispatcher::dispatch(dispatcher, dispatchable);
        }
        {
            rt::scoped!(vector<u8, allocator<u8>>, message = vector::<u8, allocator<u8>>::new());
            convert_json_to_cbor(span_from(c"{\"id\":43,\"method\":\"Foo.redirect\"}".as_ptr()), &raw mut message);
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector::<u8>(&raw const message),
                    string_view::new(),
                    &mut rt::scoped(function_28::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
                )
            );
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(Dispatchable::ok(dispatchable)),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc"),
                            432,
                            string::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"dispatchable.ok()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            UberDispatcher::dispatch(dispatcher, dispatchable);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, vector<string, allocator<string>>);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_1<*const i8>>>::call::<
                    vector<string, allocator<string>>,
                    ElementsAreMatcher<tuple_1<*const i8>>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_1<*const i8>>>(
                        elements_are_i8::<8>(rt::literal(b"execute\0")),
                    ),
                    c"foo->DispatchedCommands()".as_ptr(),
                    {
                        TestDomain::dispatched_commands(t.p(), foo);
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        435,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, vector<i32, allocator<i32>>);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_1_3>>::call::<
                    vector<i32, allocator<i32>>,
                    ElementsAreMatcher<tuple_1_3>,
                    1,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_1_3>>(elements_are_3::<
                        i32,
                        tuple_1_3,
                    >(42)),
                    c"foo->ExecutedCommands()".as_ptr(),
                    {
                        TestDomain::executed_commands(t.p(), foo);
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        436,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, vector<string, allocator<string>>);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_1<*const i8>>>::call::<
                    vector<string, allocator<string>>,
                    ElementsAreMatcher<tuple_1<*const i8>>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_1<*const i8>>>(
                        elements_are_i8::<11>(rt::literal(b"redirected\0")),
                    ),
                    c"bar->DispatchedCommands()".as_ptr(),
                    {
                        TestDomain::dispatched_commands(t.p(), bar);
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        437,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, vector<i32, allocator<i32>>);
                PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_1_3>>::call::<
                    vector<i32, allocator<i32>>,
                    ElementsAreMatcher<tuple_1_3>,
                    1,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple_1_3>>(elements_are_3::<
                        i32,
                        tuple_1_3,
                    >(43)),
                    c"bar->ExecutedCommands()".as_ptr(),
                    {
                        TestDomain::executed_commands(t.p(), bar);
                        t.live()
                    },
                );
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                        438,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static UBER_DISPATCHER_TEST_DISPATCHING_TO_DOMAIN_WITH_REDIRECTS_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_uber_dispatcher_test_dispatching_to_domain_with_redirects_test_test_info() {
    *UBER_DISPATCHER_TEST_DISPATCHING_TO_DOMAIN_WITH_REDIRECTS_TEST_TEST_INFO.start() = {
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"UberDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"DispatchingToDomainWithRedirects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                403,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                403,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                403,
            ),
            UniquePtrUberDispatcherTestDispatchingToDomainWithRedirectsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<UberDispatcherTestDispatchingToDomainWithRedirectsTest>,
                    UniquePtrUberDispatcherTestDispatchingToDomainWithRedirectsTest,
                >(TestFactoryImpl::<
                    UberDispatcherTestDispatchingToDomainWithRedirectsTest,
                >::new_uber_dispatcher_test_dispatching_to_domain_with_redirects_test(
                )))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl UberDispatcherTestDispatchingToDomainWithRedirectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(UBER_DISPATCHER_TEST_DISPATCHING_TO_DOMAIN_WITH_REDIRECTS_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
    type_info: std::ptr::null(),
    slots: UberDispatcherTestDispatchingToDomainWithRedirectsTestVtable {
        destroy: UberDispatcherTestDispatchingToDomainWithRedirectsTest::destroy,
        delete: |p0| unsafe {
            UberDispatcherTestDispatchingToDomainWithRedirectsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: UberDispatcherTestDispatchingToDomainWithRedirectsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
