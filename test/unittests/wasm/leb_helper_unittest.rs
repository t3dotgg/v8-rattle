// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/wasm/leb-helper-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_1c78_f1c78, make_unique_T_712, unique_ptr_0635, unique_ptr_7182, unique_ptr_7722, unique_ptr_aea2,
    unique_ptr_c809,
};
use crate::lib::__utility::pair::__Cr_get_T_610_8d36b;
use crate::lib::string::basic_string;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::wasm::decoder::{Decoder, Decoder_NoName};
use crate::src::wasm::leb_helper::LEBHelper;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_LEBHelperTest;
use crate::test_::unittests::test_utils::{WithDefaultPlatformMixin, WithZoneMixin};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::MakeAndRegisterTestInfo;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_vtable {
    pub destroy: unsafe fn(*mut LEBHelperTest),
    pub delete: unsafe fn(*mut LEBHelperTest),
    pub SetUp: unsafe fn(*mut LEBHelperTest),
    pub TearDown: unsafe fn(*mut LEBHelperTest),
    pub TestBody: unsafe fn(*mut LEBHelperTest),
    pub Setup: unsafe fn(*mut LEBHelperTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LEBHelperTest_VTABLE: rt::Const<(rt::VTable<LEBHelperTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LEBHelperTest_vtable {
        destroy: LEBHelperTest::dtor,
        delete: |p0| unsafe {
            LEBHelperTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LEBHelperTest {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const LEBHelperTest_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_sizeof_u32v_Test {
    pub base: LEBHelperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_sizeof_u32v_Test_vtable {
    pub destroy: unsafe fn(*mut LEBHelperTest_sizeof_u32v_Test),
    pub delete: unsafe fn(*mut LEBHelperTest_sizeof_u32v_Test),
    pub SetUp: unsafe fn(*mut LEBHelperTest_sizeof_u32v_Test),
    pub TearDown: unsafe fn(*mut LEBHelperTest_sizeof_u32v_Test),
    pub TestBody: unsafe fn(*mut LEBHelperTest_sizeof_u32v_Test),
    pub Setup: unsafe fn(*mut LEBHelperTest_sizeof_u32v_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LEBHelperTest_sizeof_u32v_Test_VTABLE: rt::Const<(rt::VTable<LEBHelperTest_sizeof_u32v_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LEBHelperTest_sizeof_u32v_Test_vtable {
            destroy: LEBHelperTest_sizeof_u32v_Test::dtor,
            delete: |p0| unsafe {
                LEBHelperTest_sizeof_u32v_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LEBHelperTest_sizeof_u32v_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LEBHelperTest_sizeof_u32v_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LEBHelperTest::ctor(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEBHelperTest_sizeof_u32v_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_u32v(0)".as_ptr(),
                &1,
                &LEBHelper::sizeof_u32v(0),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        18,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_u32v(1)".as_ptr(),
                &1,
                &LEBHelper::sizeof_u32v(1),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        19,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_u32v(3)".as_ptr(),
                &1,
                &LEBHelper::sizeof_u32v(3),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        20,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        for i in 4..128u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &1,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            23,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        for i in 1 << 7..1u32 << 9 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &2,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            27,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        let mut i: u32 = 1 << 14;
        while i < 1 << 16 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"3u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &3,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            31,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            i = i.wrapping_add(33);
        }
        let mut i: u32 = 1 << 21;
        while i < 1 << 24 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &4,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            35,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            i = i.wrapping_add(33999);
        }
        let mut i: u32 = 1 << 28;
        while i < 1 << 31 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"5u".as_ptr(),
                    c"LEBHelper::sizeof_u32v(i)".as_ptr(),
                    &5,
                    &LEBHelper::sizeof_u32v(i as usize),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            39,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            i = i.wrapping_add(33997779);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"LEBHelper::sizeof_u32v(0xFFFFFFFF)".as_ptr(),
                &5,
                &LEBHelper::sizeof_u32v(0xFFFFFFFF),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }
}

pub static LEBHelperTest_sizeof_u32v_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LEBHelperTest_sizeof_u32v_Test_test_info_() {
    *LEBHelperTest_sizeof_u32v_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_aea2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"sizeof_u32v".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    17,
                );
                t_2.live()
            },
            GetTypeId_LEBHelperTest(),
            SuiteApiResolver::<LEBHelperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                17,
            ),
            SuiteApiResolver::<LEBHelperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                17,
            ),
            unique_ptr_aea2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LEBHelperTest_sizeof_u32v_Test>>(TestFactoryImpl::<
                    LEBHelperTest_sizeof_u32v_Test,
                >::internal_new_08bff(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LEBHelperTest_sizeof_u32v_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LEBHelperTest::dtor(this as *mut LEBHelperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_sizeof_i32v_Test {
    pub base: LEBHelperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_sizeof_i32v_Test_vtable {
    pub destroy: unsafe fn(*mut LEBHelperTest_sizeof_i32v_Test),
    pub delete: unsafe fn(*mut LEBHelperTest_sizeof_i32v_Test),
    pub SetUp: unsafe fn(*mut LEBHelperTest_sizeof_i32v_Test),
    pub TearDown: unsafe fn(*mut LEBHelperTest_sizeof_i32v_Test),
    pub TestBody: unsafe fn(*mut LEBHelperTest_sizeof_i32v_Test),
    pub Setup: unsafe fn(*mut LEBHelperTest_sizeof_i32v_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LEBHelperTest_sizeof_i32v_Test_VTABLE: rt::Const<(rt::VTable<LEBHelperTest_sizeof_i32v_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LEBHelperTest_sizeof_i32v_Test_vtable {
            destroy: LEBHelperTest_sizeof_i32v_Test::dtor,
            delete: |p0| unsafe {
                LEBHelperTest_sizeof_i32v_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: LEBHelperTest_sizeof_i32v_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl LEBHelperTest_sizeof_i32v_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LEBHelperTest::ctor(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEBHelperTest_sizeof_i32v_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_i32v(0)".as_ptr(),
                &1,
                &LEBHelper::sizeof_i32v(0),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_i32v(1)".as_ptr(),
                &1,
                &LEBHelper::sizeof_i32v(1),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"LEBHelper::sizeof_i32v(3)".as_ptr(),
                &1,
                &LEBHelper::sizeof_i32v(3),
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
                        c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        for i in 0..1i32 << 6 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &1,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        for i in 1 << 6..1i32 << 8 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &2,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            55,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
        }
        let mut i: i32 = 1 << 13;
        while i < 1 << 15 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"3u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &3,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            59,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            i = i.wrapping_add(31);
        }
        let mut i: i32 = 1 << 20;
        while i < 1 << 22 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &4,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            63,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            i = i.wrapping_add(31991);
        }
        let mut i: i32 = 1 << 27;
        while i < 1 << 29 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"5u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &5,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            67,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_24.live(), a_23);
                    }
                }
            }
            i = i.wrapping_add(3199893);
        }
        let mut i: i32 = -(1 << 6);
        while i <= 0 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"1u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &1,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            71,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        for i in -(1 << 13)..-(1i32 << 6) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"2u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &2,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            75,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
        }
        let mut i: i32 = -(1 << 20);
        while i < -(1 << 18) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"3u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &3,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            79,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_33.live(), a_32);
                    }
                }
            }
            i = i.wrapping_add(11);
        }
        let mut i: i32 = -(1 << 27);
        while i < -(1 << 25) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"4u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &4,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            83,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_36.live(), a_35);
                    }
                }
            }
            i = i.wrapping_add(11999);
        }
        let mut i: i32 = -(1 << 30);
        while i < -(1 << 28) {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"5u".as_ptr(),
                    c"LEBHelper::sizeof_i32v(i)".as_ptr(),
                    &5,
                    &LEBHelper::sizeof_i32v(i),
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
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            87,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
            i = i.wrapping_add(1199999);
        }
    }
}

