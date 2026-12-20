// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/dispatch_test.cc

use crate::lib::array::{ArrayString2, ArrayString4};
use crate::lib::functional::function_74;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::__wrap_iter;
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
    UniquePtrDispatchableTestValidMessageParsesOKWithParamsTest, UniquePtrDomainDispatcher, UniquePtrSerializable,
    UniquePtrTestDomain, UniquePtrUberDispatcherTestDispatchingToDomainWithRedirectsTest,
    UniquePtrUberDispatcherTestMethodNotFoundTest, allocator, make_unique,
};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, add_str, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::tuple;
use crate::lib::utility::PairU8SpanU8;
use crate::lib::vector::{VectorI32Allocator, VectorStringAllocator, VectorU8SpanPairAllocatorU8, VectorWasmType};
use crate::test_::unittests::copies::lib::memory::make_unique_0_test_domain;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    StartsWithMatcher, starts_with,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAreMatcher, PredicateFormatterFromMatcher, PredicateFormatterFromMatcherI32,
    PredicateFormatterFromMatcherStr, elements_are_3, elements_are_i8, make_predicate_formatter_from_matcher_2,
    make_predicate_formatter_from_matcher_3,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        20,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchResponseTestOKTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OK".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    18,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                18,
            ),
            UniquePtrDispatchResponseTestOKTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchResponseTestOKTest>>(
                    TestFactoryImplVtable::<DispatchResponseTestOKTest>::new_dispatch_response_test_ok_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestOKTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCH_RESPONSE_TEST_OK_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::local!(error, DispatchResponse);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"Oops!".as_ptr(), rt::zeroed!(allocator<i8>));
            DispatchResponse::server_error(error, t.live());
        }
        let _error = rt::guard(error);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        25,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 6], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchResponseTestServerErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ServerError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    23,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                23,
            ),
            UniquePtrDispatchResponseTestServerErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchResponseTestServerErrorTest>>(TestFactoryImplVtable::<DispatchResponseTestServerErrorTest>::new_dispatch_response_test_server_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestServerErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCH_RESPONSE_TEST_SERVER_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::local!(error, DispatchResponse);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"OMG!".as_ptr(), rt::zeroed!(allocator<i8>));
            DispatchResponse::session_not_found(error, t.live());
        }
        let _error = rt::guard(error);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        32,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 5], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchResponseTestSessionNotFoundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SessionNotFound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                30,
            ),
            UniquePtrDispatchResponseTestSessionNotFoundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchResponseTestSessionNotFoundTest>>(TestFactoryImplVtable::<DispatchResponseTestSessionNotFoundTest>::new_dispatch_response_test_session_not_found_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestSessionNotFoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCH_RESPONSE_TEST_SESSION_NOT_FOUND_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 15], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchResponseTestInternalErrorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InternalError".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    37,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                37,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                37,
            ),
            UniquePtrDispatchResponseTestInternalErrorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchResponseTestInternalErrorTest>>(TestFactoryImplVtable::<DispatchResponseTestInternalErrorTest>::new_dispatch_response_test_internal_error_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestInternalErrorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCH_RESPONSE_TEST_INTERNAL_ERROR_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::local!(error, DispatchResponse);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"too cool".as_ptr(), rt::zeroed!(allocator<i8>));
            DispatchResponse::invalid_params(error, t.live());
        }
        let _error = rt::guard(error);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        46,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 9], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchResponseTestInvalidParamsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InvalidParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    44,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                44,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                44,
            ),
            UniquePtrDispatchResponseTestInvalidParamsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchResponseTestInvalidParamsTest>>(TestFactoryImplVtable::<DispatchResponseTestInvalidParamsTest>::new_dispatch_response_test_invalid_params_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestInvalidParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCH_RESPONSE_TEST_INVALID_PARAMS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        54,
                        <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchResponseTestFallThroughTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FallThrough".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                51,
            ),
            UniquePtrDispatchResponseTestFallThroughTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchResponseTestFallThroughTest>>(TestFactoryImplVtable::<DispatchResponseTestFallThroughTest>::new_dispatch_response_test_fall_through_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestFallThroughTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCH_RESPONSE_TEST_FALL_THROUGH_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::local!(fall_through, DispatchResponse);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), c"some details".as_ptr(), rt::zeroed!(allocator<i8>));
            DispatchResponse::fall_through_with_associated_data(fall_through, t.live());
        }
        let _fall_through = rt::guard(fall_through);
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        60,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        61,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 13], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchResponseTestFallThroughWithAssociatedDataTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FallThroughWithAssociatedData".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    58,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                58,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                58,
            ),
            UniquePtrDispatchResponseTestFallThroughWithAssociatedDataTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchResponseTestFallThroughWithAssociatedDataTest>>(TestFactoryImplVtable::<DispatchResponseTestFallThroughWithAssociatedDataTest>::new_dispatch_response_test_fall_through_with_associated_data_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchResponseTestFallThroughWithAssociatedDataTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCH_RESPONSE_TEST_FALL_THROUGH_WITH_ASSOCIATED_DATA_TEST_VTABLE.0.0.slots
            as *const rt::Table;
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
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 26], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestMessageMustBeAnObjectTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageMustBeAnObject".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                69,
            ),
            UniquePtrDispatchableTestMessageMustBeAnObjectTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestMessageMustBeAnObjectTest>>(TestFactoryImplVtable::<DispatchableTestMessageMustBeAnObjectTest>::new_dispatchable_test_message_must_be_an_object_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMustBeAnObjectTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCHABLE_TEST_MESSAGE_MUST_BE_AN_OBJECT_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        81,
                        <basic_string<i8>>::to_string_view({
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
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        83,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 40], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageMustHaveIntegerIdProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    78,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                78,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                78,
            ),
            UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestMessageMustHaveIntegerIdPropertyTest>>(TestFactoryImplVtable::<DispatchableTestMessageMustHaveIntegerIdPropertyTest>::new_dispatchable_test_message_must_have_integer_id_property_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMustHaveIntegerIdPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_TEST_VTABLE.0.0.slots
            as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        94,
                        <basic_string<i8>>::to_string_view({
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
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        97,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 40], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageMustHaveIntegerIdProperty_IncorrectType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    90,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                90,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                90,
            ),
            UniquePtrDispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest>>(TestFactoryImplVtable::<DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest>::new_dispatchable_test_message_must_have_integer_id_property_incorrect_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMustHaveIntegerIdPropertyIncorrectTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_INTEGER_ID_PROPERTY_INCORRECT_TYPE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        106,
                        <basic_string<i8>>::to_string_view({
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
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        108,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        109,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 43], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageMustHaveStringMethodProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    103,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                103,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                103,
            ),
            UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestMessageMustHaveStringMethodPropertyTest>>(TestFactoryImplVtable::<DispatchableTestMessageMustHaveStringMethodPropertyTest>::new_dispatchable_test_message_must_have_string_method_property_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMustHaveStringMethodPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_TEST_VTABLE.0.0.slots
            as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        120,
                        <basic_string<i8>>::to_string_view({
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
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        122,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        123,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 43], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageMustHaveStringMethodProperty_IncorrectType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                115,
            ),
            UniquePtrDispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest>>(TestFactoryImplVtable::<DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest>::new_dispatchable_test_message_must_have_string_method_property_incorrect_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMustHaveStringMethodPropertyIncorrectTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCHABLE_TEST_MESSAGE_MUST_HAVE_STRING_METHOD_PROPERTY_INCORRECT_TYPE_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        138,
                        <basic_string<i8>>::to_string_view({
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
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        140,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        141,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 45], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestMessageMayHaveStringSessionIdPropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageMayHaveStringSessionIdProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                129,
            ),
            UniquePtrDispatchableTestMessageMayHaveStringSessionIdPropertyTest::release({
                *t_4.p() = make_unique::<
                    TestFactoryImplVtable<DispatchableTestMessageMayHaveStringSessionIdPropertyTest>,
                >(TestFactoryImplVtable::<
                    DispatchableTestMessageMayHaveStringSessionIdPropertyTest,
                >::new_dispatchable_test_message_may_have_string_session_id_property_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMayHaveStringSessionIdPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_STRING_SESSION_ID_PROPERTY_TEST_VTABLE.0.0.slots
                as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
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
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        158,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 42], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestMessageMayHaveObjectParamsPropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageMayHaveObjectParamsProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    147,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                147,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                147,
            ),
            UniquePtrDispatchableTestMessageMayHaveObjectParamsPropertyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestMessageMayHaveObjectParamsPropertyTest>>(TestFactoryImplVtable::<DispatchableTestMessageMayHaveObjectParamsPropertyTest>::new_dispatchable_test_message_may_have_object_params_property_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageMayHaveObjectParamsPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCHABLE_TEST_MESSAGE_MAY_HAVE_OBJECT_PARAMS_PROPERTY_TEST_VTABLE.0.0.slots
            as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        169,
                        <basic_string<i8>>::to_string_view({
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
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        172,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 70], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestMessageWithUnknownPropertyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MessageWithUnknownProperty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                164,
            ),
            UniquePtrDispatchableTestMessageWithUnknownPropertyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestMessageWithUnknownPropertyTest>>(TestFactoryImplVtable::<DispatchableTestMessageWithUnknownPropertyTest>::new_dispatchable_test_message_with_unknown_property_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestMessageWithUnknownPropertyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCHABLE_TEST_MESSAGE_WITH_UNKNOWN_PROPERTY_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        let mut jsons = rt::room!(ArrayString4);
        <basic_string<i8>>::construct_with_s(
            &raw mut jsons.__elems as *mut basic_string<i8>,
            c"{\"id\":42,\"id\":42}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut jsons.__elems as *mut basic_string<i8>).add(1),
            c"{\"params\":null,\"params\":null}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut jsons.__elems as *mut basic_string<i8>).add(2),
            c"{\"method\":\"foo\",\"method\":\"foo\"}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut jsons.__elems as *mut basic_string<i8>).add(3),
            c"{\"sessionId\":\"42\",\"sessionId\":\"42\"}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _jsons = rt::guard(&raw mut jsons);
        for json in
            rt::each(ArrayString4::begin_const(&raw const jsons).__i, ArrayString4::end_const(&raw const jsons).__i)
        {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, basic_string<i8>);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    185,
                    {
                        add_str(t.p(), c"json = ".as_ptr(), json);
                        t.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size: 59,
                                _of: std::marker::PhantomData,
                            },
                            187,
                            <basic_string<i8>>::to_string_view({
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
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size: 59,
                                _of: std::marker::PhantomData,
                            },
                            189,
                            <basic_string<i8>>::to_string_view({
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
                    make_predicate_formatter_from_matcher_3::<PolymorphicMatcher<StartsWithMatcher>>(t_2.p(), {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestDuplicateMapKeyTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DuplicateMapKey".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    179,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                179,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                179,
            ),
            UniquePtrDispatchableTestDuplicateMapKeyTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestDuplicateMapKeyTest>>(TestFactoryImplVtable::<DispatchableTestDuplicateMapKeyTest>::new_dispatchable_test_duplicate_map_key_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestDuplicateMapKeyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const DISPATCHABLE_TEST_DUPLICATE_MAP_KEY_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        let mut jsons = rt::room!(ArrayString2);
        <basic_string<i8>>::construct_with_s(
            &raw mut jsons.__elems as *mut basic_string<i8>,
            c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":\"f421ssvaz4\"}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        <basic_string<i8>>::construct_with_s(
            (&raw mut jsons.__elems as *mut basic_string<i8>).add(1),
            c"{\"id\":42,\"method\":\"Foo.executeBar\",\"sessionId\":\"f421ssvaz4\",\"params\":null}".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        let _jsons = rt::guard(&raw mut jsons);
        for json in
            rt::each(ArrayString2::begin_const(&raw const jsons).__i, ArrayString2::end_const(&raw const jsons).__i)
        {
            rt::local!(gtest_trace, ScopedTrace);
            {
                rt::temp!(t, basic_string<i8>);
                ScopedTrace::construct_string(
                    gtest_trace,
                    c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                    203,
                    {
                        add_str(t.p(), c"json = ".as_ptr(), json);
                        t.live()
                    },
                );
            }
            let _gtest_trace = rt::guard(gtest_trace);
            rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size: 59,
                                _of: std::marker::PhantomData,
                            },
                            205,
                            <basic_string<i8>>::to_string_view({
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
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size: 59,
                                _of: std::marker::PhantomData,
                            },
                            207,
                            <basic_string<i8>>::to_string_view({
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size: 59,
                                _of: std::marker::PhantomData,
                            },
                            208,
                            <basic_string<i8>>::to_string_view({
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
                {
                    rt::temp!(t, basic_string<i8>);
                    EqHelper::compare::<[i8; 15], basic_string<i8>>(
                        &raw mut gtest_ar,
                        c"\"Foo.executeBar\"".as_ptr(),
                        c"std::string(dispatchable.Method().begin(), dispatchable.Method().end())".as_ptr(),
                        rt::literal(b"Foo.executeBar\0"),
                        {
                            <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                                t.p(),
                                Dispatchable::method(dispatchable).begin(),
                                Dispatchable::method(dispatchable).end(),
                                rt::zeroed!(allocator<i8>),
                            );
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
                            211,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, basic_string<i8>);
                    EqHelper::compare::<[i8; 11], basic_string<i8>>(
                        &raw mut gtest_ar,
                        c"\"f421ssvaz4\"".as_ptr(),
                        c"std::string(dispatchable.SessionId().begin(), dispatchable.SessionId().end())".as_ptr(),
                        rt::literal(b"f421ssvaz4\0"),
                        {
                            <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                                t.p(),
                                Dispatchable::session_id(dispatchable).begin(),
                                Dispatchable::session_id(dispatchable).end(),
                                rt::zeroed!(allocator<i8>),
                            );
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size: 59,
                                _of: std::marker::PhantomData,
                            },
                            214,
                            <basic_string<i8>>::to_string_view({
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestValidMessageParsesOKNoParamsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ValidMessageParsesOK_NoParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                196,
            ),
            UniquePtrDispatchableTestValidMessageParsesOKNoParamsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestValidMessageParsesOKNoParamsTest>>(TestFactoryImplVtable::<DispatchableTestValidMessageParsesOKNoParamsTest>::new_dispatchable_test_valid_message_parses_ok_no_params_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestValidMessageParsesOKNoParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_NO_PARAMS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut cbor);
        VectorWasmType::push_back_move_move_4(&raw mut cbor, encode_indefinite_length_map_start());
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
        VectorWasmType::push_back_move_move_4(&raw mut cbor, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut cbor);
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"associated data".as_ptr(),
                    __size: 15,
                    _of: std::marker::PhantomData
                },
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        240,
                        <basic_string<i8>>::to_string_view({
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        241,
                        <basic_string<i8>>::to_string_view({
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
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 15], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"Foo.executeBar\"".as_ptr(),
                    c"std::string(dispatchable.Method().begin(), dispatchable.Method().end())".as_ptr(),
                    rt::literal(b"Foo.executeBar\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            Dispatchable::method(dispatchable).begin(),
                            Dispatchable::method(dispatchable).end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 11], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"f421ssvaz4\"".as_ptr(),
                    c"std::string(dispatchable.SessionId().begin(), dispatchable.SessionId().end())".as_ptr(),
                    rt::literal(b"f421ssvaz4\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            Dispatchable::session_id(dispatchable).begin(),
                            Dispatchable::session_id(dispatchable).end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 15], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"params payload\"".as_ptr(),
                    c"std::string(params_tokenizer.GetString8().begin(), params_tokenizer.GetString8().end())".as_ptr(),
                    rt::literal(b"params payload\0"),
                    {
                        <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                            t.p(),
                            CBORTokenizer::get_string8(params_tokenizer).begin(),
                            CBORTokenizer::get_string8(params_tokenizer).end(),
                            rt::zeroed!(allocator<i8>),
                        );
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
                        252,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<basic_string_view<i8, CharTraitsI8>, [i8; 16]>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestValidMessageParsesOKWithParamsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ValidMessageParsesOK_WithParams".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                218,
            ),
            UniquePtrDispatchableTestValidMessageParsesOKWithParamsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestValidMessageParsesOKWithParamsTest>>(TestFactoryImplVtable::<DispatchableTestValidMessageParsesOKWithParamsTest>::new_dispatchable_test_valid_message_parses_ok_with_params_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestValidMessageParsesOKWithParamsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCHABLE_TEST_VALID_MESSAGE_PARSES_OK_WITH_PARAMS_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(VectorWasmType, cbor = VectorWasmType::new());
        let mut envelope = EnvelopeEncoder::new();
        EnvelopeEncoder::encode_start(&raw mut envelope, &raw mut cbor);
        VectorWasmType::push_back_move_move_4(&raw mut cbor, encode_indefinite_length_map_start());
        encode_string8(span_from(c"id".as_ptr()), &raw mut cbor);
        encode_int32(42, &raw mut cbor);
        encode_string8(span_from(c"method".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"Foo.executeBar".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"sessionId".as_ptr()), &raw mut cbor);
        encode_string8(span_from(c"f421ssvaz4".as_ptr()), &raw mut cbor);
        VectorWasmType::push_back_move_move_4(&raw mut cbor, encode_stop());
        EnvelopeEncoder::encode_stop(&raw mut envelope, &raw mut cbor);
        let trailing_junk_pos = VectorWasmType::size(&raw const cbor);
        VectorWasmType::push_back_move_move_4(&raw mut cbor, b't');
        VectorWasmType::push_back_move_move_4(&raw mut cbor, b'r');
        VectorWasmType::push_back_move_move_4(&raw mut cbor, b'a');
        VectorWasmType::push_back_move_move_4(&raw mut cbor, b'i');
        VectorWasmType::push_back_move_move_4(&raw mut cbor, b'l');
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const cbor),
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t_2.p());
                    let a_2 = t_2.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        279,
                        <basic_string<i8>>::to_string_view({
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
                EqHelper::compare::<[i8; 35], basic_string<i8>>(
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDispatchableTestFaultyCBORTrailingJunkTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DispatchableTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FaultyCBORTrailingJunk".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    256,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                256,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                256,
            ),
            UniquePtrDispatchableTestFaultyCBORTrailingJunkTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DispatchableTestFaultyCBORTrailingJunkTest>>(TestFactoryImplVtable::<DispatchableTestFaultyCBORTrailingJunkTest>::new_dispatchable_test_faulty_cbor_trailing_junk_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DispatchableTestFaultyCBORTrailingJunkTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const DISPATCHABLE_TEST_FAULTY_CBOR_TRAILING_JUNK_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(
            UniquePtrSerializable,
            serializable = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, DispatchResponse);
                DispatchResponse::invalid_params(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"invalid params message".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                });
                create_error_response(42, t_2.live())
            }
        );
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let status: Status = {
            rt::temp!(t, VectorWasmType);
            Serializable::serialize(t.p(), serializable.arrow());
            convert_cbor_to_json_string(span_from_vector::<u8>(t.live()), json)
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        295,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 69], basic_string<i8>>(&raw mut gtest_ar, c"\"{\\\"id\\\":42,\\\"error\\\":\" \"{\\\"code\\\":-32602,\" \"\\\"message\\\":\\\"invalid params message\\\"}}\"".as_ptr(), c"json".as_ptr(), rt::literal(b"{\"id\":42,\"error\":{\"code\":-32602,\"message\":\"invalid params message\"}}\0"), json);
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCreateErrorResponseTestSmokeTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CreateErrorResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    289,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                289,
            ),
            UniquePtrCreateErrorResponseTestSmokeTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CreateErrorResponseTestSmokeTestTest>>(TestFactoryImplVtable::<CreateErrorResponseTestSmokeTestTest>::new_create_error_response_test_smoke_test_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CreateErrorResponseTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CREATE_ERROR_RESPONSE_TEST_SMOKE_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(
            UniquePtrSerializable,
            serializable = {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, DispatchResponse);
                DispatchResponse::invalid_request(t_2.p(), {
                    <basic_string<i8>>::construct_with_s(t.p(), c"oops!".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                });
                create_error_notification(t_2.live())
            }
        );
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let status: Status = {
            rt::temp!(t, VectorWasmType);
            Serializable::serialize(t.p(), serializable.arrow());
            convert_cbor_to_json_string(span_from_vector::<u8>(t.live()), json)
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        309,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 44], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"error\\\":{\\\"code\\\":-32600,\\\"message\\\":\\\"oops!\\\"}}\"".as_ptr(),
                c"json".as_ptr(),
                rt::literal(b"{\"error\":{\"code\":-32600,\"message\":\"oops!\"}}\0"),
                json,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCreateErrorNotificationTestSmokeTestTest);
        <basic_string<i8>>::construct_with_s(
            t.p(),
            c"CreateErrorNotificationTest".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
        make_and_register_test_info(
            t.live(),
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    303,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                303,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                303,
            ),
            UniquePtrCreateErrorNotificationTestSmokeTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CreateErrorNotificationTestSmokeTestTest>>(TestFactoryImplVtable::<CreateErrorNotificationTestSmokeTestTest>::new_create_error_notification_test_smoke_test_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CreateErrorNotificationTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const CREATE_ERROR_NOTIFICATION_TEST_SMOKE_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(
            UniquePtrSerializable,
            serializable =
                create_response(42, UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()))
        );
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let status: Status = {
            rt::temp!(t, VectorWasmType);
            Serializable::serialize(t.p(), serializable.arrow());
            convert_cbor_to_json_string(span_from_vector::<u8>(t.live()), json)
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        318,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 22], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"id\\\":42,\\\"result\\\":{}}\"".as_ptr(),
                c"json".as_ptr(),
                rt::literal(b"{\"id\":42,\"result\":{}}\0"),
                json,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCreateResponseTestSmokeTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CreateResponseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    313,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                313,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                313,
            ),
            UniquePtrCreateResponseTestSmokeTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CreateResponseTestSmokeTestTest>>(
                    TestFactoryImplVtable::<CreateResponseTestSmokeTestTest>::new_create_response_test_smoke_test_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CreateResponseTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CREATE_RESPONSE_TEST_SMOKE_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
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
        rt::scoped!(
            UniquePtrSerializable,
            serializable = create_notification(
                c"Foo.bar".as_ptr(),
                UniquePtrSerializable::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())
            )
        );
        rt::object!(basic_string<i8>, json = <basic_string<i8>>::construct());
        let status: Status = {
            rt::temp!(t, VectorWasmType);
            Serializable::serialize(t.p(), serializable.arrow());
            convert_cbor_to_json_string(span_from_vector::<u8>(t.live()), json)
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        327,
                        <basic_string<i8>>::to_string_view({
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
            EqHelper::compare::<[i8; 33], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"{\\\"method\\\":\\\"Foo.bar\\\",\\\"params\\\":{}}\"".as_ptr(),
                c"json".as_ptr(),
                rt::literal(b"{\"method\":\"Foo.bar\",\"params\":{}}\0"),
                json,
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrCreateNotificationTestSmokeTestTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"CreateNotificationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SmokeTest".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    322,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                322,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                322,
            ),
            UniquePtrCreateNotificationTestSmokeTestTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<CreateNotificationTestSmokeTestTest>>(TestFactoryImplVtable::<CreateNotificationTestSmokeTestTest>::new_create_notification_test_smoke_test_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl CreateNotificationTestSmokeTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const CREATE_NOTIFICATION_TEST_SMOKE_TEST_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub cbor: VectorWasmType,
}

impl TestChannel {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: FrontendChannel::new(), cbor: VectorWasmType::new() };
        this.base.vptr = &raw const TEST_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_CHANNEL_VTABLE.0.0.slots as *const rt::Table;
        VectorWasmType::destroy(&raw mut (*this).cbor);
        FrontendChannel::destroy(this as *mut FrontendChannel);
    }

    #[inline]
    pub unsafe fn json(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct(ret);
        let _json = rt::guard(ret);
        convert_cbor_to_json_string(span_from_vector::<u8>(&raw const (*this).cbor), ret);
        core::mem::forget(_json);
    }

    #[inline]
    pub unsafe fn send_protocol_response(this: *mut Self, call_id: i32, mut message: UniquePtrSerializable) {
        let _message = rt::guard(&raw mut message);
        {
            rt::temp!(t, VectorWasmType);
            Serializable::serialize(t.p(), message.arrow());
            VectorWasmType::assign_move(&raw mut (*this).cbor, t.live());
        }
    }

    #[inline]
    pub unsafe fn send_protocol_notification(this: *mut Self, mut message: UniquePtrSerializable) {
        let _message = rt::guard(&raw mut message);
        {
            rt::temp!(t, VectorWasmType);
            Serializable::serialize(t.p(), message.arrow());
            VectorWasmType::assign_move(&raw mut (*this).cbor, t.live());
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
        rt::scoped!(VectorWasmType, message = VectorWasmType::new());
        convert_json_to_cbor(span_from(c"{\"id\":42,\"method\":\"Foo.bar\"}".as_ptr()), &raw mut message);
        rt::object!(
            dispatchable = Dispatchable::construct(
                span_from_vector::<u8>(&raw const message),
                basic_string_view::<i8, CharTraitsI8>::new(),
                &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::FatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            __size: 59,
                            _of: std::marker::PhantomData,
                        },
                        368,
                        <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 69], basic_string<i8>>(&raw mut gtest_ar, c"\"{\\\"id\\\":42,\\\"error\\\":\" \"{\\\"code\\\":-32601,\\\"message\\\":\\\"'Foo.bar' wasn't found\\\"}}\"".as_ptr(), c"channel.JSON()".as_ptr(), rt::literal(b"{\"id\":42,\"error\":{\"code\":-32601,\"message\":\"'Foo.bar' wasn't found\"}}\0"), {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUberDispatcherTestMethodNotFoundTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UberDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MethodNotFound".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    358,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                358,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                358,
            ),
            UniquePtrUberDispatcherTestMethodNotFoundTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UberDispatcherTestMethodNotFoundTest>>(TestFactoryImplVtable::<UberDispatcherTestMethodNotFoundTest>::new_uber_dispatcher_test_method_not_found_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UberDispatcherTestMethodNotFoundTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UBER_DISPATCHER_TEST_METHOD_NOT_FOUND_TEST_VTABLE.0.0.slots as *const rt::Table;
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
    pub dispatched_commands: VectorStringAllocator,
    pub executed_commands: VectorI32Allocator,
}

impl TestDomain {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const TEST_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        VectorI32Allocator::destroy(&raw mut (*this).executed_commands);
        VectorStringAllocator::destroy_2(&raw mut (*this).dispatched_commands);
        DomainDispatcher::destroy(this as *mut DomainDispatcher);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, channel: *mut FrontendChannel) {
        DomainDispatcher::construct(this as *mut DomainDispatcher, channel);
        (*this).base.vptr = &raw const TEST_DOMAIN_VTABLE.0.0.slots as *const rt::Table;
        (*this).dispatched_commands = VectorStringAllocator::new();
        (*this).executed_commands = VectorI32Allocator::new();
    }

    #[inline]
    pub unsafe fn dispatch(
        this: *mut Self,
        command_name: span<u8, *const u8>,
        dispatchable: *mut Dispatchable,
    ) -> bool {
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                t.p(),
                command_name.begin(),
                command_name.end(),
                rt::zeroed!(allocator<i8>),
            );
            VectorStringAllocator::push_back_move_string_basic_string(&raw mut (*this).dispatched_commands, t.live());
        }
        VectorI32Allocator::push_back_move_move(
            &raw mut (*this).executed_commands,
            Dispatchable::call_id(dispatchable),
        );
        true
    }

    /// Command names of the dispatched commands.
    #[inline]
    pub unsafe fn dispatched_commands(ret: *mut VectorStringAllocator, this: *const Self) {
        VectorStringAllocator::construct_copy_string(ret, &raw const (*this).dispatched_commands);
    }

    /// Call ids of the executed commands.
    #[inline]
    pub unsafe fn executed_commands(ret: *mut VectorI32Allocator, this: *const Self) {
        VectorI32Allocator::construct_copy(ret, &raw const (*this).executed_commands);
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
        rt::scoped!(
            UniquePtrTestDomain,
            foo_dispatcher = make_unique_0_test_domain(&raw mut channel as *mut FrontendChannel)
        );
        let foo = foo_dispatcher.get();
        rt::scoped!(
            UniquePtrTestDomain,
            bar_dispatcher = make_unique_0_test_domain(&raw mut channel as *mut FrontendChannel)
        );
        let bar = bar_dispatcher.get();
        {
            let mut t = rt::room!([PairU8SpanU8; 1]);
            rt::temp!(t_2, VectorU8SpanPairAllocatorU8);
            UberDispatcher::wire_backend(
                dispatcher,
                span_from(c"Foo".as_ptr()),
                {
                    VectorU8SpanPairAllocatorU8::construct_from_initializer_list_initializer_list_4(
                        t_2.p(),
                        initializer_list::<PairU8SpanU8> {
                            __begin: {
                                t = [PairU8SpanU8::with_u1(
                                    span_from(c"Foo.redirect".as_ptr()),
                                    span_from(c"Bar.redirected".as_ptr()),
                                )];
                                &raw const t
                            } as *const PairU8SpanU8,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                UniquePtrDomainDispatcher::from_unique_ptr::<UniquePtrTestDomain, TestDomain>(&raw mut foo_dispatcher),
            );
        }
        UberDispatcher::wire_backend(
            dispatcher,
            span_from(c"Bar".as_ptr()),
            &rt::scoped(VectorU8SpanPairAllocatorU8::new()).0,
            UniquePtrDomainDispatcher::from_unique_ptr::<UniquePtrTestDomain, TestDomain>(&raw mut bar_dispatcher),
        );
        {
            rt::scoped!(VectorWasmType, message = VectorWasmType::new());
            convert_json_to_cbor(span_from(c"{\"id\":42,\"method\":\"Foo.execute\"}".as_ptr()), &raw mut message);
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector::<u8>(&raw const message),
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size: 59,
                                _of: std::marker::PhantomData,
                            },
                            424,
                            <basic_string<i8>>::to_string_view({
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
            rt::scoped!(VectorWasmType, message = VectorWasmType::new());
            convert_json_to_cbor(span_from(c"{\"id\":43,\"method\":\"Foo.redirect\"}".as_ptr()), &raw mut message);
            rt::object!(
                dispatchable = Dispatchable::construct(
                    span_from_vector::<u8>(&raw const message),
                    basic_string_view::<i8, CharTraitsI8>::new(),
                    &mut rt::scoped(function_74::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>())).0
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
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                                __size: 59,
                                _of: std::marker::PhantomData,
                            },
                            432,
                            <basic_string<i8>>::to_string_view({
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
                rt::temp!(t, VectorStringAllocator);
                PredicateFormatterFromMatcherStr::call::<
                    VectorStringAllocator,
                    ElementsAreMatcher<tuple<*const i8>>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*const i8>>>(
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
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcherI32::call::<VectorI32Allocator, ElementsAreMatcher<tuple<i32>>, 1, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<i32>>>(elements_are_3::<i32>(
                        42,
                    )),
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
                rt::temp!(t, VectorStringAllocator);
                PredicateFormatterFromMatcherStr::call::<
                    VectorStringAllocator,
                    ElementsAreMatcher<tuple<*const i8>>,
                    0,
                    (),
                >(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<*const i8>>>(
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
                rt::temp!(t, VectorI32Allocator);
                PredicateFormatterFromMatcherI32::call::<VectorI32Allocator, ElementsAreMatcher<tuple<i32>>, 1, ()>(
                    &raw mut gtest_ar,
                    &make_predicate_formatter_from_matcher_2::<ElementsAreMatcher<tuple<i32>>>(elements_are_3::<i32>(
                        43,
                    )),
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrUberDispatcherTestDispatchingToDomainWithRedirectsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"UberDispatcherTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DispatchingToDomainWithRedirects".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    403,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                403,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/dispatch_test.cc".as_ptr(),
                403,
            ),
            UniquePtrUberDispatcherTestDispatchingToDomainWithRedirectsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<UberDispatcherTestDispatchingToDomainWithRedirectsTest>>(TestFactoryImplVtable::<UberDispatcherTestDispatchingToDomainWithRedirectsTest>::new_uber_dispatcher_test_dispatching_to_domain_with_redirects_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl UberDispatcherTestDispatchingToDomainWithRedirectsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const UBER_DISPATCHER_TEST_DISPATCHING_TO_DOMAIN_WITH_REDIRECTS_TEST_VTABLE.0.0.slots
            as *const rt::Table;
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
