// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/logging-unittest.cc

use std::ptr;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrLoggingTestConstexprContextTest, UniquePtrLoggingTestDontReportUnusedTest, UniquePtrLoggingTestFailTest,
    UniquePtrLoggingTestPassTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::source_location::source_location;
use crate::lib::string::string;
use crate::src::heap::cppgc_internal::logging::fatal_impl;
use crate::test_::unittests::copies::lib::source_location::{SOURCE_LOCATION_IMPL_159_VALUE, SOURCE_LOCATION_IMPL_79_VALUE};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    always_true, get_test_type_id, make_and_register_test_info,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ForkingDeathTest, exited_unsuccessfully,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestPassTest {
    pub base: Test,
}

rt::derives!(LoggingTestPassTest, base: Test);

impl LoggingTestPassTest {
    pub unsafe fn test_body(&self) {
        if !true {
            fatal_impl(
                c"true".p(),
                SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_159_VALUE.p() }),
            );
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Pass".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    29,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                29,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                29,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingTestPassTest>(
                    TestFactoryImpl::<LoggingTestPassTest>::new_logging_test_pass_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingTestPassTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_PASS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoggingTestPassTestVtable {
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
pub struct LoggingTestFailTest {
    pub base: Test,
}

rt::derives!(LoggingTestFailTest, base: Test);

impl LoggingTestFailTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(Ptr::new(rt::EMPTY.as_ptr())));
                    !DeathTest::create(c"do { if ((__builtin_expect(!!(!(false)), 0))) { ::cppgc::internal::FatalImpl(\"false\"); } } while (false)".p(), t, c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(), 38, gtest_dt.p())
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr =
                        rt::scoped(unique_ptr::<DeathTest, default_delete<DeathTest>>::with_ptr(gtest_dt));
                    match gtest_dt.assume_role() {
                        TestRole::OVERSEE_TEST => {
                            if !gtest_dt
                                .cast::<DeathTestImpl>()
                                .passed(exited_unsuccessfully(gtest_dt.cast::<ForkingDeathTest>().wait()))
                            {
                                jump = 1;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                if !false {
                                    fatal_impl(
                                        c"false".p(),
                                        SourceLocation::current(source_location {
                                            __ptr: SOURCE_LOCATION_IMPL_79_VALUE.p(),
                                        }),
                                    );
                                }
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                        38,
                        DeathTest::last_message()
                    )
                );
                t_2.assign(t);
            }
            break;
        }
    }
}

pub static LOGGING_TEST_FAIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_test_fail_test_test_info() {
    *LOGGING_TEST_FAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Fail".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    34,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                34,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingTestFailTest>(
                    TestFactoryImpl::<LoggingTestFailTest>::new_logging_test_fail_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingTestFailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_FAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoggingTestFailTestVtable {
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
pub struct LoggingTestDontReportUnusedTest {
    pub base: Test,
}

rt::derives!(LoggingTestDontReportUnusedTest, base: Test);

impl LoggingTestDontReportUnusedTest {
    pub unsafe fn test_body(&self) {}
}

pub static LOGGING_TEST_DONT_REPORT_UNUSED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_test_dont_report_unused_test_test_info() {
    *LOGGING_TEST_DONT_REPORT_UNUSED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DontReportUnused".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    41,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                41,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                41,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingTestDontReportUnusedTest>(
                    TestFactoryImpl::<LoggingTestDontReportUnusedTest>::new_logging_test_dont_report_unused_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingTestDontReportUnusedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_DONT_REPORT_UNUSED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingTestDontReportUnusedTestVtable {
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
pub struct LoggingTestConstexprContextTest {
    pub base: Test,
}

rt::derives!(LoggingTestConstexprContextTest, base: Test);

impl LoggingTestConstexprContextTest {
    pub unsafe fn test_body(&self) {}
}

pub static LOGGING_TEST_CONSTEXPR_CONTEXT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_test_constexpr_context_test_test_info() {
    *LOGGING_TEST_CONSTEXPR_CONTEXT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstexprContext".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    47,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                47,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".p(),
                47,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingTestConstexprContextTest>(
                    TestFactoryImpl::<LoggingTestConstexprContextTest>::new_logging_test_constexpr_context_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingTestConstexprContextTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_CONSTEXPR_CONTEXT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoggingTestConstexprContextTestVtable {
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
