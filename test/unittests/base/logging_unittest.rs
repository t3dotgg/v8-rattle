// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/logging-unittest.cc

use std::ptr;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{
    UniquePtrLoggingDeathTestCheckCharsTest, UniquePtrLoggingDeathTestCollectionsOfUnprintableTest,
    UniquePtrLoggingDeathTestCollectionsTest, UniquePtrLoggingDeathTestDcheckIsOnlyFatalInDebugTest,
    UniquePtrLoggingDeathTestFatalKillsTest, UniquePtrLoggingDeathTestOutputEnumValuesTest,
    UniquePtrLoggingDeathTestOutputEnumWithOutputOperatorTest, UniquePtrLoggingDeathTestOutputLongValuesTest,
    UniquePtrLoggingDeathTestOutputSingleCharEnumTest, UniquePtrLoggingDeathTestV8DcheckCanBeOverriddenTest,
    UniquePtrLoggingTestCheckEQImplTest, UniquePtrLoggingTestCompareAgainstStaticConstPointerTest,
    UniquePtrLoggingTestCompareClassTypesTest, UniquePtrLoggingTestCompareEnumTypesTest,
    UniquePtrLoggingTestCompareSignedMismatchTest, UniquePtrLoggingTestCompareWithDifferentSignednessTest,
    UniquePtrLoggingTestCompareWithReferenceTypeTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::string::{add_str_copy, string};
use crate::lib::vector::vector;
use crate::src::base::logging::{
    check_le_impl, check_lt_impl, cmp_eq_impl_10, cmp_eq_impl_3, cmp_eq_impl_i32, cmp_gt_impl, cmp_le_impl_lhs, fatal,
    set_dcheck_function, v8_dcheck, v8_fatal,
};
use crate::src::copies::base::logging::cmp_lt_impl_i32_usize;
use crate::src::objects::smi::Smi;
use crate::test_::shared::copies::src::base::logging::cmp_eq_impl_string_2;
use crate::test_::unittests::copies::src::base::logging;
use crate::test_::unittests::copies::src::base::logging::{
    check_eq_impl_f64, check_eq_impl_i32, check_eq_impl_smi, check_ge_impl, check_gt_impl, cmp_eq_impl_i8,
    cmp_eq_impl_test_class1_test_class1, cmp_eq_impl_test_class1_test_class2, cmp_eq_impl_test_enum1,
    cmp_eq_impl_test_enum3, cmp_eq_impl_test_enum5, cmp_eq_impl_test_enum7, cmp_ge_impl_test_enum4,
    cmp_ge_impl_test_enum6, cmp_ge_impl_test_enum8, cmp_lt_impl, cmp_ne_impl_test_class1,
    cmp_ne_impl_test_class1_vector, cmp_ne_impl_test_enum2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_death_test::assert_death_if_supported;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTestAbortReason, ReturnSentinel, TestRole, make_death_test_matcher, make_death_test_matcher_string,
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

macro_rules! check_succeed {
    ($lhs:expr, $rhs:expr, $n:literal) => {
        {
            let error_message = crate::test_::unittests::copies::src::base::logging::check_eq_impl_f64($lhs, $rhs, Ptr::new(rt::EMPTY.as_ptr()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_ptrrtcvoid::<crate::lib::string::string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/logging-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use check_succeed;

macro_rules! check_succeed_2 {
    ($lhs:expr, $rhs:expr, $n:literal) => {
        {
            let error_message = crate::src::base::logging::check_le_impl::<_, u32>($lhs, $rhs, Ptr::new(rt::EMPTY.as_ptr()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_ptrrtcvoid::<crate::lib::string::string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/logging-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use check_succeed_2;

macro_rules! check_succeed_3 {
    ($lhs:expr, $rhs:expr, $n:literal) => {
        {
            let error_message = crate::src::base::logging::check_lt_impl($lhs, $rhs, Ptr::new(rt::EMPTY.as_ptr()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_ptrrtcvoid::<crate::lib::string::string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/logging-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use check_succeed_3;

macro_rules! check_succeed_4 {
    ($lhs:expr, $rhs:expr, $t:ty, $n:literal) => {
        {
            let error_message = crate::src::base::logging::check_gt_impl::<$t>($lhs, $rhs, Ptr::new(rt::EMPTY.as_ptr()));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googletest::include::gtest::gtest::EqHelper::compare_ptrrtcvoid::<crate::lib::string::string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/base/logging-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
pub(crate) use check_succeed_4;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCheckEQImplTest {
    pub base: Test,
}

rt::derives!(LoggingTestCheckEQImplTest, base: Test);

impl LoggingTestCheckEQImplTest {
    pub unsafe fn test_body(&self) {
        check_succeed!(0.0, 0.0, 34);
        check_succeed!(0.0, -0.0, 35);
        check_succeed!(-0.0, 0.0, 36);
        let error_message = check_eq_impl_f64(-0.0, -0.0, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/logging-unittest.cc".p(),
                    37,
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
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CheckEQImpl".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    33,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                33,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                33,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingTestCheckEQImplTest>(
                    TestFactoryImpl::<LoggingTestCheckEQImplTest>::new_logging_test_check_eq_impl_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingTestCheckEQImplTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_CHECK_EQ_IMPL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoggingTestCheckEQImplTestVtable {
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
pub struct LoggingTestCompareSignedMismatchTest {
    pub base: Test,
}

rt::derives!(LoggingTestCompareSignedMismatchTest, base: Test);

impl LoggingTestCompareSignedMismatchTest {
    pub unsafe fn test_body(&self) {
        {
            let error_message = check_eq_impl_i32(14, 14, Ptr::new(rt::EMPTY.as_ptr()));
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".p(),
                        41,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let error_message = check_eq_impl_i32(14, 15, Ptr::new(rt::EMPTY.as_ptr()));
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne::<string>(c"nullptr".p(), c"error_message".p(), Ptr::to(&mut Ptr::null()), error_message.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".p(),
                        42,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !error_message.is_null() {
            error_message.destroy();
            rt::operator_delete(error_message.cast::<rt::c_void>());
        }
        let error_message = check_eq_impl_i32(-1, u32::MAX, Ptr::new(rt::EMPTY.as_ptr()));
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne::<string>(c"nullptr".p(), c"error_message".p(), Ptr::to(&mut Ptr::null()), error_message.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".p(),
                        43,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !error_message.is_null() {
            error_message.destroy();
            rt::operator_delete(error_message.cast::<rt::c_void>());
        }
        check_succeed_3!(-1, 0, 44);
        check_succeed_3!(-1, u32::MAX, 45);
        check_succeed_2!(-1, 0, 46);
        check_succeed_2!(55, 55, 47);
        check_succeed_3!(55, 0x7FFFFF00, 49);
        check_succeed_2!(55, 0x7FFFFF00, 51);
        {
            let error_message = check_ge_impl(0x7FFFFF00, 55, Ptr::new(rt::EMPTY.as_ptr()));
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".p(),
                        53,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        check_succeed_4!(0x7FFFFF00, 55, u32, 55);
        check_succeed_4!(u32::MAX, -1, u32, 56);
        {
            let error_message = check_ge_impl(0, -1, Ptr::new(rt::EMPTY.as_ptr()));
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".p(),
                        57,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let error_message = check_lt_impl::<i8>(-1, 0, Ptr::new(rt::EMPTY.as_ptr()));
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".p(),
                        58,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        check_succeed_4!(0x7F01010101010101, 0, usize, 59);
        let error_message = check_le_impl::<isize, u8>(-71775015237779199, 13, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/logging-unittest.cc".p(),
                    61,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOGGING_TEST_COMPARE_SIGNED_MISMATCH_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_signed_mismatch_test_test_info() {
    *LOGGING_TEST_COMPARE_SIGNED_MISMATCH_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompareSignedMismatch".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 40)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 40), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 40), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingTestCompareSignedMismatchTest>(TestFactoryImpl::<LoggingTestCompareSignedMismatchTest>::new_logging_test_compare_signed_mismatch_test())).0).release().cast())
    };
}

impl LoggingTestCompareSignedMismatchTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_COMPARE_SIGNED_MISMATCH_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingTestCompareSignedMismatchTestVtable {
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
pub struct LoggingTestCompareAgainstStaticConstPointerTest {
    pub base: Test,
}

rt::derives!(LoggingTestCompareAgainstStaticConstPointerTest, base: Test);

impl LoggingTestCompareAgainstStaticConstPointerTest {
    pub unsafe fn test_body(&self) {
        // These used to produce link errors before http://crrev.com/2524093002.
        let error_message = check_eq_impl_smi(Smi::zero(), Smi::from_int(17), Ptr::new(rt::EMPTY.as_ptr()));
        {
            rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne::<string>(c"nullptr".p(), c"error_message".p(), Ptr::to(&mut Ptr::null()), error_message.p()));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".p(),
                        66,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        if !error_message.is_null() {
            error_message.destroy();
            rt::operator_delete(error_message.cast::<rt::c_void>());
        }
        let error_message = check_gt_impl(0, Smi::MIN_VALUE, Ptr::new(rt::EMPTY.as_ptr()));
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptrrtcvoid::<string>(c"nullptr".p(), c"error_message".p(), Ptr::null(), error_message));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/logging-unittest.cc".p(),
                    67,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOGGING_TEST_COMPARE_AGAINST_STATIC_CONST_POINTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_against_static_const_pointer_test_test_info() {
    *LOGGING_TEST_COMPARE_AGAINST_STATIC_CONST_POINTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompareAgainstStaticConstPointer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 64)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 64), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 64), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingTestCompareAgainstStaticConstPointerTest>(TestFactoryImpl::<LoggingTestCompareAgainstStaticConstPointerTest>::new_logging_test_compare_against_static_const_pointer_test())).0).release().cast())
    };
}

impl LoggingTestCompareAgainstStaticConstPointerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_COMPARE_AGAINST_STATIC_CONST_POINTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingTestCompareAgainstStaticConstPointerTestVtable {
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

pub unsafe fn sanitize_regexp(ret: Ptr<string>, msg: Ptr<string>) {
    let mut last_pos: usize = 0;
    loop {
        let pos = msg.find_first_of(c"(){}+*".p(), last_pos);
        if pos == usize::MAX {
            break;
        }
        msg.insert_value(pos, c"\\".p());
        last_pos = pos.wrapping_add(2);
    }
    *ret.m() = string::new_move(msg);
}

pub unsafe fn failure_message(ret: Ptr<string>, msg: Ptr<string>) {
    rt::object!(string, t = add_str_copy(c"# ".p(), msg));
    sanitize_regexp(ret, t);
}

pub unsafe fn failure_message_str(ret: Ptr<string>, msg: Ptr<i8>, lhs: Ptr<i8>, rhs: Ptr<i8>) {
    failure_message(ret, Ptr::to(&mut rt::scoped(string::with_value(msg, rt::zeroed!(allocator<i8>))).0));
}

pub unsafe fn long_failure_message(ret: Ptr<string>, msg: Ptr<i8>, lhs: Ptr<i8>, rhs: Ptr<i8>) {
    failure_message_str(ret, msg, lhs, rhs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareWithDifferentSignednessTest {
    pub base: Test,
}

rt::derives!(LoggingTestCompareWithDifferentSignednessTest, base: Test);

impl LoggingTestCompareWithDifferentSignednessTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let i32_: i32 = 10;
        let u32_: u32 = 20;
        let i64_: isize = 30;
        let u64_: usize = 40;
        // All these checks should compile (!) and succeed.
        let _cmp = cmp_eq_impl_i32(i32_ + 10, u32_);
        rt::check!(_cmp, v8_fatal, c"i32 + 10 == u32");
        rt::dcheck!((i32_ + 10) as i128 == u32_ as i128);
        let _cmp = cmp_lt_impl_i32_usize(i32_, u64_);
        rt::check!(_cmp, v8_fatal, c"i32 < u64");
        rt::dcheck!((i32_ as i128) < u64_ as i128);
        let _cmp = cmp_le_impl_lhs(u32_, i64_);
        rt::check!(_cmp, v8_fatal, c"u32 <= i64");
        rt::dcheck!(u32_ as isize <= i64_);
        rt::check!(i32_ == 0 || i64_ != 0, v8_fatal, c"i32 implies i64");
        rt::dcheck!(i32_ == 0 || i64_ != 0);
        rt::check!(u32_ == 0 || i64_ != 0, v8_fatal, c"u32 implies i64");
        rt::dcheck!(u32_ == 0 || i64_ != 0);
        rt::check!(!(u32_ == 0) || i64_ == 0, v8_fatal, c"!u32 implies !i64");
        rt::dcheck!(!(u32_ == 0) || i64_ == 0);
        // Check that the values are output correctly on error.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: i32 > u64".p(), c"10".p(), c"40".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(i32)>::type, typename ::v8::base::pass_value_or_ref<decltype(u64)>::type>((i32), (u64)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"i32\" \" \" \">\" \" \" \"u64\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 136, gtest_dt.p())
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
                                let _cmp = cmp_gt_impl(i32_, u64_);
                                rt::check!(_cmp, v8_fatal, c"i32 > u64");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            136,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_TEST_COMPARE_WITH_DIFFERENT_SIGNEDNESS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_with_different_signedness_test_test_info() {
    *LOGGING_TEST_COMPARE_WITH_DIFFERENT_SIGNEDNESS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompareWithDifferentSignedness".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 119)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 119), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 119), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingTestCompareWithDifferentSignednessTest>(TestFactoryImpl::<LoggingTestCompareWithDifferentSignednessTest>::new_logging_test_compare_with_different_signedness_test())).0).release().cast())
    };
}

impl LoggingTestCompareWithDifferentSignednessTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_COMPARE_WITH_DIFFERENT_SIGNEDNESS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingTestCompareWithDifferentSignednessTestVtable {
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
pub struct LoggingTestCompareWithReferenceTypeTest {
    pub base: Test,
}

rt::derives!(LoggingTestCompareWithReferenceTypeTest, base: Test);

impl LoggingTestCompareWithReferenceTypeTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let i32_: i32 = 10;
        let u32_: u32 = 20;
        let i64_: isize = 30;
        let u64_: usize = 40;
        // All these checks should compile (!) and succeed.
        let _cmp = cmp_eq_impl_i32(i32_.wrapping_add(10), u32_);
        rt::check!(_cmp, v8_fatal, c"i32 + 10 == *&u32");
        rt::dcheck!(i32_.wrapping_add(10) as i128 == u32_ as i128);
        let _cmp = cmp_lt_impl_i32_usize(i32_, u64_);
        rt::check!(_cmp, v8_fatal, c"*&i32 < u64");
        rt::dcheck!((i32_ as i128) < u64_ as i128);
        rt::check!(i32_ == 0 || i64_ != 0, v8_fatal, c"*&i32 implies i64");
        rt::dcheck!(i32_ == 0 || i64_ != 0);
        rt::check!(i32_ == 0 || u64_ != 0, v8_fatal, c"*&i32 implies u64");
        rt::dcheck!(i32_ == 0 || u64_ != 0);
        // Check that the values are output correctly on error.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: *&i32 > u64".p(), c"10".p(), c"40".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(*&i32)>::type, typename ::v8::base::pass_value_or_ref<decltype(u64)>::type>((*&i32), (u64)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"*&i32\" \" \" \">\" \" \" \"u64\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 154, gtest_dt.p())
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
                                let _cmp = cmp_gt_impl(i32_, u64_);
                                rt::check!(_cmp, v8_fatal, c"*&i32 > u64");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            154,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_TEST_COMPARE_WITH_REFERENCE_TYPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_with_reference_type_test_test_info() {
    *LOGGING_TEST_COMPARE_WITH_REFERENCE_TYPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0), c"CompareWithReferenceType".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 139)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 139), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 139), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingTestCompareWithReferenceTypeTest>(TestFactoryImpl::<LoggingTestCompareWithReferenceTypeTest>::new_logging_test_compare_with_reference_type_test())).0).release().cast())
    };
}

impl LoggingTestCompareWithReferenceTypeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_COMPARE_WITH_REFERENCE_TYPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingTestCompareWithReferenceTypeTestVtable {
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

rt::derives!(LoggingTestCompareEnumTypesTest, base: Test);

impl LoggingTestCompareEnumTypesTest {
    pub unsafe fn test_body(&self) {
        // All these checks should compile (!) and succeed.
        let _cmp = TestEnum1::ONE == TestEnum1::ONE;
        rt::check!(_cmp, v8_fatal, c"ONE == ONE");
        rt::dcheck!(TestEnum1::ONE == TestEnum1::ONE);
        let _cmp = (TestEnum1::ONE as u32) < TestEnum1::TWO as u32;
        rt::check!(_cmp, v8_fatal, c"ONE < TWO");
        rt::dcheck!((TestEnum1::ONE as i32) < TestEnum1::TWO as i32);
        let _cmp = cmp_eq_impl_10(BAR, 5);
        rt::check!(_cmp, v8_fatal, c"BAR == 5");
        rt::dcheck!(BAR == 5);
        let _cmp = BAR < FOO;
        rt::check!(_cmp, v8_fatal, c"BAR < FOO");
        rt::dcheck!(BAR < FOO);
        let _cmp = TestEnum3::A == TestEnum3::A;
        rt::check!(_cmp, v8_fatal, c"TestEnum3::A == TestEnum3::A");
        rt::dcheck!(TestEnum3::A == TestEnum3::A);
        let _cmp = (TestEnum3::A as i32) < TestEnum3::B as i32;
        rt::check!(_cmp, v8_fatal, c"TestEnum3::A < TestEnum3::B");
        rt::dcheck!((TestEnum3::A as i32) < TestEnum3::B as i32);
        let _cmp = TestEnum4::FIRST == TestEnum4::FIRST;
        rt::check!(_cmp, v8_fatal, c"TestEnum4::FIRST == TestEnum4::FIRST");
        rt::dcheck!(TestEnum4::FIRST == TestEnum4::FIRST);
        let _cmp = (TestEnum4::FIRST as u8) < TestEnum4::SECOND as u8;
        rt::check!(_cmp, v8_fatal, c"TestEnum4::FIRST < TestEnum4::SECOND");
        rt::dcheck!((TestEnum4::FIRST as u8) < TestEnum4::SECOND as u8);
    }
}

pub static LOGGING_TEST_COMPARE_ENUM_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_enum_types_test_test_info() {
    *LOGGING_TEST_COMPARE_ENUM_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CompareEnumTypes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    162,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                162,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                162,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingTestCompareEnumTypesTest>(
                    TestFactoryImpl::<LoggingTestCompareEnumTypesTest>::new_logging_test_compare_enum_types_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingTestCompareEnumTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_COMPARE_ENUM_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingTestCompareEnumTypesTestVtable {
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
pub struct TestClass1 {
    pub _empty: u8,
}

impl TestClass1 {
    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { true }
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

pub unsafe fn print_test_class2(str_: Ptr<ostream>, val: Ptr<TestClass2>) -> Ptr<ostream> {
    print_str(print_str(str_, c"TestClass2(".p()).shl_i32(val.val()), c")".p())
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTestCompareClassTypesTest {
    pub base: Test,
}

rt::derives!(LoggingTestCompareClassTypesTest, base: Test);

impl LoggingTestCompareClassTypesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // All these checks should compile (!) and succeed.
        let _cmp = cmp_eq_impl_test_class1_test_class1(TestClass1 { _empty: 0 }, TestClass1 { _empty: 0 });
        rt::check!(_cmp, v8_fatal, c"TestClass1{} == TestClass1{}");
        rt::dcheck!(TestClass1 { _empty: 0 }.eq(TestClass1 { _empty: 0 }));
        let _cmp = cmp_lt_impl(TestClass2::new(2), TestClass2::new(7));
        rt::check!(_cmp, v8_fatal, c"TestClass2{2} < TestClass2{7}");
        rt::dcheck!(TestClass2::new(2).lt(TestClass2::new(7)));
        // Check that the values are output correctly on error.
        // TestClass1 is unprintable, so no values are output.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(
                        c"Check failed: TestClass1{} != TestClass1{}".p(),
                        rt::zeroed!(allocator<i8>),
                    );
                    rt::temp!(t_2, string);
                    failure_message(t_2.p(), t.live());
                    rt::object!(MatcherString, t_3 = make_death_test_matcher_string(t_2.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type>((TestClass1{}), (TestClass1{})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass1{}\" \" \" \"!=\" \" \" \"TestClass1{}\"); } } while (false); } while (false); })()".p(), t_3, c"../../test/unittests/base/logging-unittest.cc".p(), 201, gtest_dt.p())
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
                                let _cmp = cmp_ne_impl_test_class1(TestClass1 { _empty: 0 }, TestClass1 { _empty: 0 });
                                rt::check!(_cmp, v8_fatal, c"TestClass1{} != TestClass1{}");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            201,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        // TestClass2 is printable.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(
                        t.p(),
                        c"Check failed: TestClass2{4} < TestClass2{3}".p(),
                        c"TestClass2(4)".p(),
                        c"TestClass2(3)".p(),
                    );
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpLTImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass2{4})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass2{3})>::type>((TestClass2{4}), (TestClass2{3})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass2{4}\" \" \" \"<\" \" \" \"TestClass2{3}\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 206, gtest_dt.p())
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp = cmp_lt_impl(TestClass2::new(4), TestClass2::new(3));
                                rt::check!(_cmp, v8_fatal, c"TestClass2{4} < TestClass2{3}");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            206,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        // Printable vs unprintable.
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(
                        t.p(),
                        c"Check failed: TestClass2{0} == TestClass1{}".p(),
                        c"TestClass2(0)".p(),
                        c"<unprintable>".p(),
                    );
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass2{0})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type>((TestClass2{0}), (TestClass1{})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass2{0}\" \" \" \"==\" \" \" \"TestClass1{}\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 211, gtest_dt.p())
                } {
                    jump = 3;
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
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp =
                                    cmp_eq_impl_test_class1_test_class2(TestClass2::new(0), TestClass1 { _empty: 0 });
                                rt::check!(_cmp, v8_fatal, c"TestClass2{0} == TestClass1{}");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            211,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_TEST_COMPARE_CLASS_TYPES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_test_compare_class_types_test_test_info() {
    *LOGGING_TEST_COMPARE_CLASS_TYPES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CompareClassTypes".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    192,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                192,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                192,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingTestCompareClassTypesTest>(
                    TestFactoryImpl::<LoggingTestCompareClassTypesTest>::new_logging_test_compare_class_types_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingTestCompareClassTypesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_TEST_COMPARE_CLASS_TYPES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingTestCompareClassTypesTestVtable {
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
pub struct LoggingDeathTestOutputEnumValuesTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestOutputEnumValuesTest, base: Test);

impl LoggingDeathTestOutputEnumValuesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: ONE == TWO".p(), c"0".p(), c"1".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(ONE)>::type, typename ::v8::base::pass_value_or_ref<decltype(TWO)>::type>((ONE), (TWO)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"ONE\" \" \" \"==\" \" \" \"TWO\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 217, gtest_dt.p())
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
                                let _cmp = cmp_eq_impl_test_enum1(TestEnum1::ONE, TestEnum1::TWO);
                                rt::check!(_cmp, v8_fatal, c"ONE == TWO");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            217,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: BAR != 2 + 3".p(), c"5".p(), c"5".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(BAR)>::type, typename ::v8::base::pass_value_or_ref<decltype(2 + 3)>::type>((BAR), (2 + 3)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"BAR\" \" \" \"!=\" \" \" \"2 + 3\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 220, gtest_dt.p())
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp = cmp_ne_impl_test_enum2(BAR, 2 + 3);
                                rt::check!(_cmp, v8_fatal, c"BAR != 2 + 3");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            220,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: TestEnum3::A == TestEnum3::B".p(), c"0".p(), c"1".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum3::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum3::B)>::type>((TestEnum3::A), (TestEnum3::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum3::A\" \" \" \"==\" \" \" \"TestEnum3::B\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 223, gtest_dt.p())
                } {
                    jump = 3;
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
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp = cmp_eq_impl_test_enum3(TestEnum3::A, TestEnum3::B);
                                rt::check!(_cmp, v8_fatal, c"TestEnum3::A == TestEnum3::B");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            223,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(
                        t.p(),
                        c"Check failed: TestEnum4::FIRST >= TestEnum4::SECOND".p(),
                        c"0".p(),
                        c"1".p(),
                    );
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum4::FIRST)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum4::SECOND)>::type>((TestEnum4::FIRST), (TestEnum4::SECOND)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum4::FIRST\" \" \" \">=\" \" \" \"TestEnum4::SECOND\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 227, gtest_dt.p())
                } {
                    jump = 4;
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
                                jump = 4;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp = cmp_ge_impl_test_enum4(TestEnum4::FIRST, TestEnum4::SECOND);
                                rt::check!(_cmp, v8_fatal, c"TestEnum4::FIRST >= TestEnum4::SECOND");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            227,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_OUTPUT_ENUM_VALUES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_output_enum_values_test_test_info() {
    *LOGGING_DEATH_TEST_OUTPUT_ENUM_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"OutputEnumValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 214)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 214), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 214), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestOutputEnumValuesTest>(TestFactoryImpl::<LoggingDeathTestOutputEnumValuesTest>::new_logging_death_test_output_enum_values_test())).0).release().cast())
    };
}

impl LoggingDeathTestOutputEnumValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_OUTPUT_ENUM_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingDeathTestOutputEnumValuesTestVtable {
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

pub unsafe fn print_test_enum5(str_: Ptr<ostream>, val: TestEnum5) -> Ptr<ostream> {
    print_str(
        str_,
        (if matches!(val, TestEnum5::TEST_A) { Ptr::new(rt::literal(b"A\0")) } else { Ptr::new(rt::literal(b"B\0")) })
            .cast(),
    )
}

pub unsafe fn print_test_enum6(str_: Ptr<ostream>, val: TestEnum6) {
    print_str(
        str_,
        (if matches!(val, TestEnum6::TEST_C) { Ptr::new(rt::literal(b"C\0")) } else { Ptr::new(rt::literal(b"D\0")) })
            .cast(),
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestOutputEnumWithOutputOperatorTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestOutputEnumWithOutputOperatorTest, base: Test);

impl LoggingDeathTestOutputEnumWithOutputOperatorTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: TEST_A == TEST_B".p(), c"A (0)".p(), c"B (1)".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TEST_A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TEST_B)>::type>((TEST_A), (TEST_B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TEST_A\" \" \" \"==\" \" \" \"TEST_B\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 242, gtest_dt.p())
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
                                let _cmp = cmp_eq_impl_test_enum5(TestEnum5::TEST_A, TestEnum5::TEST_B);
                                rt::check!(_cmp, v8_fatal, c"TEST_A == TEST_B");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            242,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(
                        t.p(),
                        c"Check failed: TestEnum6::TEST_C >= TestEnum6::TEST_D".p(),
                        c"C (0)".p(),
                        c"D (1)".p(),
                    );
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum6::TEST_C)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum6::TEST_D)>::type>((TestEnum6::TEST_C), (TestEnum6::TEST_D)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum6::TEST_C\" \" \" \">=\" \" \" \"TestEnum6::TEST_D\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 246, gtest_dt.p())
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp = cmp_ge_impl_test_enum6(TestEnum6::TEST_C, TestEnum6::TEST_D);
                                rt::check!(_cmp, v8_fatal, c"TestEnum6::TEST_C >= TestEnum6::TEST_D");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            246,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_OUTPUT_ENUM_WITH_OUTPUT_OPERATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_logging_death_test_output_enum_with_output_operator_test_test_info() {
    *LOGGING_DEATH_TEST_OUTPUT_ENUM_WITH_OUTPUT_OPERATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"OutputEnumWithOutputOperator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 239)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 239), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 239), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestOutputEnumWithOutputOperatorTest>(TestFactoryImpl::<LoggingDeathTestOutputEnumWithOutputOperatorTest>::new_logging_death_test_output_enum_with_output_operator_test())).0).release().cast())
    };
}

impl LoggingDeathTestOutputEnumWithOutputOperatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_OUTPUT_ENUM_WITH_OUTPUT_OPERATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingDeathTestOutputEnumWithOutputOperatorTestVtable {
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

rt::derives!(LoggingDeathTestOutputSingleCharEnumTest, base: Test);

impl LoggingDeathTestOutputSingleCharEnumTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: TestEnum7::A == TestEnum7::B".p(), c"2".p(), c"7".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::B)>::type>((TestEnum7::A), (TestEnum7::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum7::A\" \" \" \"==\" \" \" \"TestEnum7::B\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 255, gtest_dt.p())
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
                                let _cmp = cmp_eq_impl_test_enum7(A, B);
                                rt::check!(_cmp, v8_fatal, c"TestEnum7::A == TestEnum7::B");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            255,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: TestEnum7::A > TestEnum7::B".p(), c"2".p(), c"7".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::B)>::type>((TestEnum7::A), (TestEnum7::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum7::A\" \" \" \">\" \" \" \"TestEnum7::B\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 258, gtest_dt.p())
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp = logging::cmp_gt_impl(A, B);
                                rt::check!(_cmp, v8_fatal, c"TestEnum7::A > TestEnum7::B");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            258,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: TestEnum8::A >= TestEnum8::B".p(), c"0".p(), c"1".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum8::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum8::B)>::type>((TestEnum8::A), (TestEnum8::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum8::A\" \" \" \">=\" \" \" \"TestEnum8::B\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 261, gtest_dt.p())
                } {
                    jump = 3;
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
                                jump = 3;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp = cmp_ge_impl_test_enum8(TestEnum8::A, TestEnum8::B);
                                rt::check!(_cmp, v8_fatal, c"TestEnum8::A >= TestEnum8::B");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            261,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_OUTPUT_SINGLE_CHAR_ENUM_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_output_single_char_enum_test_test_info() {
    *LOGGING_DEATH_TEST_OUTPUT_SINGLE_CHAR_ENUM_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"OutputSingleCharEnum".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 252)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 252), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 252), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestOutputSingleCharEnumTest>(TestFactoryImpl::<LoggingDeathTestOutputSingleCharEnumTest>::new_logging_death_test_output_single_char_enum_test())).0).release().cast())
    };
}

impl LoggingDeathTestOutputSingleCharEnumTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_OUTPUT_SINGLE_CHAR_ENUM_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingDeathTestOutputSingleCharEnumTestVtable {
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
pub struct LoggingDeathTestOutputLongValuesTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestOutputLongValuesTest, base: Test);

impl LoggingDeathTestOutputLongValuesTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        let max_inline_length: usize = 50; // see logging.h
        rt::scoped!(string, str1 = string::new());
        while str1.length() < max_inline_length {
            str1.push_back((b'a' as usize + str1.length() % 26) as i8);
        }
        rt::scoped!(string, str2 = string::with_value(c"abc".p(), rt::zeroed!(allocator<i8>)));
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(
                        t.p(),
                        c"Check failed: str1 == str2".p(),
                        c"abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwx".p(),
                        c"abc".p(),
                    );
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(str1)>::type, typename ::v8::base::pass_value_or_ref<decltype(str2)>::type>((str1), (str2)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"str1\" \" \" \"==\" \" \" \"str2\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 275, gtest_dt.p())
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
                                let _cmp = cmp_eq_impl_string_2(str1.p(), str2.p());
                                rt::check!(_cmp, v8_fatal, c"str1 == str2");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            275,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
        str1.push_back(b'X' as i8);
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    long_failure_message(
                        t.p(),
                        c"Check failed: str1 == str2".p(),
                        c"abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxX".p(),
                        c"abc".p(),
                    );
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(str1)>::type, typename ::v8::base::pass_value_or_ref<decltype(str2)>::type>((str1), (str2)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"str1\" \" \" \"==\" \" \" \"str2\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 281, gtest_dt.p())
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                let _cmp = cmp_eq_impl_string_2(str1.p(), str2.p());
                                rt::check!(_cmp, v8_fatal, c"str1 == str2");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            281,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_OUTPUT_LONG_VALUES_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_output_long_values_test_test_info() {
    *LOGGING_DEATH_TEST_OUTPUT_LONG_VALUES_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"OutputLongValues".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 264)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 264), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 264), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestOutputLongValuesTest>(TestFactoryImpl::<LoggingDeathTestOutputLongValuesTest>::new_logging_death_test_output_long_values_test())).0).release().cast())
    };
}

impl LoggingDeathTestOutputLongValuesTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_OUTPUT_LONG_VALUES_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingDeathTestOutputLongValuesTestVtable {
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
pub struct LoggingDeathTestFatalKillsTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestFatalKillsTest, base: Test);

impl LoggingDeathTestFatalKillsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    *t.p().m() = string::with_value(c"Dread pirate".p(), rt::zeroed!(allocator<i8>));
                    rt::temp!(t_2, string);
                    failure_message(t_2.p(), t.live());
                    rt::object!(MatcherString, t_3 = make_death_test_matcher_string(t_2.live()));
                    !DeathTest::create(
                        c"V8_Fatal(\"Dread pirate\")".p(),
                        t_3,
                        c"../../test/unittests/base/logging-unittest.cc".p(),
                        286,
                        gtest_dt.p(),
                    )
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
                                fatal!(c"Dread pirate");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            286,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_FATAL_KILLS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_fatal_kills_test_test_info() {
    *LOGGING_DEATH_TEST_FATAL_KILLS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"FatalKills".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    284,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                284,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                284,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestFatalKillsTest>(
                    TestFactoryImpl::<LoggingDeathTestFatalKillsTest>::new_logging_death_test_fatal_kills_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingDeathTestFatalKillsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_FATAL_KILLS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoggingDeathTestFatalKillsTestVtable {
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
pub struct LoggingDeathTestDcheckIsOnlyFatalInDebugTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestDcheckIsOnlyFatalInDebugTest, base: Test);

impl LoggingDeathTestDcheckIsOnlyFatalInDebugTest {
    pub unsafe fn test_body(&self) {
        // DCHECK should be non-fatal if DEBUG is undefined.
        // DCHECK(false && "I'm a benign teapot");
    }
}

pub static LOGGING_DEATH_TEST_DCHECK_IS_ONLY_FATAL_IN_DEBUG_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_logging_death_test_dcheck_is_only_fatal_in_debug_test_test_info() {
    *LOGGING_DEATH_TEST_DCHECK_IS_ONLY_FATAL_IN_DEBUG_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"DcheckIsOnlyFatalInDebug".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 289)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 289), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 289), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestDcheckIsOnlyFatalInDebugTest>(TestFactoryImpl::<LoggingDeathTestDcheckIsOnlyFatalInDebugTest>::new_logging_death_test_dcheck_is_only_fatal_in_debug_test())).0).release().cast())
    };
}

impl LoggingDeathTestDcheckIsOnlyFatalInDebugTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_DCHECK_IS_ONLY_FATAL_IN_DEBUG_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingDeathTestDcheckIsOnlyFatalInDebugTestVtable {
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

pub unsafe fn dcheck_override_function_plain(p0: *const i8, p1: i32, p2: *const i8) {
    dcheck_override_function(Ptr::new(p0), p1, Ptr::new(p2))
}

pub unsafe fn dcheck_override_function(p1: Ptr<i8>, p2: i32, p3: Ptr<i8>) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTestV8DcheckCanBeOverriddenTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestV8DcheckCanBeOverriddenTest, base: Test);

impl LoggingDeathTestV8DcheckCanBeOverriddenTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        // Default DCHECK state should be fatal.
        assert_death_if_supported!(
            v8_dcheck(c"Dread pirate".p()),
            c"Dread pirate".p(),
            jump,
            c"V8_Dcheck(\"Dread pirate\")",
            c"../../test/unittests/base/logging-unittest.cc",
            305
        );
        loop {
            if jump == 0 && always_true() {
                // This should be non-fatal.
                // Restore default behavior, and assert on lethality.
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::object!(MatcherString, t = make_death_test_matcher(c"Dread pirate".p()));
                    !DeathTest::create(c"{ v8::base::SetDcheckFunction(&DcheckOverrideFunction); V8_Dcheck(\"I'm a benign teapot.\"); v8::base::SetDcheckFunction(nullptr); V8_Dcheck(\"Dread pirate\"); }".p(), t, c"../../test/unittests/base/logging-unittest.cc".p(), 317, gtest_dt.p())
                } {
                    jump = 2;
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
                                jump = 2;
                                continue;
                            }
                        }
                        TestRole::EXECUTE_TEST => {
                            let _gtest_sentinel = rt::scoped(ReturnSentinel::new(gtest_dt));
                            if always_true() {
                                set_dcheck_function(Some(dcheck_override_function_plain));
                                v8_dcheck(c"I'm a benign teapot.".p());
                                set_dcheck_function(None);
                                v8_dcheck(c"Dread pirate".p());
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            317,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_V8_DCHECK_CAN_BE_OVERRIDDEN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_v8_dcheck_can_be_overridden_test_test_info() {
    *LOGGING_DEATH_TEST_V8_DCHECK_CAN_BE_OVERRIDDEN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"V8_DcheckCanBeOverridden".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 302)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 302), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 302), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestV8DcheckCanBeOverriddenTest>(TestFactoryImpl::<LoggingDeathTestV8DcheckCanBeOverriddenTest>::new_logging_death_test_v8_dcheck_can_be_overridden_test())).0).release().cast())
    };
}

impl LoggingDeathTestV8DcheckCanBeOverriddenTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_V8_DCHECK_CAN_BE_OVERRIDDEN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingDeathTestV8DcheckCanBeOverriddenTestVtable {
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
pub struct LoggingDeathTestCheckCharsTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestCheckCharsTest, base: Test);

impl LoggingDeathTestCheckCharsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: 'a' == 'b'".p(), c"'97'".p(), c"'98'".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype('a')>::type, typename ::v8::base::pass_value_or_ref<decltype('b')>::type>(('a'), ('b')); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"'a'\" \" \" \"==\" \" \" \"'b'\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 359, gtest_dt.p())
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
                                let _cmp = cmp_eq_impl_i8(b'a' as i8, b'b' as i8);
                                rt::check!(_cmp, v8_fatal, c"'a' == 'b'");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            359,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_CHECK_CHARS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_check_chars_test_test_info() {
    *LOGGING_DEATH_TEST_CHECK_CHARS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"CheckChars".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    356,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                356,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                356,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestCheckCharsTest>(
                    TestFactoryImpl::<LoggingDeathTestCheckCharsTest>::new_logging_death_test_check_chars_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingDeathTestCheckCharsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_CHECK_CHARS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoggingDeathTestCheckCharsTestVtable {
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
pub struct LoggingDeathTestCollectionsTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestCollectionsTest, base: Test);

impl LoggingDeathTestCollectionsTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(vector<i32, allocator<i32>>, list_a = vector::from_initializer_list(initializer_list::<i32>::of(&[1])));
        rt::scoped!(vector<i32, allocator<i32>>, list_b = vector::from_initializer_list(initializer_list::<i32>::of(&[1, 2])));
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(
                        t.p(),
                        c"Check failed: listA == listB".p(),
                        c"1 element: {1}".p(),
                        c"2 elements: {1,2}".p(),
                    );
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(listA)>::type, typename ::v8::base::pass_value_or_ref<decltype(listB)>::type>((listA), (listB)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"listA\" \" \" \"==\" \" \" \"listB\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 369, gtest_dt.p())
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
                                let _cmp = cmp_eq_impl_3(list_a.p(), list_b.p());
                                rt::check!(_cmp, v8_fatal, c"listA == listB");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            369,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_COLLECTIONS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_collections_test_test_info() {
    *LOGGING_DEATH_TEST_COLLECTIONS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Collections".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    362,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                362,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/logging-unittest.cc".p(),
                362,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestCollectionsTest>(
                    TestFactoryImpl::<LoggingDeathTestCollectionsTest>::new_logging_death_test_collections_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoggingDeathTestCollectionsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_COLLECTIONS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoggingDeathTestCollectionsTestVtable {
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
pub struct LoggingDeathTestCollectionsOfUnprintableTest {
    pub base: Test,
}

rt::derives!(LoggingDeathTestCollectionsOfUnprintableTest, base: Test);

impl LoggingDeathTestCollectionsOfUnprintableTest {
    pub unsafe fn test_body(&self) {
        let mut jump: i32 = 0;
        rt::scoped!(vector<TestClass1, allocator<TestClass1>>, list = vector::<TestClass1, allocator<TestClass1>>::with_n(1));
        loop {
            if jump == 0 && always_true() {
                let mut gtest_dt = Ptr::<DeathTest>::null();
                if {
                    rt::temp!(t, string);
                    failure_message_str(t.p(), c"Check failed: list != list".p(), c"1 element".p(), c"1 element".p());
                    rt::object!(MatcherString, t_2 = make_death_test_matcher_string(t.live()));
                    !DeathTest::create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(list)>::type, typename ::v8::base::pass_value_or_ref<decltype(list)>::type>((list), (list)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"list\" \" \" \"!=\" \" \" \"list\"); } } while (false); } while (false); })()".p(), t_2, c"../../test/unittests/base/logging-unittest.cc".p(), 377, gtest_dt.p())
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
                                let _cmp = cmp_ne_impl_test_class1_vector(list.p(), list.p());
                                rt::check!(_cmp, v8_fatal, c"list != list");
                            }
                            gtest_dt.cast::<DeathTestImpl>().abort(DeathTestAbortReason::TEST_DID_NOT_DIE);
                        }
                    }
                }
            } else {
                jump = 0;
                {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::FatalFailure,
                            c"../../test/unittests/base/logging-unittest.cc".p(),
                            377,
                            DeathTest::last_message()
                        )
                    );
                    t_2.assign(t);
                }
                return;
            }
            break;
        }
    }
}

pub static LOGGING_DEATH_TEST_COLLECTIONS_OF_UNPRINTABLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_logging_death_test_collections_of_unprintable_test_test_info() {
    *LOGGING_DEATH_TEST_COLLECTIONS_OF_UNPRINTABLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoggingDeathTest".p(), rt::zeroed!(allocator<i8>))).0), c"CollectionsOfUnprintable".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/logging-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 372)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 372), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/logging-unittest.cc".p(), 372), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoggingDeathTestCollectionsOfUnprintableTest>(TestFactoryImpl::<LoggingDeathTestCollectionsOfUnprintableTest>::new_logging_death_test_collections_of_unprintable_test())).0).release().cast())
    };
}

impl LoggingDeathTestCollectionsOfUnprintableTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOGGING_DEATH_TEST_COLLECTIONS_OF_UNPRINTABLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoggingDeathTestCollectionsOfUnprintableTestVtable {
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
