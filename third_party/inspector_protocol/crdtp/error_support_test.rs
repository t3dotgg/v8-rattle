// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/error_support_test.cc

use std::ptr;
use crate::lib::memory::{UniquePtrErrorSupportTestEmptyTest, UniquePtrErrorSupportTestNestingTest, allocator, make_unique};
use crate::lib::string::string;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTestEmptyTest {
    pub base: Test,
}

rt::derives!(ErrorSupportTestEmptyTest, base: Test);

impl ErrorSupportTestEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(ErrorSupport, errors = ErrorSupport::new());
        expect_true_2!(
            errors.errors().empty(),
            c"../../third_party/inspector_protocol/crdtp/error_support_test.cc",
            c"errors.Errors().empty()",
            15
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ErrorSupportTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Empty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    13,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".p(),
                13,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".p(),
                13,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrErrorSupportTestEmptyTest>(
                    TestFactoryImpl::<ErrorSupportTestEmptyTest>::new_error_support_test_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ErrorSupportTestEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ERROR_SUPPORT_TEST_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTestEmptyTestVtable {
    pub destroy: unsafe fn(*mut ErrorSupportTestEmptyTest),
    pub delete: unsafe fn(*mut ErrorSupportTestEmptyTest),
    pub set_up: unsafe fn(*mut ErrorSupportTestEmptyTest),
    pub tear_down: unsafe fn(*mut ErrorSupportTestEmptyTest),
    pub test_body: unsafe fn(*mut ErrorSupportTestEmptyTest),
    pub setup: unsafe fn(*mut ErrorSupportTestEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ERROR_SUPPORT_TEST_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<ErrorSupportTestEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ErrorSupportTestEmptyTestVtable {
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
pub struct ErrorSupportTestNestingTest {
    pub base: Test,
}

rt::derives!(ErrorSupportTestNestingTest, base: Test);

impl ErrorSupportTestNestingTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(ErrorSupport, errors = ErrorSupport::new());
        // Enter field foo, inter element at index 42, enter field bar, and encounter
        // an error there ("something wrong").
        errors.push();
        errors.set_name(c"foo".p());
        errors.push();
        errors.set_index(42);
        errors.push();
        errors.set_name(c"bar_sibling".p());
        errors.set_name(c"bar".p());
        errors.add_error(c"something wrong".p());
        errors.pop(); // bar
        errors.pop(); // 42
        // The common case is actually that we'll enter some field, set the name
        // or index, and leave without ever producing an error.
        errors.push();
        errors.set_name(c"no_error_here".p());
        errors.pop(); // no_error_here
        errors.push();
        errors.set_name(c"bang".p());
        errors.add_error(c"one last error".p());
        errors.pop(); // bang
        errors.pop(); // foo
        rt::scoped!(
            string,
            out = string::with_first(errors.errors().begin(), errors.errors().end(), rt::zeroed!(allocator<i8>))
        );
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<[i8; 54], string, ()>(c"\"foo.42.bar: something wrong; foo.bang: one last error\"".p(), c"out".p(), Ptr::new(rt::literal(b"foo.42.bar: something wrong; foo.bang: one last error\0")), out.p()));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".p(),
                    43,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static ERROR_SUPPORT_TEST_NESTING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_error_support_test_nesting_test_test_info() {
    *ERROR_SUPPORT_TEST_NESTING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ErrorSupportTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Nesting".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".p(),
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
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".p(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".p(),
                18,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrErrorSupportTestNestingTest>(
                    TestFactoryImpl::<ErrorSupportTestNestingTest>::new_error_support_test_nesting_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ErrorSupportTestNestingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(ERROR_SUPPORT_TEST_NESTING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTestNestingTestVtable {
    pub destroy: unsafe fn(*mut ErrorSupportTestNestingTest),
    pub delete: unsafe fn(*mut ErrorSupportTestNestingTest),
    pub set_up: unsafe fn(*mut ErrorSupportTestNestingTest),
    pub tear_down: unsafe fn(*mut ErrorSupportTestNestingTest),
    pub test_body: unsafe fn(*mut ErrorSupportTestNestingTest),
    pub setup: unsafe fn(*mut ErrorSupportTestNestingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static ERROR_SUPPORT_TEST_NESTING_TEST_VTABLE: rt::Const<(rt::VTable<ErrorSupportTestNestingTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: ErrorSupportTestNestingTestVtable {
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
