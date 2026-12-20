// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/cppgc/logging-unittest.cc

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_36d5_d36d5, __Cr_unique_ptr_a684_9a684, make_unique_T_712, unique_ptr_79dd, unique_ptr_9a89,
    unique_ptr_DeathTest,
};
use crate::lib::source_location::source_location;
use crate::lib::string::basic_string;
use crate::src::heap::cppgc_internal::logging::FatalImpl;
use crate::test_::unittests::copies::lib::source_location::__Cr_source_location___impl_value_76df5;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{AlwaysTrue, GetTestTypeId, MakeAndRegisterTestInfo};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_Pass_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_Pass_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_Pass_Test),
    pub delete: unsafe fn(*mut LoggingTest_Pass_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_Pass_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_Pass_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_Pass_Test),
    pub Setup: unsafe fn(*mut LoggingTest_Pass_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_Pass_Test_VTABLE: rt::Const<(rt::VTable<LoggingTest_Pass_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingTest_Pass_Test_vtable {
            destroy: LoggingTest_Pass_Test::dtor,
            delete: |p0| unsafe {
                LoggingTest_Pass_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoggingTest_Pass_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoggingTest_Pass_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_Pass_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static LoggingTest_Pass_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_Pass_Test_test_info_() {
    *LoggingTest_Pass_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_79dd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Pass".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                29,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                29,
            ),
            unique_ptr_79dd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_Pass_Test>>(TestFactoryImpl::<
                    LoggingTest_Pass_Test,
                >::internal_new_8df41(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_Pass_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_Fail_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_Fail_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_Fail_Test),
    pub delete: unsafe fn(*mut LoggingTest_Fail_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_Fail_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_Fail_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_Fail_Test),
    pub Setup: unsafe fn(*mut LoggingTest_Fail_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_Fail_Test_VTABLE: rt::Const<(rt::VTable<LoggingTest_Fail_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingTest_Fail_Test_vtable {
            destroy: LoggingTest_Fail_Test::dtor,
            delete: |p0| unsafe {
                LoggingTest_Fail_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoggingTest_Fail_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoggingTest_Fail_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_Fail_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"do { if ((__builtin_expect(!!(!(false)), 0))) { ::cppgc::internal::FatalImpl(\"false\"); } } while (false)".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(), 38, &raw mut gtest_dt)
                } {
                    jump = 1;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 1;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                FatalImpl(
                                    c"false".as_ptr(),
                                    SourceLocation::Current(source_location {
                                        __ptr_: __Cr_source_location___impl_value_76df5.p(),
                                    }),
                                );
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_2, Message);
                    rt::temp!(t_4, AssertHelper);
                    Message::ctor(t_2.p());
                    let a_3 = t_2.live() as *const Message;
                    AssertHelper::ctor(
                        t_4.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                        38,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static LoggingTest_Fail_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_Fail_Test_test_info_() {
    *LoggingTest_Fail_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9a89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Fail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                34,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                34,
            ),
            unique_ptr_9a89::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_Fail_Test>>(TestFactoryImpl::<
                    LoggingTest_Fail_Test,
                >::internal_new_2a0d9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_Fail_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_DontReportUnused_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_DontReportUnused_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_DontReportUnused_Test),
    pub delete: unsafe fn(*mut LoggingTest_DontReportUnused_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_DontReportUnused_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_DontReportUnused_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_DontReportUnused_Test),
    pub Setup: unsafe fn(*mut LoggingTest_DontReportUnused_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_DontReportUnused_Test_VTABLE: rt::Const<
    (rt::VTable<LoggingTest_DontReportUnused_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTest_DontReportUnused_Test_vtable {
        destroy: LoggingTest_DontReportUnused_Test::dtor,
        delete: |p0| unsafe {
            LoggingTest_DontReportUnused_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingTest_DontReportUnused_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingTest_DontReportUnused_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_DontReportUnused_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static LoggingTest_DontReportUnused_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_DontReportUnused_Test_test_info_() {
    *LoggingTest_DontReportUnused_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_36d5_d36d5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DontReportUnused".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                41,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                41,
            ),
            __Cr_unique_ptr_36d5_d36d5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_DontReportUnused_Test>>(TestFactoryImpl::<
                    LoggingTest_DontReportUnused_Test,
                >::internal_new_9878b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_DontReportUnused_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_ConstexprContext_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_ConstexprContext_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_ConstexprContext_Test),
    pub delete: unsafe fn(*mut LoggingTest_ConstexprContext_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_ConstexprContext_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_ConstexprContext_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_ConstexprContext_Test),
    pub Setup: unsafe fn(*mut LoggingTest_ConstexprContext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_ConstexprContext_Test_VTABLE: rt::Const<
    (rt::VTable<LoggingTest_ConstexprContext_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTest_ConstexprContext_Test_vtable {
        destroy: LoggingTest_ConstexprContext_Test::dtor,
        delete: |p0| unsafe {
            LoggingTest_ConstexprContext_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingTest_ConstexprContext_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingTest_ConstexprContext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_ConstexprContext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {}
}

pub static LoggingTest_ConstexprContext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_ConstexprContext_Test_test_info_() {
    *LoggingTest_ConstexprContext_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a684_9a684);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstexprContext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                47,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/cppgc/logging-unittest.cc".as_ptr(),
                47,
            ),
            __Cr_unique_ptr_a684_9a684::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_ConstexprContext_Test>>(TestFactoryImpl::<
                    LoggingTest_ConstexprContext_Test,
                >::internal_new_05c3b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_ConstexprContext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