pub static LEBHelperTest_sizeof_i32v_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LEBHelperTest_sizeof_i32v_Test_test_info_() {
    *LEBHelperTest_sizeof_i32v_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c809);
        <basic_string<i8>>::ctor_0(t_1.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"sizeof_i32v".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            GetTypeId_LEBHelperTest(),
            SuiteApiResolver::<LEBHelperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<LEBHelperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                45,
            ),
            unique_ptr_c809::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<LEBHelperTest_sizeof_i32v_Test>>(TestFactoryImpl::<
                    LEBHelperTest_sizeof_i32v_Test,
                >::internal_new_fa430(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LEBHelperTest_sizeof_i32v_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LEBHelperTest::dtor(this as *mut LEBHelperTest); }
}

pub static CheckEncodeDecode_i32v_buffer: rt::Global<[u8; CheckEncodeDecode_i32v_kSize as usize]> =
    rt::Global::zeroed();

pub const CheckEncodeDecode_i32v_kSize: i32 = 16;

pub unsafe fn CheckEncodeDecode_i32v(val: i32) {
    let mut ptr = CheckEncodeDecode_i32v_buffer.p() as *mut u8;
    LEBHelper::write_i32v(&raw mut ptr, val);
    rt::local!(decoder, Decoder);
    Decoder::ctor_u8_ptr_u8_ptr_u32(
        decoder,
        CheckEncodeDecode_i32v_buffer.p() as *const u8,
        (CheckEncodeDecode_i32v_buffer.p() as *mut u8).offset(CheckEncodeDecode_i32v_kSize as isize),
        0,
    );
    let _decoder = rt::guard(decoder);
    let mut parts = Decoder::read_i32v_NoValidationTag(
        decoder,
        CheckEncodeDecode_i32v_buffer.p() as *const u8,
        Decoder_NoName::new(c"signed LEB32".as_ptr()),
    );
    let result = __Cr_get_T_610_8d36b::<i32, u32>(&raw mut parts);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"val".as_ptr(), c"result".as_ptr(), &raw const val, result);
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
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    103,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
}

