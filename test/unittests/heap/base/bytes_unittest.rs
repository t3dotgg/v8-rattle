// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/bytes-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_546d_8546d, make_unique_T_712, unique_ptr_663b, unique_ptr_79ea, unique_ptr_80b2, unique_ptr_82f9,
    unique_ptr_a98a, unique_ptr_bc02, unique_ptr_d039, unique_ptr_e660, unique_ptr_ea5b,
};
use crate::lib::__optional::nullopt_t::{nullopt, nullopt_};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::string::basic_string;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::ring_buffer::{RingBuffer, kSize};
use crate::src::heap::base::bytes::{AverageSpeed, BytesAndDuration, SmoothedBytesAndDuration};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperFloatingPointEQ_f64, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_MakeBytesAndDuration_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_MakeBytesAndDuration_Test_vtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTest_MakeBytesAndDuration_Test),
    pub delete: unsafe fn(*mut BytesAndDurationTest_MakeBytesAndDuration_Test),
    pub SetUp: unsafe fn(*mut BytesAndDurationTest_MakeBytesAndDuration_Test),
    pub TearDown: unsafe fn(*mut BytesAndDurationTest_MakeBytesAndDuration_Test),
    pub TestBody: unsafe fn(*mut BytesAndDurationTest_MakeBytesAndDuration_Test),
    pub Setup:
        unsafe fn(*mut BytesAndDurationTest_MakeBytesAndDuration_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytesAndDurationTest_MakeBytesAndDuration_Test_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTest_MakeBytesAndDuration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTest_MakeBytesAndDuration_Test_vtable {
        destroy: BytesAndDurationTest_MakeBytesAndDuration_Test::dtor,
        delete: |p0| unsafe {
            BytesAndDurationTest_MakeBytesAndDuration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytesAndDurationTest_MakeBytesAndDuration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytesAndDurationTest_MakeBytesAndDuration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const BytesAndDurationTest_MakeBytesAndDuration_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let bad = BytesAndDuration::new_usize(17, TimeDelta::FromMilliseconds(35));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"bad.bytes".as_ptr(),
                c"17u".as_ptr(),
                &raw const bad.bytes,
                &17,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_isize_i32(
                &raw mut gtest_ar,
                c"bad.duration.InMilliseconds()".as_ptr(),
                c"35".as_ptr(),
                &TimeDelta::InMilliseconds(&raw const bad.duration),
                &35,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static BytesAndDurationTest_MakeBytesAndDuration_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytesAndDurationTest_MakeBytesAndDuration_Test_test_info_() {
    *BytesAndDurationTest_MakeBytesAndDuration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_82f9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MakeBytesAndDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    13,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                13,
            ),
            unique_ptr_82f9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytesAndDurationTest_MakeBytesAndDuration_Test>>(
                    TestFactoryImpl::<BytesAndDurationTest_MakeBytesAndDuration_Test>::internal_new_77d05(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTest_MakeBytesAndDuration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_InitialAsAverage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_InitialAsAverage_Test_vtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTest_InitialAsAverage_Test),
    pub delete: unsafe fn(*mut BytesAndDurationTest_InitialAsAverage_Test),
    pub SetUp: unsafe fn(*mut BytesAndDurationTest_InitialAsAverage_Test),
    pub TearDown: unsafe fn(*mut BytesAndDurationTest_InitialAsAverage_Test),
    pub TestBody: unsafe fn(*mut BytesAndDurationTest_InitialAsAverage_Test),
    pub Setup: unsafe fn(*mut BytesAndDurationTest_InitialAsAverage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytesAndDurationTest_InitialAsAverage_Test_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTest_InitialAsAverage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTest_InitialAsAverage_Test_vtable {
        destroy: BytesAndDurationTest_InitialAsAverage_Test::dtor,
        delete: |p0| unsafe {
            BytesAndDurationTest_InitialAsAverage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytesAndDurationTest_InitialAsAverage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytesAndDurationTest_InitialAsAverage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BytesAndDurationTest_InitialAsAverage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, RingBuffer<BytesAndDuration>);
        RingBuffer::<BytesAndDuration>::ctor(buffer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(&raw mut gtest_ar, c"100.0 / 2".as_ptr(), c"*AverageSpeed( buffer, BytesAndDuration(100, v8::base::TimeDelta::FromMilliseconds(2)), std::nullopt)".as_ptr(), 100.0 / 2.0, *__Cr_optional_15d95::<f64>::__Cr_op_deref_cb595(&mut AverageSpeed(buffer, BytesAndDuration::new_usize(100, TimeDelta::FromMilliseconds(2)), __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt), 0, usize::MAX)));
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BytesAndDurationTest_InitialAsAverage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytesAndDurationTest_InitialAsAverage_Test_test_info_() {
    *BytesAndDurationTest_InitialAsAverage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ea5b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InitialAsAverage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_ea5b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytesAndDurationTest_InitialAsAverage_Test>>(
                    TestFactoryImpl::<BytesAndDurationTest_InitialAsAverage_Test>::internal_new_a251f(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTest_InitialAsAverage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_SelectedDuration_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_SelectedDuration_Test_vtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTest_SelectedDuration_Test),
    pub delete: unsafe fn(*mut BytesAndDurationTest_SelectedDuration_Test),
    pub SetUp: unsafe fn(*mut BytesAndDurationTest_SelectedDuration_Test),
    pub TearDown: unsafe fn(*mut BytesAndDurationTest_SelectedDuration_Test),
    pub TestBody: unsafe fn(*mut BytesAndDurationTest_SelectedDuration_Test),
    pub Setup: unsafe fn(*mut BytesAndDurationTest_SelectedDuration_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytesAndDurationTest_SelectedDuration_Test_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTest_SelectedDuration_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTest_SelectedDuration_Test_vtable {
        destroy: BytesAndDurationTest_SelectedDuration_Test::dtor,
        delete: |p0| unsafe {
            BytesAndDurationTest_SelectedDuration_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytesAndDurationTest_SelectedDuration_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytesAndDurationTest_SelectedDuration_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BytesAndDurationTest_SelectedDuration_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, RingBuffer<BytesAndDuration>);
        RingBuffer::<BytesAndDuration>::ctor(buffer);
        // The entry will be ignored because of the selected duration below filtering
        // for the last 2ms.
        RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
            buffer,
            &BytesAndDuration::new_usize(100, TimeDelta::FromMilliseconds(8)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(&raw mut gtest_ar, c"100.0 / 2".as_ptr(), c"*AverageSpeed( buffer, BytesAndDuration(100, v8::base::TimeDelta::FromMilliseconds(2)), v8::base::TimeDelta::FromMilliseconds(2))".as_ptr(), 100.0 / 2.0, *__Cr_optional_15d95::<f64>::__Cr_op_deref_cb595(&mut AverageSpeed(buffer, BytesAndDuration::new_usize(100, TimeDelta::FromMilliseconds(2)), __Cr_optional_15d95::<TimeDelta>::__Cr_new_T_389_124fd(TimeDelta::FromMilliseconds(2)), 0, usize::MAX)));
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BytesAndDurationTest_SelectedDuration_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytesAndDurationTest_SelectedDuration_Test_test_info_() {
    *BytesAndDurationTest_SelectedDuration_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_80b2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SelectedDuration".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    30,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_80b2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytesAndDurationTest_SelectedDuration_Test>>(
                    TestFactoryImpl::<BytesAndDurationTest_SelectedDuration_Test>::internal_new_b267c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTest_SelectedDuration_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_Empty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTest_Empty_Test),
    pub delete: unsafe fn(*mut BytesAndDurationTest_Empty_Test),
    pub SetUp: unsafe fn(*mut BytesAndDurationTest_Empty_Test),
    pub TearDown: unsafe fn(*mut BytesAndDurationTest_Empty_Test),
    pub TestBody: unsafe fn(*mut BytesAndDurationTest_Empty_Test),
    pub Setup: unsafe fn(*mut BytesAndDurationTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytesAndDurationTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<BytesAndDurationTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytesAndDurationTest_Empty_Test_vtable {
            destroy: BytesAndDurationTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                BytesAndDurationTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BytesAndDurationTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytesAndDurationTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BytesAndDurationTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, RingBuffer<BytesAndDuration>);
        RingBuffer::<BytesAndDuration>::ctor(buffer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_nullopt_t_optional_f64(
                &raw mut gtest_ar,
                c"std::nullopt".as_ptr(),
                c"AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                nullopt_.p(),
                &AverageSpeed(
                    buffer,
                    BytesAndDuration::new(),
                    __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    0,
                    usize::MAX,
                ),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BytesAndDurationTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytesAndDurationTest_Empty_Test_test_info_() {
    *BytesAndDurationTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_546d_8546d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Empty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    43,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                43,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                43,
            ),
            __Cr_unique_ptr_546d_8546d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytesAndDurationTest_Empty_Test>>(TestFactoryImpl::<
                    BytesAndDurationTest_Empty_Test,
                >::internal_new_6321f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_Clear_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTest_Clear_Test),
    pub delete: unsafe fn(*mut BytesAndDurationTest_Clear_Test),
    pub SetUp: unsafe fn(*mut BytesAndDurationTest_Clear_Test),
    pub TearDown: unsafe fn(*mut BytesAndDurationTest_Clear_Test),
    pub TestBody: unsafe fn(*mut BytesAndDurationTest_Clear_Test),
    pub Setup: unsafe fn(*mut BytesAndDurationTest_Clear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytesAndDurationTest_Clear_Test_VTABLE: rt::Const<(rt::VTable<BytesAndDurationTest_Clear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BytesAndDurationTest_Clear_Test_vtable {
            destroy: BytesAndDurationTest_Clear_Test::dtor,
            delete: |p0| unsafe {
                BytesAndDurationTest_Clear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BytesAndDurationTest_Clear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BytesAndDurationTest_Clear_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BytesAndDurationTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, RingBuffer<BytesAndDuration>);
        RingBuffer::<BytesAndDuration>::ctor(buffer);
        RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
            buffer,
            &BytesAndDuration::new_usize(100, TimeDelta::FromMilliseconds(2)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"100.0 / 2".as_ptr(),
                c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                100.0 / 2.0,
                *__Cr_optional_15d95::<f64>::__Cr_op_deref_cb595(&mut AverageSpeed(
                    buffer,
                    BytesAndDuration::new(),
                    __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    0,
                    usize::MAX,
                )),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        RingBuffer::<BytesAndDuration>::Clear(buffer);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_nullopt_t_optional_f64(
                &raw mut gtest_ar,
                c"std::nullopt".as_ptr(),
                c"AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                nullopt_.p(),
                &AverageSpeed(
                    buffer,
                    BytesAndDuration::new(),
                    __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    0,
                    usize::MAX,
                ),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static BytesAndDurationTest_Clear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytesAndDurationTest_Clear_Test_test_info_() {
    *BytesAndDurationTest_Clear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_79ea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    49,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                49,
            ),
            unique_ptr_79ea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytesAndDurationTest_Clear_Test>>(TestFactoryImpl::<
                    BytesAndDurationTest_Clear_Test,
                >::internal_new_3df49(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTest_Clear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_MaxSpeed_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_MaxSpeed_Test_vtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTest_MaxSpeed_Test),
    pub delete: unsafe fn(*mut BytesAndDurationTest_MaxSpeed_Test),
    pub SetUp: unsafe fn(*mut BytesAndDurationTest_MaxSpeed_Test),
    pub TearDown: unsafe fn(*mut BytesAndDurationTest_MaxSpeed_Test),
    pub TestBody: unsafe fn(*mut BytesAndDurationTest_MaxSpeed_Test),
    pub Setup: unsafe fn(*mut BytesAndDurationTest_MaxSpeed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytesAndDurationTest_MaxSpeed_Test_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTest_MaxSpeed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTest_MaxSpeed_Test_vtable {
        destroy: BytesAndDurationTest_MaxSpeed_Test::dtor,
        delete: |p0| unsafe {
            BytesAndDurationTest_MaxSpeed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytesAndDurationTest_MaxSpeed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytesAndDurationTest_MaxSpeed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BytesAndDurationTest_MaxSpeed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, RingBuffer<BytesAndDuration>);
        RingBuffer::<BytesAndDuration>::ctor(buffer);
        RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
            buffer,
            &BytesAndDuration::new_usize(
                BytesAndDurationTest_MaxSpeed_Test_TestBody_kMaxBytesPerMs,
                TimeDelta::FromMillisecondsD(0.5),
            ),
        );
        let bounded_speed = *__Cr_optional_15d95::<f64>::__Cr_op_deref_cb595(&mut AverageSpeed(
            buffer,
            BytesAndDuration::new(),
            __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
            0,
            BytesAndDurationTest_MaxSpeed_Test_TestBody_kMaxBytesPerMs,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"double{kMaxBytesPerMs}".as_ptr(),
                c"bounded_speed".as_ptr(),
                BytesAndDurationTest_MaxSpeed_Test_TestBody_kMaxBytesPerMs as f64,
                bounded_speed,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BytesAndDurationTest_MaxSpeed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytesAndDurationTest_MaxSpeed_Test_test_info_() {
    *BytesAndDurationTest_MaxSpeed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_d039);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MaxSpeed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    59,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                59,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                59,
            ),
            unique_ptr_d039::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytesAndDurationTest_MaxSpeed_Test>>(TestFactoryImpl::<
                    BytesAndDurationTest_MaxSpeed_Test,
                >::internal_new_f6b33(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTest_MaxSpeed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const BytesAndDurationTest_MaxSpeed_Test_TestBody_kMaxBytesPerMs: usize = 1024;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_MinSpeed_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_MinSpeed_Test_vtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTest_MinSpeed_Test),
    pub delete: unsafe fn(*mut BytesAndDurationTest_MinSpeed_Test),
    pub SetUp: unsafe fn(*mut BytesAndDurationTest_MinSpeed_Test),
    pub TearDown: unsafe fn(*mut BytesAndDurationTest_MinSpeed_Test),
    pub TestBody: unsafe fn(*mut BytesAndDurationTest_MinSpeed_Test),
    pub Setup: unsafe fn(*mut BytesAndDurationTest_MinSpeed_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytesAndDurationTest_MinSpeed_Test_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTest_MinSpeed_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTest_MinSpeed_Test_vtable {
        destroy: BytesAndDurationTest_MinSpeed_Test::dtor,
        delete: |p0| unsafe {
            BytesAndDurationTest_MinSpeed_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytesAndDurationTest_MinSpeed_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytesAndDurationTest_MinSpeed_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BytesAndDurationTest_MinSpeed_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, RingBuffer<BytesAndDuration>);
        RingBuffer::<BytesAndDuration>::ctor(buffer);
        RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
            buffer,
            &BytesAndDuration::new_usize(
                BytesAndDurationTest_MinSpeed_Test_TestBody_kMinBytesPerMs,
                TimeDelta::FromMillisecondsD(2.0),
            ),
        );
        let bounded_speed = *__Cr_optional_15d95::<f64>::__Cr_op_deref_cb595(&mut AverageSpeed(
            buffer,
            BytesAndDuration::new(),
            __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
            BytesAndDurationTest_MinSpeed_Test_TestBody_kMinBytesPerMs,
            usize::MAX,
        ));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"double{kMinBytesPerMs}".as_ptr(),
                c"bounded_speed".as_ptr(),
                BytesAndDurationTest_MinSpeed_Test_TestBody_kMinBytesPerMs as f64,
                bounded_speed,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BytesAndDurationTest_MinSpeed_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytesAndDurationTest_MinSpeed_Test_test_info_() {
    *BytesAndDurationTest_MinSpeed_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bc02);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MinSpeed".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                69,
            ),
            unique_ptr_bc02::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytesAndDurationTest_MinSpeed_Test>>(TestFactoryImpl::<
                    BytesAndDurationTest_MinSpeed_Test,
                >::internal_new_abf82(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTest_MinSpeed_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub const BytesAndDurationTest_MinSpeed_Test_TestBody_kMinBytesPerMs: usize = 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_RingBufferAverage_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BytesAndDurationTest_RingBufferAverage_Test_vtable {
    pub destroy: unsafe fn(*mut BytesAndDurationTest_RingBufferAverage_Test),
    pub delete: unsafe fn(*mut BytesAndDurationTest_RingBufferAverage_Test),
    pub SetUp: unsafe fn(*mut BytesAndDurationTest_RingBufferAverage_Test),
    pub TearDown: unsafe fn(*mut BytesAndDurationTest_RingBufferAverage_Test),
    pub TestBody: unsafe fn(*mut BytesAndDurationTest_RingBufferAverage_Test),
    pub Setup: unsafe fn(*mut BytesAndDurationTest_RingBufferAverage_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BytesAndDurationTest_RingBufferAverage_Test_VTABLE: rt::Const<(
    rt::VTable<BytesAndDurationTest_RingBufferAverage_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BytesAndDurationTest_RingBufferAverage_Test_vtable {
        destroy: BytesAndDurationTest_RingBufferAverage_Test::dtor,
        delete: |p0| unsafe {
            BytesAndDurationTest_RingBufferAverage_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BytesAndDurationTest_RingBufferAverage_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BytesAndDurationTest_RingBufferAverage_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const BytesAndDurationTest_RingBufferAverage_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(buffer, RingBuffer<BytesAndDuration>);
        RingBuffer::<BytesAndDuration>::ctor(buffer);
        let mut sum: usize = 0;
        for i in 0..kSize as usize {
            sum = sum.wrapping_add(i.wrapping_add(1));
            RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
                buffer,
                &BytesAndDuration::new_usize(i.wrapping_add(1), TimeDelta::FromMillisecondsD(1.0)),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperFloatingPointEQ_f64(
                    &raw mut gtest_ar,
                    c"static_cast<double>(sum) / (i + 1)".as_ptr(),
                    c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                    sum as f64 / i.wrapping_add(1) as f64,
                    *__Cr_optional_15d95::<f64>::__Cr_op_deref_cb595(&mut AverageSpeed(
                        buffer,
                        BytesAndDuration::new(),
                        __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
                        0,
                        usize::MAX,
                    )),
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
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            87,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"static_cast<double>(sum) / BytesAndDurationBuffer::kSize".as_ptr(),
                c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                sum as f64 / kSize as i32 as f64,
                *__Cr_optional_15d95::<f64>::__Cr_op_deref_cb595(&mut AverageSpeed(
                    buffer,
                    BytesAndDuration::new(),
                    __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    0,
                    usize::MAX,
                )),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // Overflow the ring buffer.
        RingBuffer::<BytesAndDuration>::Push_BytesAndDuration_ref(
            buffer,
            &BytesAndDuration::new_usize(100, TimeDelta::FromMilliseconds(1)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperFloatingPointEQ_f64(
                &raw mut gtest_ar,
                c"static_cast<double>(sum + 100 - 1) / BytesAndDurationBuffer::kSize".as_ptr(),
                c"*AverageSpeed(buffer, BytesAndDuration(), std::nullopt)".as_ptr(),
                sum.wrapping_add(100).wrapping_sub(1) as f64 / kSize as i32 as f64,
                *__Cr_optional_15d95::<f64>::__Cr_op_deref_cb595(&mut AverageSpeed(
                    buffer,
                    BytesAndDuration::new(),
                    __Cr_optional_15d95::<TimeDelta>::__Cr_new_nullopt_t_7c9c5(nullopt),
                    0,
                    usize::MAX,
                )),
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        95,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }
}

pub static BytesAndDurationTest_RingBufferAverage_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BytesAndDurationTest_RingBufferAverage_Test_test_info_() {
    *BytesAndDurationTest_RingBufferAverage_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_663b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BytesAndDurationTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RingBufferAverage".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    79,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                79,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                79,
            ),
            unique_ptr_663b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BytesAndDurationTest_RingBufferAverage_Test>>(
                    TestFactoryImpl::<BytesAndDurationTest_RingBufferAverage_Test>::internal_new_afd36(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BytesAndDurationTest_RingBufferAverage_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDuration_ZeroDelta_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDuration_ZeroDelta_Test_vtable {
    pub destroy: unsafe fn(*mut SmoothedBytesAndDuration_ZeroDelta_Test),
    pub delete: unsafe fn(*mut SmoothedBytesAndDuration_ZeroDelta_Test),
    pub SetUp: unsafe fn(*mut SmoothedBytesAndDuration_ZeroDelta_Test),
    pub TearDown: unsafe fn(*mut SmoothedBytesAndDuration_ZeroDelta_Test),
    pub TestBody: unsafe fn(*mut SmoothedBytesAndDuration_ZeroDelta_Test),
    pub Setup: unsafe fn(*mut SmoothedBytesAndDuration_ZeroDelta_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmoothedBytesAndDuration_ZeroDelta_Test_VTABLE: rt::Const<(
    rt::VTable<SmoothedBytesAndDuration_ZeroDelta_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmoothedBytesAndDuration_ZeroDelta_Test_vtable {
        destroy: SmoothedBytesAndDuration_ZeroDelta_Test::dtor,
        delete: |p0| unsafe {
            SmoothedBytesAndDuration_ZeroDelta_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmoothedBytesAndDuration_ZeroDelta_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmoothedBytesAndDuration_ZeroDelta_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmoothedBytesAndDuration_ZeroDelta_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut smoothed_throughput =
            SmoothedBytesAndDuration::new(TimeDelta::FromSeconds(1), TimeDelta::FromSeconds(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_i32(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"0".as_ptr(),
                &SmoothedBytesAndDuration::GetThroughput(&raw const smoothed_throughput),
                &0,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // NaN rate is ignored.
        SmoothedBytesAndDuration::Update(
            &raw mut smoothed_throughput,
            BytesAndDuration::new_usize(10, TimeDelta::new()),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_i32(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"0".as_ptr(),
                &SmoothedBytesAndDuration::GetThroughput(&raw const smoothed_throughput),
                &0,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static SmoothedBytesAndDuration_ZeroDelta_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmoothedBytesAndDuration_ZeroDelta_Test_test_info_() {
    *SmoothedBytesAndDuration_ZeroDelta_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_e660);
            <basic_string<i8>>::ctor_0(t_1.p(), c"SmoothedBytesAndDuration".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"ZeroDelta".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        98,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                    98,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                    98,
                ),
                unique_ptr_e660::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<SmoothedBytesAndDuration_ZeroDelta_Test>>(
                        TestFactoryImpl::<SmoothedBytesAndDuration_ZeroDelta_Test>::internal_new_ece29(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl SmoothedBytesAndDuration_ZeroDelta_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDuration_Update_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmoothedBytesAndDuration_Update_Test_vtable {
    pub destroy: unsafe fn(*mut SmoothedBytesAndDuration_Update_Test),
    pub delete: unsafe fn(*mut SmoothedBytesAndDuration_Update_Test),
    pub SetUp: unsafe fn(*mut SmoothedBytesAndDuration_Update_Test),
    pub TearDown: unsafe fn(*mut SmoothedBytesAndDuration_Update_Test),
    pub TestBody: unsafe fn(*mut SmoothedBytesAndDuration_Update_Test),
    pub Setup: unsafe fn(*mut SmoothedBytesAndDuration_Update_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SmoothedBytesAndDuration_Update_Test_VTABLE: rt::Const<(
    rt::VTable<SmoothedBytesAndDuration_Update_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SmoothedBytesAndDuration_Update_Test_vtable {
        destroy: SmoothedBytesAndDuration_Update_Test::dtor,
        delete: |p0| unsafe {
            SmoothedBytesAndDuration_Update_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SmoothedBytesAndDuration_Update_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SmoothedBytesAndDuration_Update_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SmoothedBytesAndDuration_Update_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut smoothed_throughput =
            SmoothedBytesAndDuration::new(TimeDelta::FromMilliseconds(1), TimeDelta::FromMilliseconds(1));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_i32(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"0".as_ptr(),
                &SmoothedBytesAndDuration::GetThroughput(&raw const smoothed_throughput),
                &0,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Smoothed update from the original throughput, with 1ms half-life.
        SmoothedBytesAndDuration::Update(
            &raw mut smoothed_throughput,
            BytesAndDuration::new_usize(10, TimeDelta::FromMilliseconds(1)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"5.0".as_ptr(),
                &SmoothedBytesAndDuration::GetThroughput(&raw const smoothed_throughput),
                &5.0,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        // After long enough, the throughput will converge.
        SmoothedBytesAndDuration::Update(
            &raw mut smoothed_throughput,
            BytesAndDuration::new_usize(1000, TimeDelta::FromMilliseconds(1000)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"1.0".as_ptr(),
                &SmoothedBytesAndDuration::GetThroughput(&raw const smoothed_throughput),
                &1.0,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        // The throughput decays with a half-life of 1ms.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughputForTesting( v8::base::TimeDelta::FromMilliseconds(1))".as_ptr(),
                c"0.5".as_ptr(),
                &SmoothedBytesAndDuration::GetThroughputForTesting(
                    &raw const smoothed_throughput,
                    TimeDelta::FromMilliseconds(1),
                ),
                &0.5,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        SmoothedBytesAndDuration::Update(
            &raw mut smoothed_throughput,
            BytesAndDuration::new_usize(0, TimeDelta::FromMilliseconds(1)),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_f64_f64(
                &raw mut gtest_ar,
                c"smoothed_throughput.GetThroughput()".as_ptr(),
                c"0.5".as_ptr(),
                &SmoothedBytesAndDuration::GetThroughput(&raw const smoothed_throughput),
                &0.5,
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
                        c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                        132,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static SmoothedBytesAndDuration_Update_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SmoothedBytesAndDuration_Update_Test_test_info_() {
    *SmoothedBytesAndDuration_Update_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a98a);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SmoothedBytesAndDuration".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Update".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    109,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/bytes-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_a98a::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<SmoothedBytesAndDuration_Update_Test>>(TestFactoryImpl::<
                        SmoothedBytesAndDuration_Update_Test,
                    >::internal_new_7a7e8(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SmoothedBytesAndDuration_Update_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
