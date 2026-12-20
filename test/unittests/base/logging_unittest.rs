// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/logging-unittest.cc

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrDeathTest, UniquePtrLoggingDeathTestCheckCharsTest, UniquePtrLoggingDeathTestCollectionsOfUnprintableTest,
    UniquePtrLoggingDeathTestCollectionsTest, UniquePtrLoggingDeathTestDcheckIsOnlyFatalInDebugTest,
    UniquePtrLoggingDeathTestFatalKillsTest, UniquePtrLoggingDeathTestOutputEnumValuesTest,
    UniquePtrLoggingDeathTestOutputEnumWithOutputOperatorTest, UniquePtrLoggingDeathTestOutputLongValuesTest,
    UniquePtrLoggingDeathTestOutputSingleCharEnumTest, UniquePtrLoggingDeathTestV8DcheckCanBeOverriddenTest,
    UniquePtrLoggingTestCheckEQImplTest, UniquePtrLoggingTestCompareAgainstStaticConstPointerTest,
    UniquePtrLoggingTestCompareClassTypesTest, UniquePtrLoggingTestCompareEnumTypesTest,
    UniquePtrLoggingTestCompareSignedMismatchTest, UniquePtrLoggingTestCompareWithDifferentSignednessTest,
    UniquePtrLoggingTestCompareWithReferenceTypeTest, allocator, make_unique,
};
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::string::{add_str, basic_string};
use crate::lib::vector::{VectorI32Allocator, VectorTestClass1};
use crate::src::base::logging::{
    check_eq_impl, check_gt_impl, check_le_impl, check_lt_impl, cmp_eq_impl_14, cmp_eq_impl_4, cmp_eq_impl_7,
    cmp_eq_impl_i32_2, cmp_le_impl_2, fatal, set_dcheck_function, v8_dcheck, v8_fatal,
};
use crate::src::copies::base::logging::{cmp_eq_impl_i8, cmp_gt_impl_i32_usize, cmp_lt_impl_i32_usize};
use crate::src::objects::smi::Smi;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::src::base::logging;
use crate::test_::unittests::copies::src::base::logging::{
    check_ge_impl, cmp_eq_impl_test_class1_test_class1, cmp_eq_impl_test_class1_test_class2, cmp_eq_impl_test_enum1,
    cmp_eq_impl_test_enum3, cmp_eq_impl_test_enum4, cmp_eq_impl_test_enum5, cmp_ge_impl_test_enum4,
    cmp_ge_impl_test_enum6, cmp_ge_impl_test_enum8, cmp_gt_impl_test_enum7, cmp_lt_impl_test_class2,
    cmp_lt_impl_test_enum1, cmp_lt_impl_test_enum2, cmp_lt_impl_test_enum3, cmp_lt_impl_test_enum4,
    cmp_ne_impl_test_class1, cmp_ne_impl_test_class1_vector, cmp_ne_impl_test_enum2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_mutrtcvoid,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, DeathTestVtable, ReturnSentinel, TestRole, make_death_test_matcher,
    make_death_test_matcher_string,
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
pub struct LoggingTestCheckEQImplTest {
    pub base: Test,
}

impl LoggingTestCheckEQImplTest {
    pub unsafe fn test_body(this: *mut Self) {
        let error_message = check_eq_impl::<f64, f64>(0.0, 0.0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_eq_impl::<f64, f64>(0.0, -0.0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_eq_impl::<f64, f64>(-0.0, 0.0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_eq_impl::<f64, f64>(-0.0, -0.0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        37,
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
        rt::temp!(t_4, UniquePtrLoggingTestCheckEQImplTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckEQImpl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrLoggingTestCheckEQImplTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestCheckEQImplTest>>(
                    TestFactoryImplVtable::<LoggingTestCheckEQImplTest>::new_logging_test_check_eq_impl_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTestCheckEQImplTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_TEST_CHECK_EQ_IMPL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCheckEQImplTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestCheckEQImplTest),
    pub delete: unsafe fn(*mut LoggingTestCheckEQImplTest),
    pub set_up: unsafe fn(*mut LoggingTestCheckEQImplTest),
    pub tear_down: unsafe fn(*mut LoggingTestCheckEQImplTest),
    pub test_body: unsafe fn(*mut LoggingTestCheckEQImplTest),
    pub setup: unsafe fn(*mut LoggingTestCheckEQImplTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_CHECK_EQ_IMPL_TEST_VTABLE: rt::Const<(rt::VTable<LoggingTestCheckEQImplTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingTestCheckEQImplTestVtable {
            destroy: LoggingTestCheckEQImplTest::destroy,
            delete: |p0| unsafe {
                LoggingTestCheckEQImplTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoggingTestCheckEQImplTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareSignedMismatchTest {
    pub base: Test,
}

impl LoggingTestCompareSignedMismatchTest {
    pub unsafe fn test_body(this: *mut Self) {
        let error_message = check_eq_impl::<i32, u32>(14, 14, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_eq_impl::<i32, u32>(14, 15, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if !error_message.is_null() {
            <basic_string<i8>>::destroy(error_message);
            rt::operator_delete(error_message as *mut rt::c_void);
        }
        let error_message = check_eq_impl::<i32, u32>(-1, u32::MAX, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if !error_message.is_null() {
            <basic_string<i8>>::destroy(error_message);
            rt::operator_delete(error_message as *mut rt::c_void);
        }
        let error_message = check_lt_impl::<i32>(-1, 0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_lt_impl::<i32>(-1, u32::MAX, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_le_impl::<i32, u32>(-1, 0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_le_impl::<i32, u32>(55, 55, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_lt_impl::<i32>(55, 0x7FFFFF00, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_le_impl::<i32, u32>(55, 0x7FFFFF00, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_ge_impl(0x7FFFFF00, 55, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_gt_impl::<u32>(0x7FFFFF00, 55, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_gt_impl::<u32>(u32::MAX, -1, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_ge_impl(0, -1, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_lt_impl::<i8>(-1, 0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_gt_impl::<usize>(0x7F01010101010101, 0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let error_message = check_le_impl::<isize, u8>(-71775015237779199, 13, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOGGING_TEST_COMPARE_SIGNED_MISMATCH_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_signed_mismatch_test_test_info() {
    *LOGGING_TEST_COMPARE_SIGNED_MISMATCH_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestCompareSignedMismatchTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareSignedMismatch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    40,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                40,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                40,
            ),
            UniquePtrLoggingTestCompareSignedMismatchTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestCompareSignedMismatchTest>>(TestFactoryImplVtable::<LoggingTestCompareSignedMismatchTest>::new_logging_test_compare_signed_mismatch_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTestCompareSignedMismatchTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_TEST_COMPARE_SIGNED_MISMATCH_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareSignedMismatchTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestCompareSignedMismatchTest),
    pub delete: unsafe fn(*mut LoggingTestCompareSignedMismatchTest),
    pub set_up: unsafe fn(*mut LoggingTestCompareSignedMismatchTest),
    pub tear_down: unsafe fn(*mut LoggingTestCompareSignedMismatchTest),
    pub test_body: unsafe fn(*mut LoggingTestCompareSignedMismatchTest),
    pub setup: unsafe fn(*mut LoggingTestCompareSignedMismatchTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_COMPARE_SIGNED_MISMATCH_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingTestCompareSignedMismatchTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTestCompareSignedMismatchTestVtable {
        destroy: LoggingTestCompareSignedMismatchTest::destroy,
        delete: |p0| unsafe {
            LoggingTestCompareSignedMismatchTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingTestCompareSignedMismatchTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareAgainstStaticConstPointerTest {
    pub base: Test,
}

impl LoggingTestCompareAgainstStaticConstPointerTest {
    pub unsafe fn test_body(this: *mut Self) {
        // These used to produce link errors before http://crrev.com/2524093002.
        let error_message = logging::check_eq_impl(Smi::zero(), Smi::from_int(17), rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        if !error_message.is_null() {
            <basic_string<i8>>::destroy(error_message);
            rt::operator_delete(error_message as *mut rt::c_void);
        }
        let error_message = check_gt_impl::<i32>(0, Smi::MIN_VALUE, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_mutrtcvoid::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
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
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOGGING_TEST_COMPARE_AGAINST_STATIC_CONST_POINTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_against_static_const_pointer_test_test_info() {
    *LOGGING_TEST_COMPARE_AGAINST_STATIC_CONST_POINTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestCompareAgainstStaticConstPointerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareAgainstStaticConstPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    64,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                64,
            ),
            UniquePtrLoggingTestCompareAgainstStaticConstPointerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestCompareAgainstStaticConstPointerTest>>(TestFactoryImplVtable::<LoggingTestCompareAgainstStaticConstPointerTest>::new_logging_test_compare_against_static_const_pointer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTestCompareAgainstStaticConstPointerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LOGGING_TEST_COMPARE_AGAINST_STATIC_CONST_POINTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareAgainstStaticConstPointerTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestCompareAgainstStaticConstPointerTest),
    pub delete: unsafe fn(*mut LoggingTestCompareAgainstStaticConstPointerTest),
    pub set_up: unsafe fn(*mut LoggingTestCompareAgainstStaticConstPointerTest),
    pub tear_down: unsafe fn(*mut LoggingTestCompareAgainstStaticConstPointerTest),
    pub test_body: unsafe fn(*mut LoggingTestCompareAgainstStaticConstPointerTest),
    pub setup: unsafe fn(*mut LoggingTestCompareAgainstStaticConstPointerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_COMPARE_AGAINST_STATIC_CONST_POINTER_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingTestCompareAgainstStaticConstPointerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTestCompareAgainstStaticConstPointerTestVtable {
        destroy: LoggingTestCompareAgainstStaticConstPointerTest::destroy,
        delete: |p0| unsafe {
            LoggingTestCompareAgainstStaticConstPointerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingTestCompareAgainstStaticConstPointerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn sanitize_regexp(ret: *mut basic_string<i8>, msg: *mut basic_string<i8>) {
    let mut last_pos: usize = 0;
    loop {
        let pos = <basic_string<i8>>::find_first_of(msg, c"(){}+*".as_ptr(), last_pos);
        if pos == usize::MAX {
            break;
        }
        <basic_string<i8>>::insert_s(msg, pos, c"\\".as_ptr());
        last_pos = pos.wrapping_add(2);
    }
    <basic_string<i8>>::construct_move(ret, msg);
}

pub unsafe fn failure_message(ret: *mut basic_string<i8>, msg: *mut basic_string<i8>) {
    {
        rt::temp!(t, basic_string<i8>);
        add_str(t.p(), c"# ".as_ptr(), msg);
        sanitize_regexp(ret, t.live());
    }
}

pub unsafe fn failure_message_str(ret: *mut basic_string<i8>, msg: *const i8, lhs: *const i8, rhs: *const i8) {
    {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(t.p(), msg, rt::zeroed!(allocator<i8>));
        failure_message(ret, t.live());
    }
}

pub unsafe fn long_failure_message(ret: *mut basic_string<i8>, msg: *const i8, lhs: *const i8, rhs: *const i8) {
    failure_message_str(ret, msg, lhs, rhs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareWithDifferentSignednessTest {
    pub base: Test,
}

impl LoggingTestCompareWithDifferentSignednessTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut i32_: i32 = 10;
        let u32_: u32 = 20;
        let i64_: isize = 30;
        let mut u64_: usize = 40;
        // All these checks should compile (!) and succeed.
        let _cmp = cmp_eq_impl_i32_2(i32_.wrapping_add(10), u32_);
        rt::check!(_cmp, v8_fatal, c"i32 + 10 == u32");
        let _cmp = cmp_lt_impl_i32_usize(i32_, u64_);
        rt::check!(_cmp, v8_fatal, c"i32 < u64");
        let _cmp = cmp_le_impl_2::<u32, isize>(u32_, i64_);
        rt::check!(_cmp, v8_fatal, c"u32 <= i64");
        rt::check!(i32_ == 0 || i64_ != 0, v8_fatal, c"i32 implies i64");
        rt::check!(u32_ == 0 || i64_ != 0, v8_fatal, c"u32 implies i64");
        rt::check!(!(u32_ == 0) || i64_ == 0, v8_fatal, c"!u32 implies !i64");
        // Check that the values are output correctly on error.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(i32)>::type, typename ::v8::base::pass_value_or_ref<decltype(u64)>::type>((i32), (u64)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"i32\" \" \" \">\" \" \" \"u64\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: i32 > u64".as_ptr(), c"10".as_ptr(), c"40".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 136, &raw mut gtest_dt)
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
                                LoggingTestCompareWithDifferentSignednessTestTestBodyClosure::call(
                                    &LoggingTestCompareWithDifferentSignednessTestTestBodyClosure {
                                        i32_: &raw mut i32_,
                                        u64_: &raw mut u64_,
                                    },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        136,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_TEST_COMPARE_WITH_DIFFERENT_SIGNEDNESS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_with_different_signedness_test_test_info() {
    *LOGGING_TEST_COMPARE_WITH_DIFFERENT_SIGNEDNESS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestCompareWithDifferentSignednessTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareWithDifferentSignedness".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    119,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                119,
            ),
            UniquePtrLoggingTestCompareWithDifferentSignednessTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestCompareWithDifferentSignednessTest>>(TestFactoryImplVtable::<LoggingTestCompareWithDifferentSignednessTest>::new_logging_test_compare_with_different_signedness_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareWithDifferentSignednessTestTestBodyClosure {
    pub i32_: *mut i32,
    pub u64_: *mut usize,
}

impl LoggingTestCompareWithDifferentSignednessTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_gt_impl_i32_usize(*(*this).i32_, *(*this).u64_);
        rt::check!(_cmp, v8_fatal, c"i32 > u64");
    }
}

impl LoggingTestCompareWithDifferentSignednessTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LOGGING_TEST_COMPARE_WITH_DIFFERENT_SIGNEDNESS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareWithDifferentSignednessTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestCompareWithDifferentSignednessTest),
    pub delete: unsafe fn(*mut LoggingTestCompareWithDifferentSignednessTest),
    pub set_up: unsafe fn(*mut LoggingTestCompareWithDifferentSignednessTest),
    pub tear_down: unsafe fn(*mut LoggingTestCompareWithDifferentSignednessTest),
    pub test_body: unsafe fn(*mut LoggingTestCompareWithDifferentSignednessTest),
    pub setup: unsafe fn(*mut LoggingTestCompareWithDifferentSignednessTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_COMPARE_WITH_DIFFERENT_SIGNEDNESS_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingTestCompareWithDifferentSignednessTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTestCompareWithDifferentSignednessTestVtable {
        destroy: LoggingTestCompareWithDifferentSignednessTest::destroy,
        delete: |p0| unsafe {
            LoggingTestCompareWithDifferentSignednessTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingTestCompareWithDifferentSignednessTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareWithReferenceTypeTest {
    pub base: Test,
}

impl LoggingTestCompareWithReferenceTypeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut i32_: i32 = 10;
        let u32_: u32 = 20;
        let i64_: isize = 30;
        let mut u64_: usize = 40;
        // All these checks should compile (!) and succeed.
        let _cmp = cmp_eq_impl_i32_2(i32_.wrapping_add(10), u32_);
        rt::check!(_cmp, v8_fatal, c"i32 + 10 == *&u32");
        let _cmp = cmp_lt_impl_i32_usize(i32_, u64_);
        rt::check!(_cmp, v8_fatal, c"*&i32 < u64");
        rt::check!(i32_ == 0 || i64_ != 0, v8_fatal, c"*&i32 implies i64");
        rt::check!(i32_ == 0 || u64_ != 0, v8_fatal, c"*&i32 implies u64");
        // Check that the values are output correctly on error.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(*&i32)>::type, typename ::v8::base::pass_value_or_ref<decltype(u64)>::type>((*&i32), (u64)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"*&i32\" \" \" \">\" \" \" \"u64\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: *&i32 > u64".as_ptr(), c"10".as_ptr(), c"40".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 154, &raw mut gtest_dt)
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
                                LoggingTestCompareWithReferenceTypeTestTestBodyClosure::call(
                                    &LoggingTestCompareWithReferenceTypeTestTestBodyClosure {
                                        i32_: &raw mut i32_,
                                        u64_: &raw mut u64_,
                                    },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        154,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_TEST_COMPARE_WITH_REFERENCE_TYPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_with_reference_type_test_test_info() {
    *LOGGING_TEST_COMPARE_WITH_REFERENCE_TYPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestCompareWithReferenceTypeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareWithReferenceType".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    139,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                139,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                139,
            ),
            UniquePtrLoggingTestCompareWithReferenceTypeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestCompareWithReferenceTypeTest>>(TestFactoryImplVtable::<LoggingTestCompareWithReferenceTypeTest>::new_logging_test_compare_with_reference_type_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareWithReferenceTypeTestTestBodyClosure {
    pub i32_: *mut i32,
    pub u64_: *mut usize,
}

impl LoggingTestCompareWithReferenceTypeTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_gt_impl_i32_usize(*(*this).i32_, *(*this).u64_);
        rt::check!(_cmp, v8_fatal, c"*&i32 > u64");
    }
}

impl LoggingTestCompareWithReferenceTypeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LOGGING_TEST_COMPARE_WITH_REFERENCE_TYPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareWithReferenceTypeTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestCompareWithReferenceTypeTest),
    pub delete: unsafe fn(*mut LoggingTestCompareWithReferenceTypeTest),
    pub set_up: unsafe fn(*mut LoggingTestCompareWithReferenceTypeTest),
    pub tear_down: unsafe fn(*mut LoggingTestCompareWithReferenceTypeTest),
    pub test_body: unsafe fn(*mut LoggingTestCompareWithReferenceTypeTest),
    pub setup: unsafe fn(*mut LoggingTestCompareWithReferenceTypeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_COMPARE_WITH_REFERENCE_TYPE_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingTestCompareWithReferenceTypeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTestCompareWithReferenceTypeTestVtable {
        destroy: LoggingTestCompareWithReferenceTypeTest::destroy,
        delete: |p0| unsafe {
            LoggingTestCompareWithReferenceTypeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingTestCompareWithReferenceTypeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestEnum1 {
    ONE,
    TWO,
}

pub type TestEnum2 = u16;
pub const FOO: TestEnum2 = 14;
pub const BAR: TestEnum2 = 5;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestEnum3 {
    A,
    B,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestEnum4 {
    FIRST,
    SECOND,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareEnumTypesTest {
    pub base: Test,
}

impl LoggingTestCompareEnumTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        // All these checks should compile (!) and succeed.
        let _cmp = cmp_eq_impl_test_enum1(TestEnum1::ONE, TestEnum1::ONE);
        rt::check!(_cmp, v8_fatal, c"ONE == ONE");
        let _cmp = cmp_lt_impl_test_enum1(TestEnum1::ONE, TestEnum1::TWO);
        rt::check!(_cmp, v8_fatal, c"ONE < TWO");
        let _cmp = cmp_eq_impl_14::<TestEnum2, i32>(BAR, 5);
        rt::check!(_cmp, v8_fatal, c"BAR == 5");
        let _cmp = cmp_lt_impl_test_enum2(BAR, FOO);
        rt::check!(_cmp, v8_fatal, c"BAR < FOO");
        let _cmp = cmp_eq_impl_test_enum3(TestEnum3::A, TestEnum3::A);
        rt::check!(_cmp, v8_fatal, c"TestEnum3::A == TestEnum3::A");
        let _cmp = cmp_lt_impl_test_enum3(TestEnum3::A, TestEnum3::B);
        rt::check!(_cmp, v8_fatal, c"TestEnum3::A < TestEnum3::B");
        let _cmp = cmp_eq_impl_test_enum4(TestEnum4::FIRST, TestEnum4::FIRST);
        rt::check!(_cmp, v8_fatal, c"TestEnum4::FIRST == TestEnum4::FIRST");
        let _cmp = cmp_lt_impl_test_enum4(TestEnum4::FIRST, TestEnum4::SECOND);
        rt::check!(_cmp, v8_fatal, c"TestEnum4::FIRST < TestEnum4::SECOND");
    }
}

pub static LOGGING_TEST_COMPARE_ENUM_TYPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_enum_types_test_test_info() {
    *LOGGING_TEST_COMPARE_ENUM_TYPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestCompareEnumTypesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareEnumTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    162,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                162,
            ),
            UniquePtrLoggingTestCompareEnumTypesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestCompareEnumTypesTest>>(
                    TestFactoryImplVtable::<LoggingTestCompareEnumTypesTest>::new_logging_test_compare_enum_types_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTestCompareEnumTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_TEST_COMPARE_ENUM_TYPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareEnumTypesTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestCompareEnumTypesTest),
    pub delete: unsafe fn(*mut LoggingTestCompareEnumTypesTest),
    pub set_up: unsafe fn(*mut LoggingTestCompareEnumTypesTest),
    pub tear_down: unsafe fn(*mut LoggingTestCompareEnumTypesTest),
    pub test_body: unsafe fn(*mut LoggingTestCompareEnumTypesTest),
    pub setup: unsafe fn(*mut LoggingTestCompareEnumTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_COMPARE_ENUM_TYPES_TEST_VTABLE: rt::Const<
    (rt::VTable<LoggingTestCompareEnumTypesTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTestCompareEnumTypesTestVtable {
        destroy: LoggingTestCompareEnumTypesTest::destroy,
        delete: |p0| unsafe {
            LoggingTestCompareEnumTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingTestCompareEnumTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestClass1 {
    pub _empty: u8,
}

impl TestClass1 {
    #[inline]
    pub unsafe fn eq(self, p1: Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestClass2 {
    pub val: i32,
}

impl TestClass2 {
    #[inline]
    pub unsafe fn new(val: i32) -> Self { Self { val } }

    #[inline]
    pub unsafe fn lt(self, other: Self) -> bool { self.val < other.val }

    #[inline]
    pub unsafe fn eq(self, p1: TestClass1) -> bool { false }

    #[inline]
    pub unsafe fn val(self) -> i32 { self.val }
}

pub unsafe fn print_test_class2(str_: *mut basic_ostream, val: *const TestClass2) -> *mut basic_ostream {
    print_str(basic_ostream::shl_i32(print_str(str_, c"TestClass2(".as_ptr()), (*val).val()), c")".as_ptr())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareClassTypesTest {
    pub base: Test,
}

impl LoggingTestCompareClassTypesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // All these checks should compile (!) and succeed.
        let _cmp = cmp_eq_impl_test_class1_test_class1(TestClass1 { _empty: 0 }, TestClass1 { _empty: 0 });
        rt::check!(_cmp, v8_fatal, c"TestClass1{} == TestClass1{}");
        let _cmp = cmp_lt_impl_test_class2(TestClass2::new(2), TestClass2::new(7));
        rt::check!(_cmp, v8_fatal, c"TestClass2{2} < TestClass2{7}");
        // Check that the values are output correctly on error.
        // TestClass1 is unprintable, so no values are output.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type>((TestClass1{}), (TestClass1{})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass1{}\" \" \" \"!=\" \" \" \"TestClass1{}\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_3.p(), {
                            failure_message(t_2.p(), {
                                <basic_string<i8>>::construct_with_s(t.p(), c"Check failed: TestClass1{} != TestClass1{}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t.live()
                            });
                            t_2.live()
                        });
                        t_3.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 201, &raw mut gtest_dt)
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
                                LoggingTestCompareClassTypesTestTestBodyClosure::call(
                                    &LoggingTestCompareClassTypesTestTestBodyClosure { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        201,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        // TestClass2 is printable.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpLTImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass2{4})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass2{3})>::type>((TestClass2{4}), (TestClass2{3})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass2{4}\" \" \" \"<\" \" \" \"TestClass2{3}\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TestClass2{4} < TestClass2{3}".as_ptr(), c"TestClass2(4)".as_ptr(), c"TestClass2(3)".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 206, &raw mut gtest_dt)
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingTestCompareClassTypesTestTestBodyClosure_2::call(
                                    &LoggingTestCompareClassTypesTestTestBodyClosure_2 { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        206,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        // Printable vs unprintable.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass2{0})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type>((TestClass2{0}), (TestClass1{})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass2{0}\" \" \" \"==\" \" \" \"TestClass1{}\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TestClass2{0} == TestClass1{}".as_ptr(), c"TestClass2(0)".as_ptr(), c"<unprintable>".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 211, &raw mut gtest_dt)
                } {
                    jump = 3;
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
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingTestCompareClassTypesTestTestBodyClosure_3::call(
                                    &LoggingTestCompareClassTypesTestTestBodyClosure_3 { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        211,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_TEST_COMPARE_CLASS_TYPES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_class_types_test_test_info() {
    *LOGGING_TEST_COMPARE_CLASS_TYPES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingTestCompareClassTypesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CompareClassTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    192,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                192,
            ),
            UniquePtrLoggingTestCompareClassTypesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingTestCompareClassTypesTest>>(TestFactoryImplVtable::<LoggingTestCompareClassTypesTest>::new_logging_test_compare_class_types_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareClassTypesTestTestBodyClosure {
    pub _empty: u8,
}

impl LoggingTestCompareClassTypesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_ne_impl_test_class1(TestClass1 { _empty: 0 }, TestClass1 { _empty: 0 });
        rt::check!(_cmp, v8_fatal, c"TestClass1{} != TestClass1{}");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareClassTypesTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl LoggingTestCompareClassTypesTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_lt_impl_test_class2(TestClass2::new(4), TestClass2::new(3));
        rt::check!(_cmp, v8_fatal, c"TestClass2{4} < TestClass2{3}");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareClassTypesTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl LoggingTestCompareClassTypesTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_test_class1_test_class2(TestClass2::new(0), TestClass1 { _empty: 0 });
        rt::check!(_cmp, v8_fatal, c"TestClass2{0} == TestClass1{}");
    }
}

impl LoggingTestCompareClassTypesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_TEST_COMPARE_CLASS_TYPES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareClassTypesTestVtable {
    pub destroy: unsafe fn(*mut LoggingTestCompareClassTypesTest),
    pub delete: unsafe fn(*mut LoggingTestCompareClassTypesTest),
    pub set_up: unsafe fn(*mut LoggingTestCompareClassTypesTest),
    pub tear_down: unsafe fn(*mut LoggingTestCompareClassTypesTest),
    pub test_body: unsafe fn(*mut LoggingTestCompareClassTypesTest),
    pub setup: unsafe fn(*mut LoggingTestCompareClassTypesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_TEST_COMPARE_CLASS_TYPES_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingTestCompareClassTypesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTestCompareClassTypesTestVtable {
        destroy: LoggingTestCompareClassTypesTest::destroy,
        delete: |p0| unsafe {
            LoggingTestCompareClassTypesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingTestCompareClassTypesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumValuesTest {
    pub base: Test,
}

impl LoggingDeathTestOutputEnumValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(ONE)>::type, typename ::v8::base::pass_value_or_ref<decltype(TWO)>::type>((ONE), (TWO)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"ONE\" \" \" \"==\" \" \" \"TWO\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: ONE == TWO".as_ptr(), c"0".as_ptr(), c"1".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 217, &raw mut gtest_dt)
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
                                LoggingDeathTestOutputEnumValuesTestTestBodyClosure::call(
                                    &LoggingDeathTestOutputEnumValuesTestTestBodyClosure { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        217,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(BAR)>::type, typename ::v8::base::pass_value_or_ref<decltype(2 + 3)>::type>((BAR), (2 + 3)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"BAR\" \" \" \"!=\" \" \" \"2 + 3\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: BAR != 2 + 3".as_ptr(), c"5".as_ptr(), c"5".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 220, &raw mut gtest_dt)
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingDeathTestOutputEnumValuesTestTestBodyClosure_2::call(
                                    &LoggingDeathTestOutputEnumValuesTestTestBodyClosure_2 { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        220,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum3::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum3::B)>::type>((TestEnum3::A), (TestEnum3::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum3::A\" \" \" \"==\" \" \" \"TestEnum3::B\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TestEnum3::A == TestEnum3::B".as_ptr(), c"0".as_ptr(), c"1".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 223, &raw mut gtest_dt)
                } {
                    jump = 3;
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
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingDeathTestOutputEnumValuesTestTestBodyClosure_3::call(
                                    &LoggingDeathTestOutputEnumValuesTestTestBodyClosure_3 { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        223,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum4::FIRST)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum4::SECOND)>::type>((TestEnum4::FIRST), (TestEnum4::SECOND)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum4::FIRST\" \" \" \">=\" \" \" \"TestEnum4::SECOND\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TestEnum4::FIRST >= TestEnum4::SECOND".as_ptr(), c"0".as_ptr(), c"1".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 227, &raw mut gtest_dt)
                } {
                    jump = 4;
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
                                jump = 4;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingDeathTestOutputEnumValuesTestTestBodyClosure_4::call(
                                    &LoggingDeathTestOutputEnumValuesTestTestBodyClosure_4 { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        227,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_OUTPUT_ENUM_VALUES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_output_enum_values_test_test_info() {
    *LOGGING_DEATH_TEST_OUTPUT_ENUM_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestOutputEnumValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OutputEnumValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    214,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                214,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                214,
            ),
            UniquePtrLoggingDeathTestOutputEnumValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestOutputEnumValuesTest>>(TestFactoryImplVtable::<LoggingDeathTestOutputEnumValuesTest>::new_logging_death_test_output_enum_values_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumValuesTestTestBodyClosure {
    pub _empty: u8,
}

impl LoggingDeathTestOutputEnumValuesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_test_enum1(TestEnum1::ONE, TestEnum1::TWO);
        rt::check!(_cmp, v8_fatal, c"ONE == TWO");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumValuesTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl LoggingDeathTestOutputEnumValuesTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_ne_impl_test_enum2(BAR, 2 + 3);
        rt::check!(_cmp, v8_fatal, c"BAR != 2 + 3");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumValuesTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl LoggingDeathTestOutputEnumValuesTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_test_enum3(TestEnum3::A, TestEnum3::B);
        rt::check!(_cmp, v8_fatal, c"TestEnum3::A == TestEnum3::B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumValuesTestTestBodyClosure_4 {
    pub _empty: u8,
}

impl LoggingDeathTestOutputEnumValuesTestTestBodyClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_ge_impl_test_enum4(TestEnum4::FIRST, TestEnum4::SECOND);
        rt::check!(_cmp, v8_fatal, c"TestEnum4::FIRST >= TestEnum4::SECOND");
    }
}

impl LoggingDeathTestOutputEnumValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_DEATH_TEST_OUTPUT_ENUM_VALUES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumValuesTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestOutputEnumValuesTest),
    pub delete: unsafe fn(*mut LoggingDeathTestOutputEnumValuesTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestOutputEnumValuesTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestOutputEnumValuesTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestOutputEnumValuesTest),
    pub setup: unsafe fn(*mut LoggingDeathTestOutputEnumValuesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_OUTPUT_ENUM_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTestOutputEnumValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTestOutputEnumValuesTestVtable {
        destroy: LoggingDeathTestOutputEnumValuesTest::destroy,
        delete: |p0| unsafe {
            LoggingDeathTestOutputEnumValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingDeathTestOutputEnumValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestEnum5 {
    TEST_A,
    TEST_B,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestEnum6 {
    TEST_C,
    TEST_D,
}

pub unsafe fn print_test_enum5(str_: *mut basic_ostream, val: TestEnum5) -> *mut basic_ostream {
    print_str(
        str_,
        if matches!(val, TestEnum5::TEST_A) { rt::literal(b"A\0") } else { rt::literal(b"B\0") } as *const i8,
    )
}

pub unsafe fn print_test_enum6(str_: *mut basic_ostream, val: TestEnum6) {
    print_str(
        str_,
        if matches!(val, TestEnum6::TEST_C) { rt::literal(b"C\0") } else { rt::literal(b"D\0") } as *const i8,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumWithOutputOperatorTest {
    pub base: Test,
}

impl LoggingDeathTestOutputEnumWithOutputOperatorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TEST_A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TEST_B)>::type>((TEST_A), (TEST_B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TEST_A\" \" \" \"==\" \" \" \"TEST_B\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TEST_A == TEST_B".as_ptr(), c"A (0)".as_ptr(), c"B (1)".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 242, &raw mut gtest_dt)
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
                                LoggingDeathTestOutputEnumWithOutputOperatorTestTestBodyClosure::call(
                                    &LoggingDeathTestOutputEnumWithOutputOperatorTestTestBodyClosure { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        242,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum6::TEST_C)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum6::TEST_D)>::type>((TestEnum6::TEST_C), (TestEnum6::TEST_D)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum6::TEST_C\" \" \" \">=\" \" \" \"TestEnum6::TEST_D\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TestEnum6::TEST_C >= TestEnum6::TEST_D".as_ptr(), c"C (0)".as_ptr(), c"D (1)".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 246, &raw mut gtest_dt)
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingDeathTestOutputEnumWithOutputOperatorTestTestBodyClosure_2::call(
                                    &LoggingDeathTestOutputEnumWithOutputOperatorTestTestBodyClosure_2 { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        246,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_OUTPUT_ENUM_WITH_OUTPUT_OPERATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_logging_death_test_output_enum_with_output_operator_test_test_info() {
    *LOGGING_DEATH_TEST_OUTPUT_ENUM_WITH_OUTPUT_OPERATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestOutputEnumWithOutputOperatorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OutputEnumWithOutputOperator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    239,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                239,
            ),
            UniquePtrLoggingDeathTestOutputEnumWithOutputOperatorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestOutputEnumWithOutputOperatorTest>>(TestFactoryImplVtable::<LoggingDeathTestOutputEnumWithOutputOperatorTest>::new_logging_death_test_output_enum_with_output_operator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumWithOutputOperatorTestTestBodyClosure {
    pub _empty: u8,
}

impl LoggingDeathTestOutputEnumWithOutputOperatorTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_test_enum5(TestEnum5::TEST_A, TestEnum5::TEST_B);
        rt::check!(_cmp, v8_fatal, c"TEST_A == TEST_B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumWithOutputOperatorTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl LoggingDeathTestOutputEnumWithOutputOperatorTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_ge_impl_test_enum6(TestEnum6::TEST_C, TestEnum6::TEST_D);
        rt::check!(_cmp, v8_fatal, c"TestEnum6::TEST_C >= TestEnum6::TEST_D");
    }
}

impl LoggingDeathTestOutputEnumWithOutputOperatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LOGGING_DEATH_TEST_OUTPUT_ENUM_WITH_OUTPUT_OPERATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumWithOutputOperatorTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestOutputEnumWithOutputOperatorTest),
    pub delete: unsafe fn(*mut LoggingDeathTestOutputEnumWithOutputOperatorTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestOutputEnumWithOutputOperatorTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestOutputEnumWithOutputOperatorTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestOutputEnumWithOutputOperatorTest),
    pub setup: unsafe fn(*mut LoggingDeathTestOutputEnumWithOutputOperatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_OUTPUT_ENUM_WITH_OUTPUT_OPERATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTestOutputEnumWithOutputOperatorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTestOutputEnumWithOutputOperatorTestVtable {
        destroy: LoggingDeathTestOutputEnumWithOutputOperatorTest::destroy,
        delete: |p0| unsafe {
            LoggingDeathTestOutputEnumWithOutputOperatorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingDeathTestOutputEnumWithOutputOperatorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub type TestEnum7 = u8;
pub const A: TestEnum7 = 2;
pub const B: TestEnum7 = 7;

#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TestEnum8 {
    A,
    B,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputSingleCharEnumTest {
    pub base: Test,
}

impl LoggingDeathTestOutputSingleCharEnumTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::B)>::type>((TestEnum7::A), (TestEnum7::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum7::A\" \" \" \"==\" \" \" \"TestEnum7::B\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TestEnum7::A == TestEnum7::B".as_ptr(), c"2".as_ptr(), c"7".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 255, &raw mut gtest_dt)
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
                                LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure::call(
                                    &LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        255,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::B)>::type>((TestEnum7::A), (TestEnum7::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum7::A\" \" \" \">\" \" \" \"TestEnum7::B\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TestEnum7::A > TestEnum7::B".as_ptr(), c"2".as_ptr(), c"7".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 258, &raw mut gtest_dt)
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure_2::call(
                                    &LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure_2 { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        258,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum8::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum8::B)>::type>((TestEnum8::A), (TestEnum8::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum8::A\" \" \" \">=\" \" \" \"TestEnum8::B\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: TestEnum8::A >= TestEnum8::B".as_ptr(), c"0".as_ptr(), c"1".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 261, &raw mut gtest_dt)
                } {
                    jump = 3;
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
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure_3::call(
                                    &LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure_3 { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        261,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_OUTPUT_SINGLE_CHAR_ENUM_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_output_single_char_enum_test_test_info() {
    *LOGGING_DEATH_TEST_OUTPUT_SINGLE_CHAR_ENUM_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestOutputSingleCharEnumTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OutputSingleCharEnum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    252,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                252,
            ),
            UniquePtrLoggingDeathTestOutputSingleCharEnumTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestOutputSingleCharEnumTest>>(TestFactoryImplVtable::<LoggingDeathTestOutputSingleCharEnumTest>::new_logging_death_test_output_single_char_enum_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure {
    pub _empty: u8,
}

impl LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_4(A, B);
        rt::check!(_cmp, v8_fatal, c"TestEnum7::A == TestEnum7::B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure_2 {
    pub _empty: u8,
}

impl LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_gt_impl_test_enum7(A, B);
        rt::check!(_cmp, v8_fatal, c"TestEnum7::A > TestEnum7::B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure_3 {
    pub _empty: u8,
}

impl LoggingDeathTestOutputSingleCharEnumTestTestBodyClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_ge_impl_test_enum8(TestEnum8::A, TestEnum8::B);
        rt::check!(_cmp, v8_fatal, c"TestEnum8::A >= TestEnum8::B");
    }
}

impl LoggingDeathTestOutputSingleCharEnumTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LOGGING_DEATH_TEST_OUTPUT_SINGLE_CHAR_ENUM_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputSingleCharEnumTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestOutputSingleCharEnumTest),
    pub delete: unsafe fn(*mut LoggingDeathTestOutputSingleCharEnumTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestOutputSingleCharEnumTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestOutputSingleCharEnumTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestOutputSingleCharEnumTest),
    pub setup: unsafe fn(*mut LoggingDeathTestOutputSingleCharEnumTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_OUTPUT_SINGLE_CHAR_ENUM_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTestOutputSingleCharEnumTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTestOutputSingleCharEnumTestVtable {
        destroy: LoggingDeathTestOutputSingleCharEnumTest::destroy,
        delete: |p0| unsafe {
            LoggingDeathTestOutputSingleCharEnumTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingDeathTestOutputSingleCharEnumTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputLongValuesTest {
    pub base: Test,
}

impl LoggingDeathTestOutputLongValuesTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        let max_inline_length: usize = 50; // see logging.h
        rt::object!(basic_string<i8>, str1 = <basic_string<i8>>::construct());
        while <basic_string<i8>>::length(str1) < max_inline_length {
            <basic_string<i8>>::push_back(str1, (b'a' as usize + <basic_string<i8>>::length(str1) % 26) as i8);
        }
        rt::object!(
            basic_string<i8>,
            str2 = <basic_string<i8>>::construct_with_s(c"abc".as_ptr(), rt::zeroed!(allocator<i8>))
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(str1)>::type, typename ::v8::base::pass_value_or_ref<decltype(str2)>::type>((str1), (str2)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"str1\" \" \" \"==\" \" \" \"str2\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: str1 == str2".as_ptr(), c"abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwx".as_ptr(), c"abc".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 275, &raw mut gtest_dt)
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
                                LoggingDeathTestOutputLongValuesTestTestBodyClosure::call(
                                    &LoggingDeathTestOutputLongValuesTestTestBodyClosure { str1, str2 },
                                );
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
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        275,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
            break;
        }
        <basic_string<i8>>::push_back(str1, b'X' as i8);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(str1)>::type, typename ::v8::base::pass_value_or_ref<decltype(str2)>::type>((str1), (str2)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"str1\" \" \" \"==\" \" \" \"str2\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            long_failure_message(t.p(), c"Check failed: str1 == str2".as_ptr(), c"abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxX".as_ptr(), c"abc".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 281, &raw mut gtest_dt)
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                LoggingDeathTestOutputLongValuesTestTestBodyClosure_2::call(
                                    &LoggingDeathTestOutputLongValuesTestTestBodyClosure_2 { str1, str2 },
                                );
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
                    let a_2 = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        281,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a_2);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_OUTPUT_LONG_VALUES_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_output_long_values_test_test_info() {
    *LOGGING_DEATH_TEST_OUTPUT_LONG_VALUES_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestOutputLongValuesTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"OutputLongValues".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    264,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                264,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                264,
            ),
            UniquePtrLoggingDeathTestOutputLongValuesTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestOutputLongValuesTest>>(TestFactoryImplVtable::<LoggingDeathTestOutputLongValuesTest>::new_logging_death_test_output_long_values_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputLongValuesTestTestBodyClosure {
    pub str1: *mut basic_string<i8>,
    pub str2: *mut basic_string<i8>,
}

impl LoggingDeathTestOutputLongValuesTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_string_2((*this).str1, (*this).str2);
        rt::check!(_cmp, v8_fatal, c"str1 == str2");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputLongValuesTestTestBodyClosure_2 {
    pub str1: *mut basic_string<i8>,
    pub str2: *mut basic_string<i8>,
}

impl LoggingDeathTestOutputLongValuesTestTestBodyClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_string_2((*this).str1, (*this).str2);
        rt::check!(_cmp, v8_fatal, c"str1 == str2");
    }
}

impl LoggingDeathTestOutputLongValuesTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_DEATH_TEST_OUTPUT_LONG_VALUES_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputLongValuesTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestOutputLongValuesTest),
    pub delete: unsafe fn(*mut LoggingDeathTestOutputLongValuesTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestOutputLongValuesTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestOutputLongValuesTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestOutputLongValuesTest),
    pub setup: unsafe fn(*mut LoggingDeathTestOutputLongValuesTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_OUTPUT_LONG_VALUES_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTestOutputLongValuesTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTestOutputLongValuesTestVtable {
        destroy: LoggingDeathTestOutputLongValuesTest::destroy,
        delete: |p0| unsafe {
            LoggingDeathTestOutputLongValuesTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingDeathTestOutputLongValuesTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestFatalKillsTest {
    pub base: Test,
}

impl LoggingDeathTestFatalKillsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, MatcherString);
                    !DeathTest::create(
                        c"V8_Fatal(\"Dread pirate\")".as_ptr(),
                        {
                            make_death_test_matcher_string(t_3.p(), {
                                failure_message(t_2.p(), {
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"Dread pirate".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                });
                                t_2.live()
                            });
                            t_3.live()
                        },
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        286,
                        &raw mut gtest_dt,
                    )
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
                                fatal!(c"Dread pirate");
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        286,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_FATAL_KILLS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_fatal_kills_test_test_info() {
    *LOGGING_DEATH_TEST_FATAL_KILLS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestFatalKillsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"FatalKills".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    284,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                284,
            ),
            UniquePtrLoggingDeathTestFatalKillsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestFatalKillsTest>>(
                    TestFactoryImplVtable::<LoggingDeathTestFatalKillsTest>::new_logging_death_test_fatal_kills_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTestFatalKillsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_DEATH_TEST_FATAL_KILLS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestFatalKillsTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestFatalKillsTest),
    pub delete: unsafe fn(*mut LoggingDeathTestFatalKillsTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestFatalKillsTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestFatalKillsTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestFatalKillsTest),
    pub setup: unsafe fn(*mut LoggingDeathTestFatalKillsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_FATAL_KILLS_TEST_VTABLE: rt::Const<(rt::VTable<LoggingDeathTestFatalKillsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingDeathTestFatalKillsTestVtable {
            destroy: LoggingDeathTestFatalKillsTest::destroy,
            delete: |p0| unsafe {
                LoggingDeathTestFatalKillsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoggingDeathTestFatalKillsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestDcheckIsOnlyFatalInDebugTest {
    pub base: Test,
}

impl LoggingDeathTestDcheckIsOnlyFatalInDebugTest {
    pub unsafe fn test_body(this: *mut Self) {
        // DCHECK should be non-fatal if DEBUG is undefined.
    }
}

pub static LOGGING_DEATH_TEST_DCHECK_IS_ONLY_FATAL_IN_DEBUG_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_logging_death_test_dcheck_is_only_fatal_in_debug_test_test_info() {
    *LOGGING_DEATH_TEST_DCHECK_IS_ONLY_FATAL_IN_DEBUG_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestDcheckIsOnlyFatalInDebugTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DcheckIsOnlyFatalInDebug".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                289,
            ),
            UniquePtrLoggingDeathTestDcheckIsOnlyFatalInDebugTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestDcheckIsOnlyFatalInDebugTest>>(TestFactoryImplVtable::<LoggingDeathTestDcheckIsOnlyFatalInDebugTest>::new_logging_death_test_dcheck_is_only_fatal_in_debug_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTestDcheckIsOnlyFatalInDebugTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LOGGING_DEATH_TEST_DCHECK_IS_ONLY_FATAL_IN_DEBUG_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestDcheckIsOnlyFatalInDebugTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestDcheckIsOnlyFatalInDebugTest),
    pub delete: unsafe fn(*mut LoggingDeathTestDcheckIsOnlyFatalInDebugTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestDcheckIsOnlyFatalInDebugTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestDcheckIsOnlyFatalInDebugTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestDcheckIsOnlyFatalInDebugTest),
    pub setup: unsafe fn(*mut LoggingDeathTestDcheckIsOnlyFatalInDebugTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_DCHECK_IS_ONLY_FATAL_IN_DEBUG_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTestDcheckIsOnlyFatalInDebugTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTestDcheckIsOnlyFatalInDebugTestVtable {
        destroy: LoggingDeathTestDcheckIsOnlyFatalInDebugTest::destroy,
        delete: |p0| unsafe {
            LoggingDeathTestDcheckIsOnlyFatalInDebugTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingDeathTestDcheckIsOnlyFatalInDebugTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

pub unsafe fn dcheck_override_function(p1: *const i8, p2: i32, p3: *const i8) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestV8DcheckCanBeOverriddenTest {
    pub base: Test,
}

impl LoggingDeathTestV8DcheckCanBeOverriddenTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        // Default DCHECK state should be fatal.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(
                        c"V8_Dcheck(\"Dread pirate\")".as_ptr(),
                        {
                            make_death_test_matcher(t.p(), c"Dread pirate".as_ptr());
                            t.live()
                        },
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        305,
                        &raw mut gtest_dt,
                    )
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
                                v8_dcheck(c"Dread pirate".as_ptr());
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        305,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                // This should be non-fatal.
                // Restore default behavior, and assert on lethality.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, MatcherString);
                    !DeathTest::create(c"{ v8::base::SetDcheckFunction(&DcheckOverrideFunction); V8_Dcheck(\"I'm a benign teapot.\"); v8::base::SetDcheckFunction(nullptr); V8_Dcheck(\"Dread pirate\"); }".as_ptr(), {
                        make_death_test_matcher(t.p(), c"Dread pirate".as_ptr());
                        t.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 317, &raw mut gtest_dt)
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                set_dcheck_function(Some(dcheck_override_function));
                                v8_dcheck(c"I'm a benign teapot.".as_ptr());
                                set_dcheck_function(None);
                                v8_dcheck(c"Dread pirate".as_ptr());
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        317,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_V8_DCHECK_CAN_BE_OVERRIDDEN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_v8_dcheck_can_be_overridden_test_test_info() {
    *LOGGING_DEATH_TEST_V8_DCHECK_CAN_BE_OVERRIDDEN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestV8DcheckCanBeOverriddenTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"V8_DcheckCanBeOverridden".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    302,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                302,
            ),
            UniquePtrLoggingDeathTestV8DcheckCanBeOverriddenTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestV8DcheckCanBeOverriddenTest>>(TestFactoryImplVtable::<LoggingDeathTestV8DcheckCanBeOverriddenTest>::new_logging_death_test_v8_dcheck_can_be_overridden_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTestV8DcheckCanBeOverriddenTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LOGGING_DEATH_TEST_V8_DCHECK_CAN_BE_OVERRIDDEN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestV8DcheckCanBeOverriddenTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestV8DcheckCanBeOverriddenTest),
    pub delete: unsafe fn(*mut LoggingDeathTestV8DcheckCanBeOverriddenTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestV8DcheckCanBeOverriddenTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestV8DcheckCanBeOverriddenTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestV8DcheckCanBeOverriddenTest),
    pub setup: unsafe fn(*mut LoggingDeathTestV8DcheckCanBeOverriddenTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_V8_DCHECK_CAN_BE_OVERRIDDEN_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTestV8DcheckCanBeOverriddenTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTestV8DcheckCanBeOverriddenTestVtable {
        destroy: LoggingDeathTestV8DcheckCanBeOverriddenTest::destroy,
        delete: |p0| unsafe {
            LoggingDeathTestV8DcheckCanBeOverriddenTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingDeathTestV8DcheckCanBeOverriddenTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCheckCharsTest {
    pub base: Test,
}

impl LoggingDeathTestCheckCharsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype('a')>::type, typename ::v8::base::pass_value_or_ref<decltype('b')>::type>(('a'), ('b')); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"'a'\" \" \" \"==\" \" \" \"'b'\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: 'a' == 'b'".as_ptr(), c"'97'".as_ptr(), c"'98'".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 359, &raw mut gtest_dt)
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
                                LoggingDeathTestCheckCharsTestTestBodyClosure::call(
                                    &LoggingDeathTestCheckCharsTestTestBodyClosure { _empty: 0 },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        359,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_CHECK_CHARS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_check_chars_test_test_info() {
    *LOGGING_DEATH_TEST_CHECK_CHARS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestCheckCharsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CheckChars".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    356,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                356,
            ),
            UniquePtrLoggingDeathTestCheckCharsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestCheckCharsTest>>(
                    TestFactoryImplVtable::<LoggingDeathTestCheckCharsTest>::new_logging_death_test_check_chars_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCheckCharsTestTestBodyClosure {
    pub _empty: u8,
}

impl LoggingDeathTestCheckCharsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_i8(b'a' as i8, b'b' as i8);
        rt::check!(_cmp, v8_fatal, c"'a' == 'b'");
    }
}

impl LoggingDeathTestCheckCharsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_DEATH_TEST_CHECK_CHARS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCheckCharsTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestCheckCharsTest),
    pub delete: unsafe fn(*mut LoggingDeathTestCheckCharsTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestCheckCharsTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestCheckCharsTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestCheckCharsTest),
    pub setup: unsafe fn(*mut LoggingDeathTestCheckCharsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_CHECK_CHARS_TEST_VTABLE: rt::Const<(rt::VTable<LoggingDeathTestCheckCharsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingDeathTestCheckCharsTestVtable {
            destroy: LoggingDeathTestCheckCharsTest::destroy,
            delete: |p0| unsafe {
                LoggingDeathTestCheckCharsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoggingDeathTestCheckCharsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCollectionsTest {
    pub base: Test,
}

impl LoggingDeathTestCollectionsTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(
            list_a = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                __begin: &[1i32] as *const [i32; 1] as *const i32,
                __size: 1
            })
        );
        rt::object!(
            list_b = VectorI32Allocator::construct_from_initializer_list(initializer_list::<i32> {
                __begin: &[1i32, 2] as *const [i32; 2] as *const i32,
                __size: 2
            })
        );
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(listA)>::type, typename ::v8::base::pass_value_or_ref<decltype(listB)>::type>((listA), (listB)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"listA\" \" \" \"==\" \" \" \"listB\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: listA == listB".as_ptr(), c"1 element: {1}".as_ptr(), c"2 elements: {1,2}".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 369, &raw mut gtest_dt)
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
                                LoggingDeathTestCollectionsTestTestBodyClosure::call(
                                    &LoggingDeathTestCollectionsTestTestBodyClosure { list_a, list_b },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        369,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_COLLECTIONS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_collections_test_test_info() {
    *LOGGING_DEATH_TEST_COLLECTIONS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestCollectionsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Collections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    362,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                362,
            ),
            UniquePtrLoggingDeathTestCollectionsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestCollectionsTest>>(
                    TestFactoryImplVtable::<LoggingDeathTestCollectionsTest>::new_logging_death_test_collections_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCollectionsTestTestBodyClosure {
    pub list_a: *mut VectorI32Allocator,
    pub list_b: *mut VectorI32Allocator,
}

impl LoggingDeathTestCollectionsTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_eq_impl_7::<*const VectorI32Allocator, i32, allocator<i32>>((*this).list_a, (*this).list_b);
        rt::check!(_cmp, v8_fatal, c"listA == listB");
    }
}

impl LoggingDeathTestCollectionsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LOGGING_DEATH_TEST_COLLECTIONS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCollectionsTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestCollectionsTest),
    pub delete: unsafe fn(*mut LoggingDeathTestCollectionsTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestCollectionsTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestCollectionsTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestCollectionsTest),
    pub setup: unsafe fn(*mut LoggingDeathTestCollectionsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_COLLECTIONS_TEST_VTABLE: rt::Const<(rt::VTable<LoggingDeathTestCollectionsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingDeathTestCollectionsTestVtable {
            destroy: LoggingDeathTestCollectionsTest::destroy,
            delete: |p0| unsafe {
                LoggingDeathTestCollectionsTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoggingDeathTestCollectionsTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCollectionsOfUnprintableTest {
    pub base: Test,
}

impl LoggingDeathTestCollectionsOfUnprintableTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::object!(list = VectorTestClass1::construct_from_usize(1));
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, MatcherString);
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(list)>::type, typename ::v8::base::pass_value_or_ref<decltype(list)>::type>((list), (list)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"list\" \" \" \"!=\" \" \" \"list\"); } } while (false); } while (false); })()".as_ptr(), {
                        make_death_test_matcher_string(t_2.p(), {
                            failure_message_str(t.p(), c"Check failed: list != list".as_ptr(), c"1 element".as_ptr(), c"1 element".as_ptr());
                            t.live()
                        });
                        t_2.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 377, &raw mut gtest_dt)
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
                                LoggingDeathTestCollectionsOfUnprintableTestTestBodyClosure::call(
                                    &LoggingDeathTestCollectionsOfUnprintableTestTestBodyClosure { list },
                                );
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
                        TestPartResultType::FatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        377,
                        DeathTest::last_message(),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_COLLECTIONS_OF_UNPRINTABLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_collections_of_unprintable_test_test_info() {
    *LOGGING_DEATH_TEST_COLLECTIONS_OF_UNPRINTABLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoggingDeathTestCollectionsOfUnprintableTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CollectionsOfUnprintable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    372,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                372,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                372,
            ),
            UniquePtrLoggingDeathTestCollectionsOfUnprintableTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoggingDeathTestCollectionsOfUnprintableTest>>(TestFactoryImplVtable::<LoggingDeathTestCollectionsOfUnprintableTest>::new_logging_death_test_collections_of_unprintable_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCollectionsOfUnprintableTestTestBodyClosure {
    pub list: *mut VectorTestClass1,
}

impl LoggingDeathTestCollectionsOfUnprintableTestTestBodyClosure {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = cmp_ne_impl_test_class1_vector((*this).list, (*this).list);
        rt::check!(_cmp, v8_fatal, c"list != list");
    }
}

impl LoggingDeathTestCollectionsOfUnprintableTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LOGGING_DEATH_TEST_COLLECTIONS_OF_UNPRINTABLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestCollectionsOfUnprintableTestVtable {
    pub destroy: unsafe fn(*mut LoggingDeathTestCollectionsOfUnprintableTest),
    pub delete: unsafe fn(*mut LoggingDeathTestCollectionsOfUnprintableTest),
    pub set_up: unsafe fn(*mut LoggingDeathTestCollectionsOfUnprintableTest),
    pub tear_down: unsafe fn(*mut LoggingDeathTestCollectionsOfUnprintableTest),
    pub test_body: unsafe fn(*mut LoggingDeathTestCollectionsOfUnprintableTest),
    pub setup: unsafe fn(*mut LoggingDeathTestCollectionsOfUnprintableTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOGGING_DEATH_TEST_COLLECTIONS_OF_UNPRINTABLE_TEST_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTestCollectionsOfUnprintableTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTestCollectionsOfUnprintableTestVtable {
        destroy: LoggingDeathTestCollectionsOfUnprintableTest::destroy,
        delete: |p0| unsafe {
            LoggingDeathTestCollectionsOfUnprintableTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoggingDeathTestCollectionsOfUnprintableTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