pub static CheckEncodeDecode_u32v_buffer: rt::Global<[u8; CheckEncodeDecode_u32v_kSize as usize]> =
    rt::Global::zeroed();

pub const CheckEncodeDecode_u32v_kSize: i32 = 16;

pub unsafe fn CheckEncodeDecode_u32v(val: u32) {
    let mut ptr = CheckEncodeDecode_u32v_buffer.p() as *mut u8;
    LEBHelper::write_u32v(&raw mut ptr, val);
    rt::local!(decoder, Decoder);
    Decoder::ctor_u8_ptr_u8_ptr_u32(
        decoder,
        CheckEncodeDecode_u32v_buffer.p() as *const u8,
        (CheckEncodeDecode_u32v_buffer.p() as *mut u8).offset(CheckEncodeDecode_u32v_kSize as isize),
        0,
    );
    let _decoder = rt::guard(decoder);
    let mut parts = Decoder::read_u32v_NoValidationTag(
        decoder,
        CheckEncodeDecode_u32v_buffer.p() as *const u8,
        Decoder_NoName::new(c"LEB32".as_ptr()),
    );
    let result = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"val".as_ptr(), c"result".as_ptr(), &raw const val, result);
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
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    104,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
}

pub static CheckEncodeDecode_i64v_buffer: rt::Global<[u8; CheckEncodeDecode_i64v_kSize as usize]> =
    rt::Global::zeroed();

pub const CheckEncodeDecode_i64v_kSize: i32 = 16;

pub unsafe fn CheckEncodeDecode_i64v(val: isize) {
    let mut ptr = CheckEncodeDecode_i64v_buffer.p() as *mut u8;
    LEBHelper::write_i64v(&raw mut ptr, val);
    rt::local!(decoder, Decoder);
    Decoder::ctor_u8_ptr_u8_ptr_u32(
        decoder,
        CheckEncodeDecode_i64v_buffer.p() as *const u8,
        (CheckEncodeDecode_i64v_buffer.p() as *mut u8).offset(CheckEncodeDecode_i64v_kSize as isize),
        0,
    );
    let _decoder = rt::guard(decoder);
    let mut parts = Decoder::read_i64v_NoValidationTag(
        decoder,
        CheckEncodeDecode_i64v_buffer.p() as *const u8,
        Decoder_NoName::new(c"signed LEB64".as_ptr()),
    );
    let result = __Cr_get_T_610_8d36b::<isize, u32>(&raw mut parts);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare(&raw mut gtest_ar, c"val".as_ptr(), c"result".as_ptr(), val, *result);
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
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    105,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
}

