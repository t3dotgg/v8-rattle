// Copyright 2020 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From third_party/inspector_protocol/crdtp/error_support_test.cc

use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{UniquePtrErrorSupportTestEmptyTest, UniquePtrErrorSupportTestNestingTest, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::inspector_protocol::crdtp::error_support::ErrorSupport;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTestEmptyTest {
    pub base: Test,
}

impl ErrorSupportTestEmptyTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(errors = ErrorSupport::construct());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(ErrorSupport::errors(errors).empty()),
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
                            __data: c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                            __size: 64,
                            _of: std::marker::PhantomData,
                        },
                        15,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"errors.Errors().empty()".as_ptr(),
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
    *TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrErrorSupportTestEmptyTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ErrorSupportTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Empty".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        13,
                    );
                    t_2.live()
                },
                get_test_type_id(),
                SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                    c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                    13,
                ),
                SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                    c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                    13,
                ),
                UniquePtrErrorSupportTestEmptyTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ErrorSupportTestEmptyTest>>(
                        TestFactoryImplVtable::<ErrorSupportTestEmptyTest>::new_error_support_test_empty_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ErrorSupportTestEmptyTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ERROR_SUPPORT_TEST_EMPTY_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: ErrorSupportTestEmptyTestVtable {
            destroy: ErrorSupportTestEmptyTest::destroy,
            delete: |p0| unsafe {
                ErrorSupportTestEmptyTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ErrorSupportTestEmptyTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ErrorSupportTestNestingTest {
    pub base: Test,
}

impl ErrorSupportTestNestingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(errors = ErrorSupport::construct());
        // Enter field foo, inter element at index 42, enter field bar, and encounter
        // an error there ("something wrong").
        ErrorSupport::push(errors);
        ErrorSupport::set_name(errors, c"foo".as_ptr());
        ErrorSupport::push(errors);
        ErrorSupport::set_index(errors, 42);
        ErrorSupport::push(errors);
        ErrorSupport::set_name(errors, c"bar_sibling".as_ptr());
        ErrorSupport::set_name(errors, c"bar".as_ptr());
        ErrorSupport::add_error(errors, c"something wrong".as_ptr());
        ErrorSupport::pop(errors); // bar
        ErrorSupport::pop(errors); // 42
        // The common case is actually that we'll enter some field, set the name
        // or index, and leave without ever producing an error.
        ErrorSupport::push(errors);
        ErrorSupport::set_name(errors, c"no_error_here".as_ptr());
        ErrorSupport::pop(errors); // no_error_here
        ErrorSupport::push(errors);
        ErrorSupport::set_name(errors, c"bang".as_ptr());
        ErrorSupport::add_error(errors, c"one last error".as_ptr());
        ErrorSupport::pop(errors); // bang
        ErrorSupport::pop(errors); // foo
        rt::object!(
            basic_string<i8>,
            out = <basic_string<i8>>::construct_with_first::<__wrap_iter<*const u8>, ()>(
                ErrorSupport::errors(errors).begin(),
                ErrorSupport::errors(errors).end(),
                rt::zeroed!(allocator<i8>)
            )
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<[i8; 54], basic_string<i8>>(
                &raw mut gtest_ar,
                c"\"foo.42.bar: something wrong; foo.bang: one last error\"".as_ptr(),
                c"out".as_ptr(),
                rt::literal(b"foo.42.bar: something wrong; foo.bang: one last error\0"),
                out,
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
                        c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static ERROR_SUPPORT_TEST_NESTING_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_error_support_test_nesting_test_test_info() {
    *ERROR_SUPPORT_TEST_NESTING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrErrorSupportTestNestingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ErrorSupportTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Nesting".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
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
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                18,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../third_party/inspector_protocol/crdtp/error_support_test.cc".as_ptr(),
                18,
            ),
            UniquePtrErrorSupportTestNestingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ErrorSupportTestNestingTest>>(
                    TestFactoryImplVtable::<ErrorSupportTestNestingTest>::new_error_support_test_nesting_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ErrorSupportTestNestingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const ERROR_SUPPORT_TEST_NESTING_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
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
        type_info: std::ptr::null(),
        slots: ErrorSupportTestNestingTestVtable {
            destroy: ErrorSupportTestNestingTest::destroy,
            delete: |p0| unsafe {
                ErrorSupportTestNestingTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ErrorSupportTestNestingTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
