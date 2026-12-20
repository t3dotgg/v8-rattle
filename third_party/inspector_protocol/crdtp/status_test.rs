// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status_test.cc

use crate::lib::memory::{
    UniquePtrStatusTestStatusTestSupportTest, UniquePtrStatusTestStatusToASCIIStringTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use crate::third_party::inspector_protocol::crdtp::status_test_support::{status_is, status_is_ok};

// =============================================================================
// Status and Error codes
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTestStatusToASCIIStringTest {
    pub base: Test,
}

impl StatusTestStatusToASCIIStringTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ok_status = Status::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 3], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"OK\"".as_ptr(),
                    c"ok_status.ToASCIIString()".as_ptr(),
                    rt::literal(b"OK\0"),
                    {
                        Status::to_ascii_string(t.p(), &raw const ok_status);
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let json_error = Status::with_error(Error::JSON_PARSER_COLON_EXPECTED, 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 36], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"JSON: colon expected at position 42\"".as_ptr(),
                    c"json_error.ToASCIIString()".as_ptr(),
                    rt::literal(b"JSON: colon expected at position 42\0"),
                    {
                        Status::to_ascii_string(t.p(), &raw const json_error);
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let cbor_error = Status::with_error(Error::CBOR_TRAILING_JUNK, 21);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, basic_string<i8>);
                EqHelper::compare::<[i8; 35], basic_string<i8>>(
                    &raw mut gtest_ar,
                    c"\"CBOR: trailing junk at position 21\"".as_ptr(),
                    c"cbor_error.ToASCIIString()".as_ptr(),
                    rt::literal(b"CBOR: trailing junk at position 21\0"),
                    {
                        Status::to_ascii_string(t.p(), &raw const cbor_error);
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrStatusTestStatusToASCIIStringTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatusTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StatusToASCIIString".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                14,
            ),
            UniquePtrStatusTestStatusToASCIIStringTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatusTestStatusToASCIIStringTest>>(TestFactoryImplVtable::<StatusTestStatusToASCIIStringTest>::new_status_test_status_to_ascii_string_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatusTestStatusToASCIIStringTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STATUS_TEST_STATUS_TO_ASCII_STRING_TEST_VTABLE.0.0.slots as *const rt::Table;
        // =============================================================================
        // Status and Error codes
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTestStatusToASCIIStringTestVtable {
    pub destroy: unsafe fn(*mut StatusTestStatusToASCIIStringTest),
    pub delete: unsafe fn(*mut StatusTestStatusToASCIIStringTest),
    pub set_up: unsafe fn(*mut StatusTestStatusToASCIIStringTest),
    pub tear_down: unsafe fn(*mut StatusTestStatusToASCIIStringTest),
    pub test_body: unsafe fn(*mut StatusTestStatusToASCIIStringTest),
    pub setup: unsafe fn(*mut StatusTestStatusToASCIIStringTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATUS_TEST_STATUS_TO_ASCII_STRING_TEST_VTABLE: rt::Const<(
    rt::VTable<StatusTestStatusToASCIIStringTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatusTestStatusToASCIIStringTestVtable {
        destroy: StatusTestStatusToASCIIStringTest::destroy,
        delete: |p0| unsafe {
            StatusTestStatusToASCIIStringTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatusTestStatusToASCIIStringTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTestStatusTestSupportTest {
    pub base: Test,
}

impl StatusTestStatusTestSupportTest {
    pub unsafe fn test_body(this: *mut Self) {
        let ok_status = Status::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is_ok(t.p());
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"ok_status".as_ptr(),
                    &raw const ok_status,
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let json_error = Status::with_error(Error::JSON_PARSER_COLON_EXPECTED, 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<Status>);
                rt::temp!(t_2, PredicateFormatterFromMatcher<Matcher<Status>>);
                make_predicate_formatter_from_matcher::<Matcher<Status>>(t_2.p(), {
                    status_is(t.p(), Error::JSON_PARSER_COLON_EXPECTED, 42);
                    t.live()
                });
                PredicateFormatterFromMatcher::<Matcher<Status>>::call::<Status, Status, 0, ()>(
                    &raw mut gtest_ar,
                    t_2.live(),
                    c"json_error".as_ptr(),
                    &raw const json_error,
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
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static STATUS_TEST_STATUS_TEST_SUPPORT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_status_test_status_test_support_test_test_info() {
    *STATUS_TEST_STATUS_TEST_SUPPORT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrStatusTestStatusTestSupportTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"StatusTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"StatusTestSupport".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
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
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".as_ptr(),
                23,
            ),
            UniquePtrStatusTestStatusTestSupportTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<StatusTestStatusTestSupportTest>>(
                    TestFactoryImplVtable::<StatusTestStatusTestSupportTest>::new_status_test_status_test_support_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl StatusTestStatusTestSupportTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const STATUS_TEST_STATUS_TEST_SUPPORT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTestStatusTestSupportTestVtable {
    pub destroy: unsafe fn(*mut StatusTestStatusTestSupportTest),
    pub delete: unsafe fn(*mut StatusTestStatusTestSupportTest),
    pub set_up: unsafe fn(*mut StatusTestStatusTestSupportTest),
    pub tear_down: unsafe fn(*mut StatusTestStatusTestSupportTest),
    pub test_body: unsafe fn(*mut StatusTestStatusTestSupportTest),
    pub setup: unsafe fn(*mut StatusTestStatusTestSupportTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static STATUS_TEST_STATUS_TEST_SUPPORT_TEST_VTABLE: rt::Const<
    (rt::VTable<StatusTestStatusTestSupportTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StatusTestStatusTestSupportTestVtable {
        destroy: StatusTestStatusTestSupportTest::destroy,
        delete: |p0| unsafe {
            StatusTestStatusTestSupportTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: StatusTestStatusTestSupportTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