pub static CheckEncodeDecode_u64v_buffer: rt::Global<[u8; CheckEncodeDecode_u64v_kSize as usize]> =
    rt::Global::zeroed();

pub const CheckEncodeDecode_u64v_kSize: i32 = 16;

pub unsafe fn CheckEncodeDecode_u64v(val: usize) {
    let mut ptr = CheckEncodeDecode_u64v_buffer.p() as *mut u8;
    LEBHelper::write_u64v(&raw mut ptr, val);
    rt::local!(decoder, Decoder);
    Decoder::ctor_u8_ptr_u8_ptr_u32(
        decoder,
        CheckEncodeDecode_u64v_buffer.p() as *const u8,
        (CheckEncodeDecode_u64v_buffer.p() as *mut u8).offset(CheckEncodeDecode_u64v_kSize as isize),
        0,
    );
    let _decoder = rt::guard(decoder);
    let mut parts = Decoder::read_u64v_NoValidationTag(
        decoder,
        CheckEncodeDecode_u64v_buffer.p() as *const u8,
        Decoder_NoName::new(c"LEB64".as_ptr()),
    );
    let result = __Cr_get_T_610_8d36b::<usize, u32>(&raw mut parts);
    {
        let mut gtest_ar = rt::room!(AssertionResult);
        EqHelper::Compare_usize_usize(&raw mut gtest_ar, c"val".as_ptr(), c"result".as_ptr(), &raw const val, result);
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
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    106,
                    AssertionResult::failure_message(&raw const gtest_ar),
                );
                AssertHelper::op_assign(t_3.live(), a_2);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_WriteAndDecode_u32v_Test {
    pub base: LEBHelperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_WriteAndDecode_u32v_Test_vtable {
    pub destroy: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u32v_Test),
    pub delete: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u32v_Test),
    pub SetUp: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u32v_Test),
    pub TearDown: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u32v_Test),
    pub TestBody: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u32v_Test),
    pub Setup: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u32v_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LEBHelperTest_WriteAndDecode_u32v_Test_VTABLE: rt::Const<(
    rt::VTable<LEBHelperTest_WriteAndDecode_u32v_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LEBHelperTest_WriteAndDecode_u32v_Test_vtable {
        destroy: LEBHelperTest_WriteAndDecode_u32v_Test::dtor,
        delete: |p0| unsafe {
            LEBHelperTest_WriteAndDecode_u32v_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LEBHelperTest_WriteAndDecode_u32v_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LEBHelperTest_WriteAndDecode_u32v_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LEBHelperTest::ctor(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEBHelperTest_WriteAndDecode_u32v_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckEncodeDecode_u32v(0);
        CheckEncodeDecode_u32v(1);
        CheckEncodeDecode_u32v(5);
        CheckEncodeDecode_u32v(99);
        CheckEncodeDecode_u32v(298);
        CheckEncodeDecode_u32v(87348723);
        CheckEncodeDecode_u32v(77777);
        let mut val: u32 = 0x3A;
        while val != 0 {
            CheckEncodeDecode_u32v(val);
            val = val << 1;
        }
    }
}

pub static LEBHelperTest_WriteAndDecode_u32v_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LEBHelperTest_WriteAndDecode_u32v_Test_test_info_() {
    *LEBHelperTest_WriteAndDecode_u32v_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0635);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WriteAndDecode_u32v".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        110,
                    );
                    t_2.live()
                },
                GetTypeId_LEBHelperTest(),
                SuiteApiResolver::<LEBHelperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    110,
                ),
                SuiteApiResolver::<LEBHelperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    110,
                ),
                unique_ptr_0635::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LEBHelperTest_WriteAndDecode_u32v_Test>>(
                        TestFactoryImpl::<LEBHelperTest_WriteAndDecode_u32v_Test>::internal_new_f95e2(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LEBHelperTest_WriteAndDecode_u32v_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LEBHelperTest::dtor(this as *mut LEBHelperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_WriteAndDecode_i32v_Test {
    pub base: LEBHelperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_WriteAndDecode_i32v_Test_vtable {
    pub destroy: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i32v_Test),
    pub delete: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i32v_Test),
    pub SetUp: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i32v_Test),
    pub TearDown: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i32v_Test),
    pub TestBody: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i32v_Test),
    pub Setup: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i32v_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LEBHelperTest_WriteAndDecode_i32v_Test_VTABLE: rt::Const<(
    rt::VTable<LEBHelperTest_WriteAndDecode_i32v_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LEBHelperTest_WriteAndDecode_i32v_Test_vtable {
        destroy: LEBHelperTest_WriteAndDecode_i32v_Test::dtor,
        delete: |p0| unsafe {
            LEBHelperTest_WriteAndDecode_i32v_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LEBHelperTest_WriteAndDecode_i32v_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LEBHelperTest_WriteAndDecode_i32v_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LEBHelperTest::ctor(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEBHelperTest_WriteAndDecode_i32v_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckEncodeDecode_i32v(0);
        CheckEncodeDecode_i32v(1);
        CheckEncodeDecode_i32v(5);
        CheckEncodeDecode_i32v(99);
        CheckEncodeDecode_i32v(298);
        CheckEncodeDecode_i32v(87348723);
        CheckEncodeDecode_i32v(77777);
        CheckEncodeDecode_i32v(-2);
        CheckEncodeDecode_i32v(-4);
        CheckEncodeDecode_i32v(-59);
        CheckEncodeDecode_i32v(-288);
        CheckEncodeDecode_i32v(-12608);
        CheckEncodeDecode_i32v(-87328723);
        CheckEncodeDecode_i32v(-77377);
        let mut val: u32 = 0x3A;
        while val != 0 {
            CheckEncodeDecode_i32v(base_bit_cast_T_144_2b5b3::<u32, i32>(&raw const val));
            val = val << 1;
        }
        let mut val: u32 = 0xFFFFFF3B;
        while val != 0 {
            CheckEncodeDecode_i32v(base_bit_cast_T_144_2b5b3::<u32, i32>(&raw const val));
            val = val << 1;
        }
    }
}

pub static LEBHelperTest_WriteAndDecode_i32v_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LEBHelperTest_WriteAndDecode_i32v_Test_test_info_() {
    *LEBHelperTest_WriteAndDecode_i32v_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7182);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WriteAndDecode_i32v".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        124,
                    );
                    t_2.live()
                },
                GetTypeId_LEBHelperTest(),
                SuiteApiResolver::<LEBHelperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    124,
                ),
                SuiteApiResolver::<LEBHelperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    124,
                ),
                unique_ptr_7182::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LEBHelperTest_WriteAndDecode_i32v_Test>>(
                        TestFactoryImpl::<LEBHelperTest_WriteAndDecode_i32v_Test>::internal_new_40b0e(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LEBHelperTest_WriteAndDecode_i32v_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LEBHelperTest::dtor(this as *mut LEBHelperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_WriteAndDecode_u64v_Test {
    pub base: LEBHelperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_WriteAndDecode_u64v_Test_vtable {
    pub destroy: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u64v_Test),
    pub delete: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u64v_Test),
    pub SetUp: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u64v_Test),
    pub TearDown: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u64v_Test),
    pub TestBody: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u64v_Test),
    pub Setup: unsafe fn(*mut LEBHelperTest_WriteAndDecode_u64v_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LEBHelperTest_WriteAndDecode_u64v_Test_VTABLE: rt::Const<(
    rt::VTable<LEBHelperTest_WriteAndDecode_u64v_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LEBHelperTest_WriteAndDecode_u64v_Test_vtable {
        destroy: LEBHelperTest_WriteAndDecode_u64v_Test::dtor,
        delete: |p0| unsafe {
            LEBHelperTest_WriteAndDecode_u64v_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LEBHelperTest_WriteAndDecode_u64v_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LEBHelperTest_WriteAndDecode_u64v_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LEBHelperTest::ctor(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEBHelperTest_WriteAndDecode_u64v_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckEncodeDecode_u64v(0);
        CheckEncodeDecode_u64v(1);
        CheckEncodeDecode_u64v(5);
        CheckEncodeDecode_u64v(99);
        CheckEncodeDecode_u64v(298);
        CheckEncodeDecode_u64v(87348723);
        CheckEncodeDecode_u64v(77777);
        let mut val: usize = 0x3A;
        while val != 0 {
            CheckEncodeDecode_u64v(val);
            val = val << 1;
        }
    }
}

pub static LEBHelperTest_WriteAndDecode_u64v_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LEBHelperTest_WriteAndDecode_u64v_Test_test_info_() {
    *LEBHelperTest_WriteAndDecode_u64v_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_1c78_f1c78);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WriteAndDecode_u64v".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        150,
                    );
                    t_2.live()
                },
                GetTypeId_LEBHelperTest(),
                SuiteApiResolver::<LEBHelperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    150,
                ),
                SuiteApiResolver::<LEBHelperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    150,
                ),
                __Cr_unique_ptr_1c78_f1c78::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LEBHelperTest_WriteAndDecode_u64v_Test>>(
                        TestFactoryImpl::<LEBHelperTest_WriteAndDecode_u64v_Test>::internal_new_4eb10(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LEBHelperTest_WriteAndDecode_u64v_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LEBHelperTest::dtor(this as *mut LEBHelperTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_WriteAndDecode_i64v_Test {
    pub base: LEBHelperTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LEBHelperTest_WriteAndDecode_i64v_Test_vtable {
    pub destroy: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i64v_Test),
    pub delete: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i64v_Test),
    pub SetUp: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i64v_Test),
    pub TearDown: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i64v_Test),
    pub TestBody: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i64v_Test),
    pub Setup: unsafe fn(*mut LEBHelperTest_WriteAndDecode_i64v_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static LEBHelperTest_WriteAndDecode_i64v_Test_VTABLE: rt::Const<(
    rt::VTable<LEBHelperTest_WriteAndDecode_i64v_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LEBHelperTest_WriteAndDecode_i64v_Test_vtable {
        destroy: LEBHelperTest_WriteAndDecode_i64v_Test::dtor,
        delete: |p0| unsafe {
            LEBHelperTest_WriteAndDecode_i64v_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: LEBHelperTest_WriteAndDecode_i64v_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl LEBHelperTest_WriteAndDecode_i64v_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        LEBHelperTest::ctor(this as *mut LEBHelperTest);
        *(this as *mut *const rt::Table) =
            &raw const LEBHelperTest_WriteAndDecode_i64v_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        CheckEncodeDecode_i64v(0);
        CheckEncodeDecode_i64v(1);
        CheckEncodeDecode_i64v(5);
        CheckEncodeDecode_i64v(99);
        CheckEncodeDecode_i64v(298);
        CheckEncodeDecode_i64v(87348723);
        CheckEncodeDecode_i64v(77777);
        CheckEncodeDecode_i64v(-2);
        CheckEncodeDecode_i64v(-4);
        CheckEncodeDecode_i64v(-59);
        CheckEncodeDecode_i64v(-288);
        CheckEncodeDecode_i64v(-87648723);
        CheckEncodeDecode_i64v(-77377);
        let mut val: usize = 0x3A;
        while val != 0 {
            CheckEncodeDecode_i64v(base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const val));
            val = val << 1;
        }
        let mut val: usize = 0xFFFFFFFFFFFFFF3B;
        while val != 0 {
            CheckEncodeDecode_i64v(base_bit_cast_T_144_2b5b3::<usize, isize>(&raw const val));
            val = val << 1;
        }
    }
}

pub static LEBHelperTest_WriteAndDecode_i64v_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_LEBHelperTest_WriteAndDecode_i64v_Test_test_info_() {
    *LEBHelperTest_WriteAndDecode_i64v_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7722);
            <basic_string<i8>>::ctor_0(t_1.p(), c"LEBHelperTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"WriteAndDecode_i64v".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        164,
                    );
                    t_2.live()
                },
                GetTypeId_LEBHelperTest(),
                SuiteApiResolver::<LEBHelperTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    164,
                ),
                SuiteApiResolver::<LEBHelperTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/wasm/leb-helper-unittest.cc".as_ptr(),
                    164,
                ),
                unique_ptr_7722::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<LEBHelperTest_WriteAndDecode_i64v_Test>>(
                        TestFactoryImpl::<LEBHelperTest_WriteAndDecode_i64v_Test>::internal_new_2f08c(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl LEBHelperTest_WriteAndDecode_i64v_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { LEBHelperTest::dtor(this as *mut LEBHelperTest); }
}
