// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/logging-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrLoggingTestConstexprContextTest, UniquePtrLoggingTestDontReportUnusedTest,
    UniquePtrLoggingTestFailTest, UniquePtrLoggingTestPassTest, allocator, make_unique,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::heap::cppgc_internal::logging::fatal_impl;
use crate::test_::unittests::copies::lib::source_location::{
    SOURCE_LOCATION_IMPL_276_VALUE, SOURCE_LOCATION_IMPL_415_VALUE,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestPassTest {
    pub base: Test,
}

impl LoggingTestPassTest {
    pub unsafe fn test_body(this: *mut Self) {
        if !true {
            fatal_impl(
                c"true".as_ptr(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_415_VALUE.p() }),
            );
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestPassTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Pass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    29,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                29,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                29,
            ),
            UniquePtrLoggingTestPassTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestPassTest>>(TestFactoryImplVtable::<
                    LoggingTestPassTest,
                >::new_logging_test_pass_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTestPassTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_TEST_PASS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestPassTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestPassTest),
    pub delete: unsafe fn(*mut LoggingTestPassTest),
    pub set_up: unsafe fn(*mut LoggingTestPassTest),
    pub tear_down: unsafe fn(*mut LoggingTestPassTest),
    pub test_body: unsafe fn(*mut LoggingTestPassTest),
    pub setup: unsafe fn(*mut LoggingTestPassTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_PASS_TEST_VTABLE: rt::Const<(rt::VTable<LoggingTestPassTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingTestPassTestVtable {
            destroy: LoggingTestPassTest::destroy,
            delete: |p0| unsafe {
                LoggingTestPassTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoggingTestPassTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestFailTest {
    pub base: Test,
}

impl LoggingTestFailTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"do { if ((__builtin_expect(!!(!(false)), 0))) { ::cppgc::internal::FatalImpl(\"false\"); } } while (false)".as_ptr(), {
                        make_death_test_matcher(t.p(), rt::EMPTY.as_ptr());
                        t.live()
                    }, c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(), 38, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(UniquePtrDeathTest::with_p(gtest_dt));
                    match TestRole::test_role(((**(gtest_dt as *const *const DeathTestVtable)).assume_role)(gtest_dt)) {
                        TestRole::OVERSEE_TEST => {
                            if !DeathTestImpl::passed(
                                gtest_dt as *mut DeathTestImpl,
                                exited_unsuccessfully(ForkingDeathTest::wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                if !false {
                                    fatal_impl(
                                        c"false".as_ptr(),
                                        SourceLocation::current(source_location {
                                            __ptr: SOURCE_LOCATION_IMPL_276_VALUE.p(),
                                        }),
                                    );
                                }
                            }
                            DeathTestImpl::abort(
                                gtest_dt as *mut DeathTestImpl,
                                DeathTestAbortReason::TEST_DID_NOT_DIE,
                            );
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                        38,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
            break;
        }
    }
}

pub static LOGGING_TEST_FAIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_test_fail_test_test_info() {
    *LOGGING_TEST_FAIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestFailTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Fail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    34,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                34,
            ),
            UniquePtrLoggingTestFailTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestFailTest>>(TestFactoryImplVtable::<
                    LoggingTestFailTest,
                >::new_logging_test_fail_test(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTestFailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_TEST_FAIL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestFailTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestFailTest),
    pub delete: unsafe fn(*mut LoggingTestFailTest),
    pub set_up: unsafe fn(*mut LoggingTestFailTest),
    pub tear_down: unsafe fn(*mut LoggingTestFailTest),
    pub test_body: unsafe fn(*mut LoggingTestFailTest),
    pub setup: unsafe fn(*mut LoggingTestFailTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_FAIL_TEST_VTABLE: rt::Const<(rt::VTable<LoggingTestFailTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingTestFailTestVtable {
            destroy: LoggingTestFailTest::destroy,
            delete: |p0| unsafe {
                LoggingTestFailTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoggingTestFailTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestDontReportUnusedTest {
    pub base: Test,
}

impl LoggingTestDontReportUnusedTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static LOGGING_TEST_DONT_REPORT_UNUSED_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_test_dont_report_unused_test_test_info() {
    *LOGGING_TEST_DONT_REPORT_UNUSED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestDontReportUnusedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DontReportUnused".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    41,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                41,
            ),
            UniquePtrLoggingTestDontReportUnusedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestDontReportUnusedTest>>(
                    TestFactoryImplVtable::<LoggingTestDontReportUnusedTest>::new_logging_test_dont_report_unused_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTestDontReportUnusedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_TEST_DONT_REPORT_UNUSED_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestDontReportUnusedTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestDontReportUnusedTest),
    pub delete: unsafe fn(*mut LoggingTestDontReportUnusedTest),
    pub set_up: unsafe fn(*mut LoggingTestDontReportUnusedTest),
    pub tear_down: unsafe fn(*mut LoggingTestDontReportUnusedTest),
    pub test_body: unsafe fn(*mut LoggingTestDontReportUnusedTest),
    pub setup: unsafe fn(*mut LoggingTestDontReportUnusedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_DONT_REPORT_UNUSED_TEST_VTABLE: rt::Const<
    (rt::VTable<LoggingTestDontReportUnusedTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTestDontReportUnusedTestVtable {
        destroy: LoggingTestDontReportUnusedTest::destroy,
        delete: |p0| unsafe {
            LoggingTestDontReportUnusedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingTestDontReportUnusedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestConstexprContextTest {
    pub base: Test,
}

impl LoggingTestConstexprContextTest {
    pub unsafe fn test_body(this: *mut Self) {}
}

pub static LOGGING_TEST_CONSTEXPR_CONTEXT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_test_constexpr_context_test_test_info() {
    *LOGGING_TEST_CONSTEXPR_CONTEXT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestConstexprContextTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstexprContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    47,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                47,
            ),
            UniquePtrLoggingTestConstexprContextTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestConstexprContextTest>>(
                    TestFactoryImplVtable::<LoggingTestConstexprContextTest>::new_logging_test_constexpr_context_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTestConstexprContextTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_TEST_CONSTEXPR_CONTEXT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestConstexprContextTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestConstexprContextTest),
    pub delete: unsafe fn(*mut LoggingTestConstexprContextTest),
    pub set_up: unsafe fn(*mut LoggingTestConstexprContextTest),
    pub tear_down: unsafe fn(*mut LoggingTestConstexprContextTest),
    pub test_body: unsafe fn(*mut LoggingTestConstexprContextTest),
    pub setup: unsafe fn(*mut LoggingTestConstexprContextTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_CONSTEXPR_CONTEXT_TEST_VTABLE: rt::Const<(rt::VTable<LoggingTestConstexprContextTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingTestConstexprContextTestVtable {
            destroy: LoggingTestConstexprContextTest::destroy,
            delete: |p0| unsafe {
                LoggingTestConstexprContextTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoggingTestConstexprContextTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
