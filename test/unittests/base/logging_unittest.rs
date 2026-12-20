// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/logging-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_d973_bd973, __Cr_unique_ptr_e99e_9e99e, make_unique_T_712, unique_ptr_32a1, unique_ptr_3918,
    unique_ptr_4d70, unique_ptr_6408, unique_ptr_72c0, unique_ptr_72ff, unique_ptr_90ab, unique_ptr_9b3b,
    unique_ptr_DeathTest, unique_ptr_a074, unique_ptr_a0c5, unique_ptr_baf2, unique_ptr_bdf7, unique_ptr_d09e,
    unique_ptr_dfb6, unique_ptr_f2f9,
};
use crate::lib::__vector::vector::{vector_TestClass1, vector_i32};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{basic_string, op_add_i8_char_traits_i8_allocator_i8};
use crate::src::base::logging::{
    CmpGEImpl, CmpLTImpl, SetDcheckFunction, V8_Dcheck, V8_Fatal, base_CmpEQImpl_T_T_424_100d3,
    base_CmpEQImpl_T_T_424_2e9a3, base_CmpEQImpl_T_T_424_d44c1, base_CmpEQImpl_i32_T_443_64a3b,
};
use crate::src::copies::base::logging::{CmpEQImpl_i8_i8, CmpGTImpl_i32_usize, CmpLTImpl_i32_usize};
use crate::src::objects::smi::Smi;
use crate::test_::shared::copies::src::base::logging::CmpEQImpl_string_ref_string_ref;
use crate::test_::unittests::copies::src::base::logging::{
    CheckEQImpl_Tagged_Smi_Tagged_Smi, CheckEQImpl_f64_f64, CheckEQImpl_i32_u32, CheckGEImpl_u32_i32,
    CheckGTImpl_i32_const_i32, CheckGTImpl_u32_i32, CheckGTImpl_usize_i32, CheckLEImpl_i32_u32, CheckLEImpl_isize_u8,
    CheckLTImpl_i32_u32, CheckLTImpl_i8_u32, CmpEQImpl_TestClass1_ref_TestClass1_ref,
    CmpEQImpl_TestClass2_ref_TestClass1_ref, CmpEQImpl_TestEnum2_i32, CmpEQImpl_vector_i32_ref_vector_i32_ref,
    CmpGEImpl_TestEnum6_TestEnum6, CmpGEImpl_TestEnum8_TestEnum8, CmpGTImpl_TestEnum7_TestEnum7, CmpLEImpl_u32_isize,
    CmpLTImpl_TestClass2_ref_TestClass2_ref, CmpLTImpl_TestEnum1_TestEnum1, CmpLTImpl_TestEnum2_TestEnum2,
    CmpLTImpl_TestEnum4_TestEnum4, CmpNEImpl_TestClass1_ref_TestClass1_ref, CmpNEImpl_TestEnum2_i32, CmpNEImpl_cd54,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher_string_ref;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_death_test_internal::{
    DeathTest, DeathTest_ReturnSentinel, DeathTest_vtable, MakeDeathTestMatcher, MakeDeathTestMatcher_string_ref,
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
pub struct LoggingTest_CheckEQImpl_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CheckEQImpl_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_CheckEQImpl_Test),
    pub delete: unsafe fn(*mut LoggingTest_CheckEQImpl_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_CheckEQImpl_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_CheckEQImpl_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_CheckEQImpl_Test),
    pub Setup: unsafe fn(*mut LoggingTest_CheckEQImpl_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_CheckEQImpl_Test_VTABLE: rt::Const<(rt::VTable<LoggingTest_CheckEQImpl_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingTest_CheckEQImpl_Test_vtable {
            destroy: LoggingTest_CheckEQImpl_Test::dtor,
            delete: |p0| unsafe {
                LoggingTest_CheckEQImpl_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoggingTest_CheckEQImpl_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoggingTest_CheckEQImpl_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_CheckEQImpl_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let error_message = CheckEQImpl_f64_f64(0.0, 0.0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let error_message = CheckEQImpl_f64_f64(0.0, -0.0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let error_message = CheckEQImpl_f64_f64(-0.0, 0.0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let error_message = CheckEQImpl_f64_f64(-0.0, -0.0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        37,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static LoggingTest_CheckEQImpl_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_CheckEQImpl_Test_test_info_() {
    *LoggingTest_CheckEQImpl_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e99e_9e99e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckEQImpl".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                33,
            ),
            __Cr_unique_ptr_e99e_9e99e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_CheckEQImpl_Test>>(TestFactoryImpl::<
                    LoggingTest_CheckEQImpl_Test,
                >::internal_new_e9dc0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_CheckEQImpl_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareSignedMismatch_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareSignedMismatch_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_CompareSignedMismatch_Test),
    pub delete: unsafe fn(*mut LoggingTest_CompareSignedMismatch_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_CompareSignedMismatch_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_CompareSignedMismatch_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_CompareSignedMismatch_Test),
    pub Setup: unsafe fn(*mut LoggingTest_CompareSignedMismatch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_CompareSignedMismatch_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingTest_CompareSignedMismatch_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTest_CompareSignedMismatch_Test_vtable {
        destroy: LoggingTest_CompareSignedMismatch_Test::dtor,
        delete: |p0| unsafe {
            LoggingTest_CompareSignedMismatch_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingTest_CompareSignedMismatch_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingTest_CompareSignedMismatch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_CompareSignedMismatch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let error_message = CheckEQImpl_i32_u32(14, 14, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let error_message = CheckEQImpl_i32_u32(14, 15, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const error_message,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        if !error_message.is_null() {
            <basic_string<i8>>::__Cr_dtor_8796b(error_message);
            rt::operator_delete(error_message as *mut rt::c_void);
        }
        let error_message = CheckEQImpl_i32_u32(-1, u32::MAX, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const error_message,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        if !error_message.is_null() {
            <basic_string<i8>>::__Cr_dtor_8796b(error_message);
            rt::operator_delete(error_message as *mut rt::c_void);
        }
        let error_message = CheckLTImpl_i32_u32(-1, 0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let error_message = CheckLTImpl_i32_u32(-1, u32::MAX, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        let error_message = CheckLEImpl_i32_u32(-1, 0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        let error_message = CheckLEImpl_i32_u32(55, 55, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let error_message = CheckLTImpl_i32_u32(55, 0x7FFFFF00, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let error_message = CheckLEImpl_i32_u32(55, 0x7FFFFF00, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let error_message = CheckGEImpl_u32_i32(0x7FFFFF00, 55, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        let error_message = CheckGTImpl_u32_i32(0x7FFFFF00, 55, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        let error_message = CheckGTImpl_u32_i32(u32::MAX, -1, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        let error_message = CheckGEImpl_u32_i32(0, -1, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        let error_message = CheckLTImpl_i8_u32(-1, 0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_14 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        let error_message = CheckGTImpl_usize_i32(0x7F01010101010101, 0, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_15 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        let error_message = CheckLEImpl_isize_u8(-71775015237779199, 13, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_16 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
    }
}

pub static LoggingTest_CompareSignedMismatch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_CompareSignedMismatch_Test_test_info_() {
    *LoggingTest_CompareSignedMismatch_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_72ff);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CompareSignedMismatch".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                    40,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                    40,
                ),
                unique_ptr_72ff::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_CompareSignedMismatch_Test>>(
                        TestFactoryImpl::<LoggingTest_CompareSignedMismatch_Test>::internal_new_b22c9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoggingTest_CompareSignedMismatch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareAgainstStaticConstPointer_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareAgainstStaticConstPointer_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_CompareAgainstStaticConstPointer_Test),
    pub delete: unsafe fn(*mut LoggingTest_CompareAgainstStaticConstPointer_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_CompareAgainstStaticConstPointer_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_CompareAgainstStaticConstPointer_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_CompareAgainstStaticConstPointer_Test),
    pub Setup:
        unsafe fn(*mut LoggingTest_CompareAgainstStaticConstPointer_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_CompareAgainstStaticConstPointer_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingTest_CompareAgainstStaticConstPointer_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTest_CompareAgainstStaticConstPointer_Test_vtable {
        destroy: LoggingTest_CompareAgainstStaticConstPointer_Test::dtor,
        delete: |p0| unsafe {
            LoggingTest_CompareAgainstStaticConstPointer_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingTest_CompareAgainstStaticConstPointer_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingTest_CompareAgainstStaticConstPointer_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LoggingTest_CompareAgainstStaticConstPointer_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // These used to produce link errors before http://crrev.com/2524093002.
        let error_message = CheckEQImpl_Tagged_Smi_Tagged_Smi(Smi::zero(), Smi::FromInt(17), rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const error_message,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        if !error_message.is_null() {
            <basic_string<i8>>::__Cr_dtor_8796b(error_message);
            rt::operator_delete(error_message as *mut rt::c_void);
        }
        let error_message = CheckGTImpl_i32_const_i32(0, Smi::kMinValue, rt::EMPTY.as_ptr());
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<basic_string<i8>>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"error_message".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                error_message,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static LoggingTest_CompareAgainstStaticConstPointer_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_CompareAgainstStaticConstPointer_Test_test_info_() {
    *LoggingTest_CompareAgainstStaticConstPointer_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9b3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareAgainstStaticConstPointer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                64,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                64,
            ),
            unique_ptr_9b3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_CompareAgainstStaticConstPointer_Test>>(
                    TestFactoryImpl::<LoggingTest_CompareAgainstStaticConstPointer_Test>::internal_new_b9d47(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_CompareAgainstStaticConstPointer_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn SanitizeRegexp(ret: *mut basic_string<i8>, msg: *mut basic_string<i8>) {
    let mut last_pos: usize = 0;
    loop {
        let pos = <basic_string<i8>>::find_first_of(msg, c"(){}+*".as_ptr(), last_pos);
        if pos == usize::MAX {
            break;
        }
        <basic_string<i8>>::insert(msg, pos, c"\\".as_ptr());
        last_pos = pos.wrapping_add(2);
    }
    <basic_string<i8>>::__Cr_ctor_string_ref_c350e(ret, msg);
}

pub unsafe fn FailureMessage(ret: *mut basic_string<i8>, msg: *mut basic_string<i8>) {
    {
        rt::temp!(t_1, basic_string<i8>);
        op_add_i8_char_traits_i8_allocator_i8(t_1.p(), c"# ".as_ptr(), msg);
        SanitizeRegexp(ret, t_1.live());
    }
}

pub unsafe fn FailureMessage_i8_ptr(ret: *mut basic_string<i8>, msg: *const i8, lhs: *const i8, rhs: *const i8) {
    {
        rt::temp!(t_1, basic_string<i8>);
        <basic_string<i8>>::ctor_0(t_1.p(), msg, rt::zeroed!(allocator<i8>));
        FailureMessage(ret, t_1.live());
    }
}

pub unsafe fn LongFailureMessage(ret: *mut basic_string<i8>, msg: *const i8, lhs: *const i8, rhs: *const i8) {
    FailureMessage_i8_ptr(ret, msg, lhs, rhs);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareWithDifferentSignedness_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareWithDifferentSignedness_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_CompareWithDifferentSignedness_Test),
    pub delete: unsafe fn(*mut LoggingTest_CompareWithDifferentSignedness_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_CompareWithDifferentSignedness_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_CompareWithDifferentSignedness_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_CompareWithDifferentSignedness_Test),
    pub Setup:
        unsafe fn(*mut LoggingTest_CompareWithDifferentSignedness_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_CompareWithDifferentSignedness_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingTest_CompareWithDifferentSignedness_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTest_CompareWithDifferentSignedness_Test_vtable {
        destroy: LoggingTest_CompareWithDifferentSignedness_Test::dtor,
        delete: |p0| unsafe {
            LoggingTest_CompareWithDifferentSignedness_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingTest_CompareWithDifferentSignedness_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingTest_CompareWithDifferentSignedness_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LoggingTest_CompareWithDifferentSignedness_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut i32_: i32 = 10;
        let u32_: u32 = 20;
        let i64_: isize = 30;
        let mut u64_: usize = 40;
        // All these checks should compile (!) and succeed.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(i32_.wrapping_add(10), u32_);
        rt::check!(_cmp, V8_Fatal, c"i32 + 10 == u32");
        let _cmp = CmpLTImpl_i32_usize(i32_, u64_);
        rt::check!(_cmp, V8_Fatal, c"i32 < u64");
        let _cmp = CmpLEImpl_u32_isize(u32_, i64_);
        rt::check!(_cmp, V8_Fatal, c"u32 <= i64");
        rt::check!(i32_ == 0 || i64_ != 0, V8_Fatal, c"i32 implies i64");
        rt::check!(u32_ == 0 || i64_ != 0, V8_Fatal, c"u32 implies i64");
        rt::check!(u32_ != 0 || i64_ == 0, V8_Fatal, c"!u32 implies !i64");
        // Check that the values are output correctly on error.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(i32)>::type, typename ::v8::base::pass_value_or_ref<decltype(u64)>::type>((i32), (u64)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"i32\" \" \" \">\" \" \" \"u64\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: i32 > u64".as_ptr(), c"10".as_ptr(), c"40".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 136, &raw mut gtest_dt)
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
                                LoggingTest_CompareWithDifferentSignedness_Test_TestBody_Lambda::call(
                                    &LoggingTest_CompareWithDifferentSignedness_Test_TestBody_Lambda {
                                        i32_: &raw mut i32_,
                                        u64_: &raw mut u64_,
                                    },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        136,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingTest_CompareWithDifferentSignedness_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_CompareWithDifferentSignedness_Test_test_info_() {
    *LoggingTest_CompareWithDifferentSignedness_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_32a1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareWithDifferentSignedness".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                119,
            ),
            unique_ptr_32a1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_CompareWithDifferentSignedness_Test>>(
                    TestFactoryImpl::<LoggingTest_CompareWithDifferentSignedness_Test>::internal_new_d2181(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_CompareWithDifferentSignedness_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareWithDifferentSignedness_Test_TestBody_Lambda {
    pub i32_: *mut i32,
    pub u64_: *mut usize,
}

impl LoggingTest_CompareWithDifferentSignedness_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpGTImpl_i32_usize(*(*this).i32_, *(*this).u64_);
        rt::check!(_cmp, V8_Fatal, c"i32 > u64");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareWithReferenceType_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareWithReferenceType_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_CompareWithReferenceType_Test),
    pub delete: unsafe fn(*mut LoggingTest_CompareWithReferenceType_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_CompareWithReferenceType_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_CompareWithReferenceType_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_CompareWithReferenceType_Test),
    pub Setup: unsafe fn(*mut LoggingTest_CompareWithReferenceType_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_CompareWithReferenceType_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingTest_CompareWithReferenceType_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTest_CompareWithReferenceType_Test_vtable {
        destroy: LoggingTest_CompareWithReferenceType_Test::dtor,
        delete: |p0| unsafe {
            LoggingTest_CompareWithReferenceType_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingTest_CompareWithReferenceType_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingTest_CompareWithReferenceType_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_CompareWithReferenceType_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let mut i32_: i32 = 10;
        let u32_: u32 = 20;
        let i64_: isize = 30;
        let mut u64_: usize = 40;
        // All these checks should compile (!) and succeed.
        let _cmp = base_CmpEQImpl_i32_T_443_64a3b(i32_.wrapping_add(10), u32_);
        rt::check!(_cmp, V8_Fatal, c"i32 + 10 == *&u32");
        let _cmp = CmpLTImpl_i32_usize(i32_, u64_);
        rt::check!(_cmp, V8_Fatal, c"*&i32 < u64");
        rt::check!(i32_ == 0 || i64_ != 0, V8_Fatal, c"*&i32 implies i64");
        rt::check!(i32_ == 0 || u64_ != 0, V8_Fatal, c"*&i32 implies u64");
        // Check that the values are output correctly on error.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(*&i32)>::type, typename ::v8::base::pass_value_or_ref<decltype(u64)>::type>((*&i32), (u64)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"*&i32\" \" \" \">\" \" \" \"u64\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: *&i32 > u64".as_ptr(), c"10".as_ptr(), c"40".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 154, &raw mut gtest_dt)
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
                                LoggingTest_CompareWithReferenceType_Test_TestBody_Lambda::call(
                                    &LoggingTest_CompareWithReferenceType_Test_TestBody_Lambda {
                                        i32_: &raw mut i32_,
                                        u64_: &raw mut u64_,
                                    },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        154,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingTest_CompareWithReferenceType_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_CompareWithReferenceType_Test_test_info_() {
    *LoggingTest_CompareWithReferenceType_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_72c0);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"CompareWithReferenceType".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                    139,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                    139,
                ),
                unique_ptr_72c0::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_CompareWithReferenceType_Test>>(
                        TestFactoryImpl::<LoggingTest_CompareWithReferenceType_Test>::internal_new_4d179(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoggingTest_CompareWithReferenceType_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareWithReferenceType_Test_TestBody_Lambda {
    pub i32_: *mut i32,
    pub u64_: *mut usize,
}

impl LoggingTest_CompareWithReferenceType_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpGTImpl_i32_usize(*(*this).i32_, *(*this).u64_);
        rt::check!(_cmp, V8_Fatal, c"*&i32 > u64");
    }
}

pub type TestEnum1 = u32;
pub const ONE: TestEnum1 = 0;
pub const TWO: TestEnum1 = 1;

pub type TestEnum2 = u16;
pub const FOO: TestEnum2 = 14;
pub const BAR: TestEnum2 = 5;

pub type TestEnum3 = i32;
pub mod test_enum3 {
    pub const A: i32 = 0;
    pub const B: i32 = 1;
}

pub type TestEnum4 = u8;
pub mod test_enum4 {
    pub const FIRST: u8 = 0;
    pub const SECOND: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareEnumTypes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareEnumTypes_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_CompareEnumTypes_Test),
    pub delete: unsafe fn(*mut LoggingTest_CompareEnumTypes_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_CompareEnumTypes_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_CompareEnumTypes_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_CompareEnumTypes_Test),
    pub Setup: unsafe fn(*mut LoggingTest_CompareEnumTypes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_CompareEnumTypes_Test_VTABLE: rt::Const<
    (rt::VTable<LoggingTest_CompareEnumTypes_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTest_CompareEnumTypes_Test_vtable {
        destroy: LoggingTest_CompareEnumTypes_Test::dtor,
        delete: |p0| unsafe {
            LoggingTest_CompareEnumTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingTest_CompareEnumTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingTest_CompareEnumTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_CompareEnumTypes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // All these checks should compile (!) and succeed.
        let _cmp = base_CmpEQImpl_T_T_424_d44c1(ONE, ONE);
        rt::check!(_cmp, V8_Fatal, c"ONE == ONE");
        let _cmp = CmpLTImpl_TestEnum1_TestEnum1(ONE, TWO);
        rt::check!(_cmp, V8_Fatal, c"ONE < TWO");
        let _cmp = CmpEQImpl_TestEnum2_i32(BAR, 5);
        rt::check!(_cmp, V8_Fatal, c"BAR == 5");
        let _cmp = CmpLTImpl_TestEnum2_TestEnum2(BAR, FOO);
        rt::check!(_cmp, V8_Fatal, c"BAR < FOO");
        let _cmp = base_CmpEQImpl_T_T_424_100d3(test_enum3::A, test_enum3::A);
        rt::check!(_cmp, V8_Fatal, c"TestEnum3::A == TestEnum3::A");
        let _cmp = CmpLTImpl(test_enum3::A, test_enum3::B);
        rt::check!(_cmp, V8_Fatal, c"TestEnum3::A < TestEnum3::B");
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(test_enum4::FIRST, test_enum4::FIRST);
        rt::check!(_cmp, V8_Fatal, c"TestEnum4::FIRST == TestEnum4::FIRST");
        let _cmp = CmpLTImpl_TestEnum4_TestEnum4(test_enum4::FIRST, test_enum4::SECOND);
        rt::check!(_cmp, V8_Fatal, c"TestEnum4::FIRST < TestEnum4::SECOND");
    }
}

pub static LoggingTest_CompareEnumTypes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_CompareEnumTypes_Test_test_info_() {
    *LoggingTest_CompareEnumTypes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_baf2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareEnumTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                162,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                162,
            ),
            unique_ptr_baf2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_CompareEnumTypes_Test>>(TestFactoryImpl::<
                    LoggingTest_CompareEnumTypes_Test,
                >::internal_new_061ce(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_CompareEnumTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestClass1 {
    pub _empty: u8,
}

impl TestClass1 {
    #[inline]
    pub unsafe fn op_eq(self, p1: Self) -> bool { true }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestClass2 {
    pub val_: i32,
}

impl TestClass2 {
    #[inline]
    pub unsafe fn new(val: i32) -> Self { Self { val_: val } }

    #[inline]
    pub unsafe fn op_lt(self, other: Self) -> bool { self.val_ < other.val_ }

    #[inline]
    pub unsafe fn op_eq(self, p1: TestClass1) -> bool { false }

    #[inline]
    pub unsafe fn val(self) -> i32 { self.val_ }
}

pub unsafe fn op_shl_TestClass2_ref(str_: *mut ostream, val: *const TestClass2) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_i32(op_shl_char_traits_i8_i8_ptr(str_, c"TestClass2(".as_ptr()), (*val).val()),
        c")".as_ptr(),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareClassTypes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareClassTypes_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingTest_CompareClassTypes_Test),
    pub delete: unsafe fn(*mut LoggingTest_CompareClassTypes_Test),
    pub SetUp: unsafe fn(*mut LoggingTest_CompareClassTypes_Test),
    pub TearDown: unsafe fn(*mut LoggingTest_CompareClassTypes_Test),
    pub TestBody: unsafe fn(*mut LoggingTest_CompareClassTypes_Test),
    pub Setup: unsafe fn(*mut LoggingTest_CompareClassTypes_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingTest_CompareClassTypes_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingTest_CompareClassTypes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingTest_CompareClassTypes_Test_vtable {
        destroy: LoggingTest_CompareClassTypes_Test::dtor,
        delete: |p0| unsafe {
            LoggingTest_CompareClassTypes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingTest_CompareClassTypes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingTest_CompareClassTypes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingTest_CompareClassTypes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        // All these checks should compile (!) and succeed.
        let _cmp = CmpEQImpl_TestClass1_ref_TestClass1_ref(TestClass1 { _empty: 0 }, TestClass1 { _empty: 0 });
        rt::check!(_cmp, V8_Fatal, c"TestClass1{} == TestClass1{}");
        let _cmp = CmpLTImpl_TestClass2_ref_TestClass2_ref(TestClass2::new(2), TestClass2::new(7));
        rt::check!(_cmp, V8_Fatal, c"TestClass2{2} < TestClass2{7}");
        // Check that the values are output correctly on error.
        // TestClass1 is unprintable, so no values are output.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type>((TestClass1{}), (TestClass1{})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass1{}\" \" \" \"!=\" \" \" \"TestClass1{}\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage(t_2.p(), {
                                <basic_string<i8>>::ctor_0(t_3.p(), c"Check failed: TestClass1{} != TestClass1{}".as_ptr(), rt::zeroed!(allocator<i8>));
                                t_3.live()
                            });
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 201, &raw mut gtest_dt)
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
                                LoggingTest_CompareClassTypes_Test_TestBody_Lambda_199::call(
                                    &LoggingTest_CompareClassTypes_Test_TestBody_Lambda_199 { _empty: 0 },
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
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        201,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
            break;
        }
        // TestClass2 is printable.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpLTImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass2{4})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass2{3})>::type>((TestClass2{4}), (TestClass2{3})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass2{4}\" \" \" \"<\" \" \" \"TestClass2{3}\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_7.p(), {
                            FailureMessage_i8_ptr(t_8.p(), c"Check failed: TestClass2{4} < TestClass2{3}".as_ptr(), c"TestClass2(4)".as_ptr(), c"TestClass2(3)".as_ptr());
                            t_8.live()
                        });
                        t_7.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 206, &raw mut gtest_dt)
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingTest_CompareClassTypes_Test_TestBody_Lambda_203::call(
                                    &LoggingTest_CompareClassTypes_Test_TestBody_Lambda_203 { _empty: 0 },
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
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        206,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
                return;
            }
            break;
        }
        // Printable vs unprintable.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_13, basic_string<i8>);
                    rt::temp!(t_12, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestClass2{0})>::type, typename ::v8::base::pass_value_or_ref<decltype(TestClass1{})>::type>((TestClass2{0}), (TestClass1{})); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestClass2{0}\" \" \" \"==\" \" \" \"TestClass1{}\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_12.p(), {
                            FailureMessage_i8_ptr(t_13.p(), c"Check failed: TestClass2{0} == TestClass1{}".as_ptr(), c"TestClass2(0)".as_ptr(), c"<unprintable>".as_ptr());
                            t_13.live()
                        });
                        t_12.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 211, &raw mut gtest_dt)
                } {
                    jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_3 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 3;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_3 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingTest_CompareClassTypes_Test_TestBody_Lambda_208::call(
                                    &LoggingTest_CompareClassTypes_Test_TestBody_Lambda_208 { _empty: 0 },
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
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        211,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingTest_CompareClassTypes_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingTest_CompareClassTypes_Test_test_info_() {
    *LoggingTest_CompareClassTypes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4d70);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CompareClassTypes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                192,
            ),
            unique_ptr_4d70::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingTest_CompareClassTypes_Test>>(TestFactoryImpl::<
                    LoggingTest_CompareClassTypes_Test,
                >::internal_new_47c9a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingTest_CompareClassTypes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareClassTypes_Test_TestBody_Lambda_199 {
    pub _empty: u8,
}

impl LoggingTest_CompareClassTypes_Test_TestBody_Lambda_199 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpNEImpl_TestClass1_ref_TestClass1_ref(TestClass1 { _empty: 0 }, TestClass1 { _empty: 0 });
        rt::check!(_cmp, V8_Fatal, c"TestClass1{} != TestClass1{}");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareClassTypes_Test_TestBody_Lambda_203 {
    pub _empty: u8,
}

impl LoggingTest_CompareClassTypes_Test_TestBody_Lambda_203 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpLTImpl_TestClass2_ref_TestClass2_ref(TestClass2::new(4), TestClass2::new(3));
        rt::check!(_cmp, V8_Fatal, c"TestClass2{4} < TestClass2{3}");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingTest_CompareClassTypes_Test_TestBody_Lambda_208 {
    pub _empty: u8,
}

impl LoggingTest_CompareClassTypes_Test_TestBody_Lambda_208 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpEQImpl_TestClass2_ref_TestClass1_ref(TestClass2::new(0), TestClass1 { _empty: 0 });
        rt::check!(_cmp, V8_Fatal, c"TestClass2{0} == TestClass1{}");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumValues_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumValues_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_OutputEnumValues_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_OutputEnumValues_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_OutputEnumValues_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_OutputEnumValues_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_OutputEnumValues_Test),
    pub Setup: unsafe fn(*mut LoggingDeathTest_OutputEnumValues_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_OutputEnumValues_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTest_OutputEnumValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTest_OutputEnumValues_Test_vtable {
        destroy: LoggingDeathTest_OutputEnumValues_Test::dtor,
        delete: |p0| unsafe {
            LoggingDeathTest_OutputEnumValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingDeathTest_OutputEnumValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingDeathTest_OutputEnumValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingDeathTest_OutputEnumValues_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(ONE)>::type, typename ::v8::base::pass_value_or_ref<decltype(TWO)>::type>((ONE), (TWO)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"ONE\" \" \" \"==\" \" \" \"TWO\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: ONE == TWO".as_ptr(), c"0".as_ptr(), c"1".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 217, &raw mut gtest_dt)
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
                                LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_215::call(
                                    &LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_215 { _empty: 0 },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        217,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(BAR)>::type, typename ::v8::base::pass_value_or_ref<decltype(2 + 3)>::type>((BAR), (2 + 3)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"BAR\" \" \" \"!=\" \" \" \"2 + 3\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_6.p(), {
                            FailureMessage_i8_ptr(t_7.p(), c"Check failed: BAR != 2 + 3".as_ptr(), c"5".as_ptr(), c"5".as_ptr());
                            t_7.live()
                        });
                        t_6.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 220, &raw mut gtest_dt)
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_218::call(
                                    &LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_218 { _empty: 0 },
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
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        220,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum3::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum3::B)>::type>((TestEnum3::A), (TestEnum3::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum3::A\" \" \" \"==\" \" \" \"TestEnum3::B\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_11.p(), {
                            FailureMessage_i8_ptr(t_12.p(), c"Check failed: TestEnum3::A == TestEnum3::B".as_ptr(), c"0".as_ptr(), c"1".as_ptr());
                            t_12.live()
                        });
                        t_11.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 223, &raw mut gtest_dt)
                } {
                    jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_3 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 3;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_3 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_221::call(
                                    &LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_221 { _empty: 0 },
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
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        223,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_17, basic_string<i8>);
                    rt::temp!(t_16, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum4::FIRST)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum4::SECOND)>::type>((TestEnum4::FIRST), (TestEnum4::SECOND)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum4::FIRST\" \" \" \">=\" \" \" \"TestEnum4::SECOND\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_16.p(), {
                            FailureMessage_i8_ptr(t_17.p(), c"Check failed: TestEnum4::FIRST >= TestEnum4::SECOND".as_ptr(), c"0".as_ptr(), c"1".as_ptr());
                            t_17.live()
                        });
                        t_16.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 227, &raw mut gtest_dt)
                } {
                    jump = 4;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_4 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 4;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_4 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_224::call(
                                    &LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_224 { _empty: 0 },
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
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        227,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_OutputEnumValues_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_OutputEnumValues_Test_test_info_() {
    *LoggingDeathTest_OutputEnumValues_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6408);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"OutputEnumValues".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                    214,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                    214,
                ),
                unique_ptr_6408::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_OutputEnumValues_Test>>(
                        TestFactoryImpl::<LoggingDeathTest_OutputEnumValues_Test>::internal_new_affd3(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoggingDeathTest_OutputEnumValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_215 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_215 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_d44c1(ONE, TWO);
        rt::check!(_cmp, V8_Fatal, c"ONE == TWO");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_218 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_218 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpNEImpl_TestEnum2_i32(BAR, 2 + 3);
        rt::check!(_cmp, V8_Fatal, c"BAR != 2 + 3");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_221 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_221 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_100d3(test_enum3::A, test_enum3::B);
        rt::check!(_cmp, V8_Fatal, c"TestEnum3::A == TestEnum3::B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_224 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputEnumValues_Test_TestBody_Lambda_224 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpGEImpl(test_enum4::FIRST, test_enum4::SECOND);
        rt::check!(_cmp, V8_Fatal, c"TestEnum4::FIRST >= TestEnum4::SECOND");
    }
}

pub type TestEnum5 = u32;
pub const TEST_A: TestEnum5 = 0;
pub const TEST_B: TestEnum5 = 1;

pub type TestEnum6 = i32;
pub mod test_enum6 {
    pub const TEST_C: i32 = 0;
    pub const TEST_D: i32 = 1;
}

pub unsafe fn op_shl(str_: *mut ostream, val: TestEnum5) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        str_,
        if val == TEST_A { c"A".as_ptr() as *const [i8; 2] } else { c"B".as_ptr() as *const [i8; 2] } as *const i8,
    )
}

pub unsafe fn op_shl_TestEnum6(str_: *mut ostream, val: TestEnum6) {
    op_shl_char_traits_i8_i8_ptr(
        str_,
        if val == test_enum6::TEST_C { c"C".as_ptr() as *const [i8; 2] } else { c"D".as_ptr() as *const [i8; 2] }
            as *const i8,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumWithOutputOperator_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumWithOutputOperator_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_OutputEnumWithOutputOperator_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_OutputEnumWithOutputOperator_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_OutputEnumWithOutputOperator_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_OutputEnumWithOutputOperator_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_OutputEnumWithOutputOperator_Test),
    pub Setup:
        unsafe fn(*mut LoggingDeathTest_OutputEnumWithOutputOperator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_OutputEnumWithOutputOperator_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTest_OutputEnumWithOutputOperator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTest_OutputEnumWithOutputOperator_Test_vtable {
        destroy: LoggingDeathTest_OutputEnumWithOutputOperator_Test::dtor,
        delete: |p0| unsafe {
            LoggingDeathTest_OutputEnumWithOutputOperator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingDeathTest_OutputEnumWithOutputOperator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingDeathTest_OutputEnumWithOutputOperator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LoggingDeathTest_OutputEnumWithOutputOperator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TEST_A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TEST_B)>::type>((TEST_A), (TEST_B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TEST_A\" \" \" \"==\" \" \" \"TEST_B\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: TEST_A == TEST_B".as_ptr(), c"A (0)".as_ptr(), c"B (1)".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 242, &raw mut gtest_dt)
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
                                LoggingDeathTest_OutputEnumWithOutputOperator_Test_TestBody_Lambda_240::call(
                                    &LoggingDeathTest_OutputEnumWithOutputOperator_Test_TestBody_Lambda_240 {
                                        _empty: 0,
                                    },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        242,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum6::TEST_C)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum6::TEST_D)>::type>((TestEnum6::TEST_C), (TestEnum6::TEST_D)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum6::TEST_C\" \" \" \">=\" \" \" \"TestEnum6::TEST_D\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_6.p(), {
                            FailureMessage_i8_ptr(t_7.p(), c"Check failed: TestEnum6::TEST_C >= TestEnum6::TEST_D".as_ptr(), c"C (0)".as_ptr(), c"D (1)".as_ptr());
                            t_7.live()
                        });
                        t_6.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 246, &raw mut gtest_dt)
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingDeathTest_OutputEnumWithOutputOperator_Test_TestBody_Lambda_243::call(
                                    &LoggingDeathTest_OutputEnumWithOutputOperator_Test_TestBody_Lambda_243 {
                                        _empty: 0,
                                    },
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
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        246,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_OutputEnumWithOutputOperator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_OutputEnumWithOutputOperator_Test_test_info_() {
    *LoggingDeathTest_OutputEnumWithOutputOperator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bdf7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OutputEnumWithOutputOperator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                239,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                239,
            ),
            unique_ptr_bdf7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_OutputEnumWithOutputOperator_Test>>(
                    TestFactoryImpl::<LoggingDeathTest_OutputEnumWithOutputOperator_Test>::internal_new_da1dd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTest_OutputEnumWithOutputOperator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumWithOutputOperator_Test_TestBody_Lambda_240 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputEnumWithOutputOperator_Test_TestBody_Lambda_240 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_d44c1(TEST_A, TEST_B);
        rt::check!(_cmp, V8_Fatal, c"TEST_A == TEST_B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputEnumWithOutputOperator_Test_TestBody_Lambda_243 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputEnumWithOutputOperator_Test_TestBody_Lambda_243 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpGEImpl_TestEnum6_TestEnum6(test_enum6::TEST_C, test_enum6::TEST_D);
        rt::check!(_cmp, V8_Fatal, c"TestEnum6::TEST_C >= TestEnum6::TEST_D");
    }
}

pub type TestEnum7 = u8;
pub const A: TestEnum7 = 2;
pub const B: TestEnum7 = 7;

pub type TestEnum8 = i8;
pub mod test_enum8 {
    pub const A: i8 = 0;
    pub const B: i8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputSingleCharEnum_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputSingleCharEnum_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_OutputSingleCharEnum_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_OutputSingleCharEnum_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_OutputSingleCharEnum_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_OutputSingleCharEnum_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_OutputSingleCharEnum_Test),
    pub Setup: unsafe fn(*mut LoggingDeathTest_OutputSingleCharEnum_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_OutputSingleCharEnum_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTest_OutputSingleCharEnum_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTest_OutputSingleCharEnum_Test_vtable {
        destroy: LoggingDeathTest_OutputSingleCharEnum_Test::dtor,
        delete: |p0| unsafe {
            LoggingDeathTest_OutputSingleCharEnum_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingDeathTest_OutputSingleCharEnum_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingDeathTest_OutputSingleCharEnum_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingDeathTest_OutputSingleCharEnum_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::B)>::type>((TestEnum7::A), (TestEnum7::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum7::A\" \" \" \"==\" \" \" \"TestEnum7::B\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: TestEnum7::A == TestEnum7::B".as_ptr(), c"2".as_ptr(), c"7".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 255, &raw mut gtest_dt)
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
                                LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_253::call(
                                    &LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_253 { _empty: 0 },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        255,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpGTImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum7::B)>::type>((TestEnum7::A), (TestEnum7::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum7::A\" \" \" \">\" \" \" \"TestEnum7::B\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_6.p(), {
                            FailureMessage_i8_ptr(t_7.p(), c"Check failed: TestEnum7::A > TestEnum7::B".as_ptr(), c"2".as_ptr(), c"7".as_ptr());
                            t_7.live()
                        });
                        t_6.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 258, &raw mut gtest_dt)
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_256::call(
                                    &LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_256 { _empty: 0 },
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
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        258,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpGEImpl< typename ::v8::base::pass_value_or_ref<decltype(TestEnum8::A)>::type, typename ::v8::base::pass_value_or_ref<decltype(TestEnum8::B)>::type>((TestEnum8::A), (TestEnum8::B)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"TestEnum8::A\" \" \" \">=\" \" \" \"TestEnum8::B\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_11.p(), {
                            FailureMessage_i8_ptr(t_12.p(), c"Check failed: TestEnum8::A >= TestEnum8::B".as_ptr(), c"0".as_ptr(), c"1".as_ptr());
                            t_12.live()
                        });
                        t_11.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 261, &raw mut gtest_dt)
                } {
                    jump = 3;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_3 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 3;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_3 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_259::call(
                                    &LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_259 { _empty: 0 },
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
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        261,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_OutputSingleCharEnum_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_OutputSingleCharEnum_Test_test_info_() {
    *LoggingDeathTest_OutputSingleCharEnum_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a074);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"OutputSingleCharEnum".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                252,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                252,
            ),
            unique_ptr_a074::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_OutputSingleCharEnum_Test>>(
                    TestFactoryImpl::<LoggingDeathTest_OutputSingleCharEnum_Test>::internal_new_6a832(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTest_OutputSingleCharEnum_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_253 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_253 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = base_CmpEQImpl_T_T_424_2e9a3(A, B);
        rt::check!(_cmp, V8_Fatal, c"TestEnum7::A == TestEnum7::B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_256 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_256 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpGTImpl_TestEnum7_TestEnum7(A, B);
        rt::check!(_cmp, V8_Fatal, c"TestEnum7::A > TestEnum7::B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_259 {
    pub _empty: u8,
}

impl LoggingDeathTest_OutputSingleCharEnum_Test_TestBody_Lambda_259 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpGEImpl_TestEnum8_TestEnum8(test_enum8::A, test_enum8::B);
        rt::check!(_cmp, V8_Fatal, c"TestEnum8::A >= TestEnum8::B");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputLongValues_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputLongValues_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_OutputLongValues_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_OutputLongValues_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_OutputLongValues_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_OutputLongValues_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_OutputLongValues_Test),
    pub Setup: unsafe fn(*mut LoggingDeathTest_OutputLongValues_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_OutputLongValues_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTest_OutputLongValues_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTest_OutputLongValues_Test_vtable {
        destroy: LoggingDeathTest_OutputLongValues_Test::dtor,
        delete: |p0| unsafe {
            LoggingDeathTest_OutputLongValues_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingDeathTest_OutputLongValues_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingDeathTest_OutputLongValues_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingDeathTest_OutputLongValues_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        let kMaxInlineLength: usize = 50; // see logging.h
        rt::local!(str1, basic_string<i8>);
        <basic_string<i8>>::ctor(str1);
        let _str1 = rt::guard(str1);
        while <basic_string<i8>>::__Cr_length_const_f9999(str1) < kMaxInlineLength {
            <basic_string<i8>>::push_back(
                str1,
                (b'a' as usize).wrapping_add(<basic_string<i8>>::__Cr_length_const_f9999(str1) % 26) as i8,
            );
        }
        rt::local!(str2, basic_string<i8>);
        <basic_string<i8>>::ctor_0(str2, c"abc".as_ptr(), rt::zeroed!(allocator<i8>));
        let _str2 = rt::guard(str2);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(str1)>::type, typename ::v8::base::pass_value_or_ref<decltype(str2)>::type>((str1), (str2)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"str1\" \" \" \"==\" \" \" \"str2\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: str1 == str2".as_ptr(), c"abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwx".as_ptr(), c"abc".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 275, &raw mut gtest_dt)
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
                                LoggingDeathTest_OutputLongValues_Test_TestBody_Lambda_271::call(
                                    &LoggingDeathTest_OutputLongValues_Test_TestBody_Lambda_271 { str1, str2 },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        275,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
        <basic_string<i8>>::push_back(str1, b'X' as i8);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(str1)>::type, typename ::v8::base::pass_value_or_ref<decltype(str2)>::type>((str1), (str2)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"str1\" \" \" \"==\" \" \" \"str2\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_6.p(), {
                            LongFailureMessage(t_7.p(), c"Check failed: str1 == str2".as_ptr(), c"abcdefghijklmnopqrstuvwxyzabcdefghijklmnopqrstuvwxX".as_ptr(), c"abc".as_ptr());
                            t_7.live()
                        });
                        t_6.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 281, &raw mut gtest_dt)
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                LoggingDeathTest_OutputLongValues_Test_TestBody_Lambda_277::call(
                                    &LoggingDeathTest_OutputLongValues_Test_TestBody_Lambda_277 { str1, str2 },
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
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        281,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_OutputLongValues_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_OutputLongValues_Test_test_info_() {
    *LoggingDeathTest_OutputLongValues_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_dfb6);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"OutputLongValues".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                    264,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                    264,
                ),
                unique_ptr_dfb6::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_OutputLongValues_Test>>(
                        TestFactoryImpl::<LoggingDeathTest_OutputLongValues_Test>::internal_new_d3658(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LoggingDeathTest_OutputLongValues_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputLongValues_Test_TestBody_Lambda_271 {
    pub str1: *mut basic_string<i8>,
    pub str2: *mut basic_string<i8>,
}

impl LoggingDeathTest_OutputLongValues_Test_TestBody_Lambda_271 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpEQImpl_string_ref_string_ref((*this).str1, (*this).str2);
        rt::check!(_cmp, V8_Fatal, c"str1 == str2");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_OutputLongValues_Test_TestBody_Lambda_277 {
    pub str1: *mut basic_string<i8>,
    pub str2: *mut basic_string<i8>,
}

impl LoggingDeathTest_OutputLongValues_Test_TestBody_Lambda_277 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpEQImpl_string_ref_string_ref((*this).str1, (*this).str2);
        rt::check!(_cmp, V8_Fatal, c"str1 == str2");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_FatalKills_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_FatalKills_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_FatalKills_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_FatalKills_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_FatalKills_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_FatalKills_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_FatalKills_Test),
    pub Setup: unsafe fn(*mut LoggingDeathTest_FatalKills_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_FatalKills_Test_VTABLE: rt::Const<(rt::VTable<LoggingDeathTest_FatalKills_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingDeathTest_FatalKills_Test_vtable {
            destroy: LoggingDeathTest_FatalKills_Test::dtor,
            delete: |p0| unsafe {
                LoggingDeathTest_FatalKills_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoggingDeathTest_FatalKills_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoggingDeathTest_FatalKills_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingDeathTest_FatalKills_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"V8_Fatal(\"Dread pirate\")".as_ptr(),
                        {
                            MakeDeathTestMatcher_string_ref(t_1.p(), {
                                FailureMessage(t_2.p(), {
                                    <basic_string<i8>>::ctor_0(
                                        t_3.p(),
                                        c"Dread pirate".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t_3.live()
                                });
                                t_2.live()
                            });
                            t_1.live()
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
                                rt::fatal!(V8_Fatal, c"Dread pirate");
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        286,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_FatalKills_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_FatalKills_Test_test_info_() {
    *LoggingDeathTest_FatalKills_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d09e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FatalKills".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                284,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                284,
            ),
            unique_ptr_d09e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_FatalKills_Test>>(TestFactoryImpl::<
                    LoggingDeathTest_FatalKills_Test,
                >::internal_new_3d690(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTest_FatalKills_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test),
    pub Setup:
        unsafe fn(*mut LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test_vtable {
        destroy: LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test::dtor,
        delete: |p0| unsafe {
            LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // DCHECK should be non-fatal if DEBUG is undefined.
    }
}

pub static LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test_test_info_() {
    *LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f2f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DcheckIsOnlyFatalInDebug".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                289,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                289,
            ),
            unique_ptr_f2f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test>>(
                    TestFactoryImpl::<LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test>::internal_new_f435a(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTest_DcheckIsOnlyFatalInDebug_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub unsafe fn DcheckOverrideFunction(p1: *const i8, p2: i32, p3: *const i8) {}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_V8_DcheckCanBeOverridden_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_V8_DcheckCanBeOverridden_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_V8_DcheckCanBeOverridden_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_V8_DcheckCanBeOverridden_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_V8_DcheckCanBeOverridden_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_V8_DcheckCanBeOverridden_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_V8_DcheckCanBeOverridden_Test),
    pub Setup:
        unsafe fn(*mut LoggingDeathTest_V8_DcheckCanBeOverridden_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_V8_DcheckCanBeOverridden_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTest_V8_DcheckCanBeOverridden_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTest_V8_DcheckCanBeOverridden_Test_vtable {
        destroy: LoggingDeathTest_V8_DcheckCanBeOverridden_Test::dtor,
        delete: |p0| unsafe {
            LoggingDeathTest_V8_DcheckCanBeOverridden_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingDeathTest_V8_DcheckCanBeOverridden_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingDeathTest_V8_DcheckCanBeOverridden_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LoggingDeathTest_V8_DcheckCanBeOverridden_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        // Default DCHECK state should be fatal.
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(
                        c"V8_Dcheck(\"Dread pirate\")".as_ptr(),
                        {
                            MakeDeathTestMatcher(t_1.p(), c"Dread pirate".as_ptr());
                            t_1.live()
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
                                V8_Dcheck(c"Dread pirate".as_ptr());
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
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        305,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
                return;
            }
            break;
        }
        loop {
            if jump == 0 && AlwaysTrue() {
                // This should be non-fatal.
                // Restore default behavior, and assert on lethality.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_5, Matcher_string_ref);
                    !DeathTest::Create(c"{ v8::base::SetDcheckFunction(&DcheckOverrideFunction); V8_Dcheck(\"I'm a benign teapot.\"); v8::base::SetDcheckFunction(nullptr); V8_Dcheck(\"Dread pirate\"); }".as_ptr(), {
                        MakeDeathTestMatcher(t_5.p(), c"Dread pirate".as_ptr());
                        t_5.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 317, &raw mut gtest_dt)
                } {
                    jump = 2;
                    continue;
                }
                if !gtest_dt.is_null() {
                    let _gtest_dt_ptr_2 = rt::scoped(unique_ptr_DeathTest::new_165(gtest_dt));
                    match ((**(gtest_dt as *const *const DeathTest_vtable)).AssumeRole)(gtest_dt) {
                        DeathTest::OVERSEE_TEST => {
                            if !DeathTestImpl::Passed(
                                gtest_dt as *mut DeathTestImpl,
                                ExitedUnsuccessfully(ForkingDeathTest::Wait(gtest_dt as *mut ForkingDeathTest)),
                            ) {
                                jump = 2;
                                continue;
                            }
                        }
                        DeathTest::EXECUTE_TEST => {
                            let _gtest_sentinel_2 = rt::scoped(DeathTest_ReturnSentinel::new(gtest_dt));
                            if AlwaysTrue() {
                                SetDcheckFunction(Some(DcheckOverrideFunction));
                                V8_Dcheck(c"I'm a benign teapot.".as_ptr());
                                SetDcheckFunction(None);
                                V8_Dcheck(c"Dread pirate".as_ptr());
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_6, Message);
                    rt::temp!(t_8, AssertHelper);
                    Message::ctor(t_6.p());
                    let a_7 = t_6.live() as *const Message;
                    AssertHelper::ctor(
                        t_8.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        317,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_V8_DcheckCanBeOverridden_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_V8_DcheckCanBeOverridden_Test_test_info_() {
    *LoggingDeathTest_V8_DcheckCanBeOverridden_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_90ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"V8_DcheckCanBeOverridden".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                302,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                302,
            ),
            unique_ptr_90ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_V8_DcheckCanBeOverridden_Test>>(
                    TestFactoryImpl::<LoggingDeathTest_V8_DcheckCanBeOverridden_Test>::internal_new_d9d74(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTest_V8_DcheckCanBeOverridden_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_CheckChars_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_CheckChars_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_CheckChars_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_CheckChars_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_CheckChars_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_CheckChars_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_CheckChars_Test),
    pub Setup: unsafe fn(*mut LoggingDeathTest_CheckChars_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_CheckChars_Test_VTABLE: rt::Const<(rt::VTable<LoggingDeathTest_CheckChars_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoggingDeathTest_CheckChars_Test_vtable {
            destroy: LoggingDeathTest_CheckChars_Test::dtor,
            delete: |p0| unsafe {
                LoggingDeathTest_CheckChars_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LoggingDeathTest_CheckChars_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LoggingDeathTest_CheckChars_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingDeathTest_CheckChars_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype('a')>::type, typename ::v8::base::pass_value_or_ref<decltype('b')>::type>(('a'), ('b')); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"'a'\" \" \" \"==\" \" \" \"'b'\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: 'a' == 'b'".as_ptr(), c"'97'".as_ptr(), c"'98'".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 359, &raw mut gtest_dt)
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
                                LoggingDeathTest_CheckChars_Test_TestBody_Lambda::call(
                                    &LoggingDeathTest_CheckChars_Test_TestBody_Lambda { _empty: 0 },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        359,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_CheckChars_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_CheckChars_Test_test_info_() {
    *LoggingDeathTest_CheckChars_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3918);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CheckChars".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                356,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                356,
            ),
            unique_ptr_3918::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_CheckChars_Test>>(TestFactoryImpl::<
                    LoggingDeathTest_CheckChars_Test,
                >::internal_new_79609(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTest_CheckChars_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_CheckChars_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl LoggingDeathTest_CheckChars_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpEQImpl_i8_i8(b'a' as i8, b'b' as i8);
        rt::check!(_cmp, V8_Fatal, c"'a' == 'b'");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_Collections_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_Collections_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_Collections_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_Collections_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_Collections_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_Collections_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_Collections_Test),
    pub Setup: unsafe fn(*mut LoggingDeathTest_Collections_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_Collections_Test_VTABLE: rt::Const<
    (rt::VTable<LoggingDeathTest_Collections_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTest_Collections_Test_vtable {
        destroy: LoggingDeathTest_Collections_Test::dtor,
        delete: |p0| unsafe {
            LoggingDeathTest_Collections_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingDeathTest_Collections_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingDeathTest_Collections_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const LoggingDeathTest_Collections_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(listA, vector_i32);
        vector_i32::__Cr_ctor_T_494ed(
            listA,
            initializer_list::<i32> { __begin_: &[1i32] as *const [i32; 1] as *const i32, __size_: 1 },
        );
        let _listA = rt::guard(listA);
        rt::local!(listB, vector_i32);
        vector_i32::__Cr_ctor_T_494ed(
            listB,
            initializer_list::<i32> { __begin_: &[1i32, 2] as *const [i32; 2] as *const i32, __size_: 2 },
        );
        let _listB = rt::guard(listB);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpEQImpl< typename ::v8::base::pass_value_or_ref<decltype(listA)>::type, typename ::v8::base::pass_value_or_ref<decltype(listB)>::type>((listA), (listB)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"listA\" \" \" \"==\" \" \" \"listB\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: listA == listB".as_ptr(), c"1 element: {1}".as_ptr(), c"2 elements: {1,2}".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 369, &raw mut gtest_dt)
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
                                LoggingDeathTest_Collections_Test_TestBody_Lambda::call(
                                    &LoggingDeathTest_Collections_Test_TestBody_Lambda { listA, listB },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        369,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_Collections_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_Collections_Test_test_info_() {
    *LoggingDeathTest_Collections_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a0c5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Collections".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                362,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                362,
            ),
            unique_ptr_a0c5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_Collections_Test>>(TestFactoryImpl::<
                    LoggingDeathTest_Collections_Test,
                >::internal_new_e84ba(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTest_Collections_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_Collections_Test_TestBody_Lambda {
    pub listA: *mut vector_i32,
    pub listB: *mut vector_i32,
}

impl LoggingDeathTest_Collections_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpEQImpl_vector_i32_ref_vector_i32_ref((*this).listA, (*this).listB);
        rt::check!(_cmp, V8_Fatal, c"listA == listB");
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_CollectionsOfUnprintable_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_CollectionsOfUnprintable_Test_vtable {
    pub destroy: unsafe fn(*mut LoggingDeathTest_CollectionsOfUnprintable_Test),
    pub delete: unsafe fn(*mut LoggingDeathTest_CollectionsOfUnprintable_Test),
    pub SetUp: unsafe fn(*mut LoggingDeathTest_CollectionsOfUnprintable_Test),
    pub TearDown: unsafe fn(*mut LoggingDeathTest_CollectionsOfUnprintable_Test),
    pub TestBody: unsafe fn(*mut LoggingDeathTest_CollectionsOfUnprintable_Test),
    pub Setup:
        unsafe fn(*mut LoggingDeathTest_CollectionsOfUnprintable_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LoggingDeathTest_CollectionsOfUnprintable_Test_VTABLE: rt::Const<(
    rt::VTable<LoggingDeathTest_CollectionsOfUnprintable_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoggingDeathTest_CollectionsOfUnprintable_Test_vtable {
        destroy: LoggingDeathTest_CollectionsOfUnprintable_Test::dtor,
        delete: |p0| unsafe {
            LoggingDeathTest_CollectionsOfUnprintable_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LoggingDeathTest_CollectionsOfUnprintable_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LoggingDeathTest_CollectionsOfUnprintable_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const LoggingDeathTest_CollectionsOfUnprintable_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        rt::local!(list, vector_TestClass1);
        vector_TestClass1::__Cr_ctor_usize_7e17f(list, 1);
        let _list = rt::guard(list);
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"([&] { do { bool _cmp = ::v8::base::CmpNEImpl< typename ::v8::base::pass_value_or_ref<decltype(list)>::type, typename ::v8::base::pass_value_or_ref<decltype(list)>::type>((list), (list)); do { if ((__builtin_expect(!!(!(_cmp)), 0))) { V8_Fatal(\"Check failed: %s.\", \"list\" \" \" \"!=\" \" \" \"list\"); } } while (false); } while (false); })()".as_ptr(), {
                        MakeDeathTestMatcher_string_ref(t_1.p(), {
                            FailureMessage_i8_ptr(t_2.p(), c"Check failed: list != list".as_ptr(), c"1 element".as_ptr(), c"1 element".as_ptr());
                            t_2.live()
                        });
                        t_1.live()
                    }, c"../../test/unittests/base/logging-unittest.cc".as_ptr(), 377, &raw mut gtest_dt)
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
                                LoggingDeathTest_CollectionsOfUnprintable_Test_TestBody_Lambda::call(
                                    &LoggingDeathTest_CollectionsOfUnprintable_Test_TestBody_Lambda { list },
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
                    rt::temp!(t_3, Message);
                    rt::temp!(t_5, AssertHelper);
                    Message::ctor(t_3.p());
                    let a_4 = t_3.live() as *const Message;
                    AssertHelper::ctor(
                        t_5.p(),
                        TestPartResult::kFatalFailure,
                        c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                        377,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_5.live(), a_4);
                }
                return;
            }
            break;
        }
    }
}

pub static LoggingDeathTest_CollectionsOfUnprintable_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LoggingDeathTest_CollectionsOfUnprintable_Test_test_info_() {
    *LoggingDeathTest_CollectionsOfUnprintable_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d973_bd973);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LoggingDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CollectionsOfUnprintable".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                372,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/logging-unittest.cc".as_ptr(),
                372,
            ),
            __Cr_unique_ptr_d973_bd973::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LoggingDeathTest_CollectionsOfUnprintable_Test>>(
                    TestFactoryImpl::<LoggingDeathTest_CollectionsOfUnprintable_Test>::internal_new_1907c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoggingDeathTest_CollectionsOfUnprintable_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoggingDeathTest_CollectionsOfUnprintable_Test_TestBody_Lambda {
    pub list: *mut vector_TestClass1,
}

impl LoggingDeathTest_CollectionsOfUnprintable_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        let _cmp = CmpNEImpl_cd54((*this).list, (*this).list);
        rt::check!(_cmp, V8_Fatal, c"list != list");
    }
}
