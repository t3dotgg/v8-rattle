// Copyright 2018 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/status_test.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrStatusTestStatusTestSupportTest, UniquePtrStatusTestStatusToASCIIStringTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, expect_that_3, make_predicate_formatter_from_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::inspector_protocol::crdtp::status::{Error, Status};
use crate::third_party::inspector_protocol::crdtp::status_test_support::status_is;
use rt::{Place as _, Ptr, Text as _};

// =============================================================================
// Status and Error codes
// =============================================================================

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StatusTestStatusToASCIIStringTest {
    pub base: Test,
}

rt::derives!(StatusTestStatusToASCIIStringTest, base: Test);

impl StatusTestStatusToASCIIStringTest {
    pub unsafe fn test_body(&self) {
        let ok_status = Status::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                ok_status.to_ascii_string(t.p());
                EqHelper::compare::<[i8; 3], string, ()>(
                    gtest_ar.p(),
                    c"\"OK\"".p(),
                    c"ok_status.ToASCIIString()".p(),
                    Ptr::new(rt::literal(b"OK\0")),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                        16,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let json_error = Status::with_error(Error::JSON_PARSER_COLON_EXPECTED, 42);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, string);
                json_error.to_ascii_string(t.p());
                EqHelper::compare::<[i8; 36], string, ()>(
                    gtest_ar.p(),
                    c"\"JSON: colon expected at position 42\"".p(),
                    c"json_error.ToASCIIString()".p(),
                    Ptr::new(rt::literal(b"JSON: colon expected at position 42\0")),
                    t.live(),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                        18,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let cbor_error = Status::with_error(Error::CBOR_TRAILING_JUNK, 21);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::temp!(t, string);
            cbor_error.to_ascii_string(t.p());
            EqHelper::compare::<[i8; 35], string, ()>(
                gtest_ar.p(),
                c"\"CBOR: trailing junk at position 21\"".p(),
                c"cbor_error.ToASCIIString()".p(),
                Ptr::new(rt::literal(b"CBOR: trailing junk at position 21\0")),
                t.live(),
            );
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                    20,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StatusTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StatusToASCIIString".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    14,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                14,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                14,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStatusTestStatusToASCIIStringTest>(
                    TestFactoryImpl::<StatusTestStatusToASCIIStringTest>::new_status_test_status_to_ascii_string_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StatusTestStatusToASCIIStringTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATUS_TEST_STATUS_TO_ASCII_STRING_TEST_VTABLE));
        // =============================================================================
        // Status and Error codes
        // =============================================================================
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: StatusTestStatusToASCIIStringTestVtable {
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
pub struct StatusTestStatusTestSupportTest {
    pub base: Test,
}

rt::derives!(StatusTestStatusTestSupportTest, base: Test);

impl StatusTestStatusTestSupportTest {
    pub unsafe fn test_body(&self) {
        let ok_status = Status::new();
        expect_that_3!(ok_status.p(), c"ok_status", c"../../third_party/inspector_protocol/crdtp/status_test.cc", 25);
        let json_error = Status::with_error(Error::JSON_PARSER_COLON_EXPECTED, 42);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Status>, t = status_is(Error::JSON_PARSER_COLON_EXPECTED, 42));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Status>>,
                t_2 = make_predicate_formatter_from_matcher_2::<Matcher<Status>>(t)
            );
            t_2.call(gtest_ar.p(), c"json_error".p(), json_error.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                    27,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static STATUS_TEST_STATUS_TEST_SUPPORT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_status_test_status_test_support_test_test_info() {
    *STATUS_TEST_STATUS_TEST_SUPPORT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"StatusTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"StatusTestSupport".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    23,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                23,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/status_test.cc".p(),
                23,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrStatusTestStatusTestSupportTest>(
                    TestFactoryImpl::<StatusTestStatusTestSupportTest>::new_status_test_status_test_support_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl StatusTestStatusTestSupportTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(STATUS_TEST_STATUS_TEST_SUPPORT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: StatusTestStatusTestSupportTestVtable {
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
