// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/bits-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_23ae_623ae, __Cr_unique_ptr_a719_9a719, make_unique_T_712, unique_ptr_09f0, unique_ptr_1784,
    unique_ptr_2d68, unique_ptr_2ee7, unique_ptr_2ef2, unique_ptr_3898, unique_ptr_427f, unique_ptr_4313,
    unique_ptr_5f40, unique_ptr_66fc, unique_ptr_7322, unique_ptr_77be, unique_ptr_7ce1, unique_ptr_8059,
    unique_ptr_8205, unique_ptr_8eb7, unique_ptr_8fe4, unique_ptr_97b4, unique_ptr_99b0, unique_ptr_9bea,
    unique_ptr_9d56, unique_ptr_adb3, unique_ptr_bb16, unique_ptr_ed89,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::bits::{
    CountTrailingZeros_usize_64, IsPowerOfTwo_usize, RotateRight32, RotateRight64, SignedAddOverflow32, SignedDiv32,
    SignedMod32, SignedMulHigh32, SignedMulHighAndAdd32, SignedSubOverflow32, UnsignedAddOverflow32, UnsignedDiv32,
    UnsignedMod32, WhichPowerOfTwo_usize,
};
use crate::src::copies::base::bits::{
    CountLeadingZeros_u16_16, CountLeadingZeros_u32_32, CountLeadingZeros_usize_64, CountPopulation_u16,
    CountPopulation_u32, CountPopulation_u8, CountPopulation_usize, CountTrailingZeros_i32_32,
    CountTrailingZeros_u32_32, IsPowerOfTwo_u32, WhichPowerOfTwo_i32, WhichPowerOfTwo_isize, WhichPowerOfTwo_u32,
};
use crate::test_::unittests::copies::src::base::bits::CountTrailingZeros_u16_16;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, ScopedTrace, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountPopulation8_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountPopulation8_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountPopulation8_Test),
    pub delete: unsafe fn(*mut Bits_CountPopulation8_Test),
    pub SetUp: unsafe fn(*mut Bits_CountPopulation8_Test),
    pub TearDown: unsafe fn(*mut Bits_CountPopulation8_Test),
    pub TestBody: unsafe fn(*mut Bits_CountPopulation8_Test),
    pub Setup: unsafe fn(*mut Bits_CountPopulation8_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountPopulation8_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountPopulation8_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountPopulation8_Test_vtable {
            destroy: Bits_CountPopulation8_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountPopulation8_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountPopulation8_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountPopulation8_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountPopulation8_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountPopulation(uint8_t{0})".as_ptr(),
                &0,
                &CountPopulation_u8(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountPopulation(uint8_t{1})".as_ptr(),
                &1,
                &CountPopulation_u8(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"CountPopulation(uint8_t{0x11})".as_ptr(),
                &2,
                &CountPopulation_u8(0x11),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountPopulation(uint8_t{0x0F})".as_ptr(),
                &4,
                &CountPopulation_u8(0x0F),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"6u".as_ptr(),
                c"CountPopulation(uint8_t{0x3F})".as_ptr(),
                &6,
                &CountPopulation_u8(0x3F),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"CountPopulation(uint8_t{0xFF})".as_ptr(),
                &8,
                &CountPopulation_u8(0xFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static Bits_CountPopulation8_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountPopulation8_Test_test_info_() {
    *Bits_CountPopulation8_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1784);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountPopulation8".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    21,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                21,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                21,
            ),
            unique_ptr_1784::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountPopulation8_Test>>(TestFactoryImpl::<
                    Bits_CountPopulation8_Test,
                >::internal_new_cd722(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountPopulation8_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountPopulation16_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountPopulation16_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountPopulation16_Test),
    pub delete: unsafe fn(*mut Bits_CountPopulation16_Test),
    pub SetUp: unsafe fn(*mut Bits_CountPopulation16_Test),
    pub TearDown: unsafe fn(*mut Bits_CountPopulation16_Test),
    pub TestBody: unsafe fn(*mut Bits_CountPopulation16_Test),
    pub Setup: unsafe fn(*mut Bits_CountPopulation16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountPopulation16_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountPopulation16_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountPopulation16_Test_vtable {
            destroy: Bits_CountPopulation16_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountPopulation16_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountPopulation16_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountPopulation16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountPopulation16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountPopulation(uint16_t{0})".as_ptr(),
                &0,
                &CountPopulation_u16(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountPopulation(uint16_t{1})".as_ptr(),
                &1,
                &CountPopulation_u16(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountPopulation(uint16_t{0x1111})".as_ptr(),
                &4,
                &CountPopulation_u16(0x1111),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"CountPopulation(uint16_t{0xF0F0})".as_ptr(),
                &8,
                &CountPopulation_u16(0xF0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"12u".as_ptr(),
                c"CountPopulation(uint16_t{0xF0FF})".as_ptr(),
                &12,
                &CountPopulation_u16(0xF0FF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountPopulation(uint16_t{0xFFFF})".as_ptr(),
                &16,
                &CountPopulation_u16(0xFFFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static Bits_CountPopulation16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountPopulation16_Test_test_info_() {
    *Bits_CountPopulation16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_97b4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountPopulation16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_97b4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountPopulation16_Test>>(TestFactoryImpl::<
                    Bits_CountPopulation16_Test,
                >::internal_new_ed1ca(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountPopulation16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountPopulation32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountPopulation32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountPopulation32_Test),
    pub delete: unsafe fn(*mut Bits_CountPopulation32_Test),
    pub SetUp: unsafe fn(*mut Bits_CountPopulation32_Test),
    pub TearDown: unsafe fn(*mut Bits_CountPopulation32_Test),
    pub TestBody: unsafe fn(*mut Bits_CountPopulation32_Test),
    pub Setup: unsafe fn(*mut Bits_CountPopulation32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountPopulation32_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountPopulation32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountPopulation32_Test_vtable {
            destroy: Bits_CountPopulation32_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountPopulation32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountPopulation32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountPopulation32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountPopulation32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountPopulation(uint32_t{0})".as_ptr(),
                &0,
                &CountPopulation_u32(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountPopulation(uint32_t{1})".as_ptr(),
                &1,
                &CountPopulation_u32(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"CountPopulation(uint32_t{0x11111111})".as_ptr(),
                &8,
                &CountPopulation_u32(0x11111111),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountPopulation(uint32_t{0xF0F0F0F0})".as_ptr(),
                &16,
                &CountPopulation_u32(0xF0F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"24u".as_ptr(),
                c"CountPopulation(uint32_t{0xFFF0F0FF})".as_ptr(),
                &24,
                &CountPopulation_u32(0xFFF0F0FF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountPopulation(uint32_t{0xFFFFFFFF})".as_ptr(),
                &32,
                &CountPopulation_u32(0xFFFFFFFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static Bits_CountPopulation32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountPopulation32_Test_test_info_() {
    *Bits_CountPopulation32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_09f0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountPopulation32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    39,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                39,
            ),
            unique_ptr_09f0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountPopulation32_Test>>(TestFactoryImpl::<
                    Bits_CountPopulation32_Test,
                >::internal_new_459b1(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountPopulation32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountPopulation64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountPopulation64_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountPopulation64_Test),
    pub delete: unsafe fn(*mut Bits_CountPopulation64_Test),
    pub SetUp: unsafe fn(*mut Bits_CountPopulation64_Test),
    pub TearDown: unsafe fn(*mut Bits_CountPopulation64_Test),
    pub TestBody: unsafe fn(*mut Bits_CountPopulation64_Test),
    pub Setup: unsafe fn(*mut Bits_CountPopulation64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountPopulation64_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountPopulation64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountPopulation64_Test_vtable {
            destroy: Bits_CountPopulation64_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountPopulation64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountPopulation64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountPopulation64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountPopulation64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountPopulation(uint64_t{0})".as_ptr(),
                &0,
                &CountPopulation_usize(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"CountPopulation(uint64_t{1})".as_ptr(),
                &1,
                &CountPopulation_usize(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"CountPopulation(uint64_t{0x8000000000000001})".as_ptr(),
                &2,
                &CountPopulation_usize(0x8000000000000001),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"8u".as_ptr(),
                c"CountPopulation(uint64_t{0x11111111})".as_ptr(),
                &8,
                &CountPopulation_usize(0x11111111),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        52,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountPopulation(uint64_t{0xF0F0F0F0})".as_ptr(),
                &16,
                &CountPopulation_usize(0xF0F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"24u".as_ptr(),
                c"CountPopulation(uint64_t{0xFFF0F0FF})".as_ptr(),
                &24,
                &CountPopulation_usize(0xFFF0F0FF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountPopulation(uint64_t{0xFFFFFFFF})".as_ptr(),
                &32,
                &CountPopulation_usize(0xFFFFFFFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountPopulation(uint64_t{0x1111111111111111})".as_ptr(),
                &16,
                &CountPopulation_usize(0x1111111111111111),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountPopulation(uint64_t{0xF0F0F0F0F0F0F0F0})".as_ptr(),
                &32,
                &CountPopulation_usize(0xF0F0F0F0F0F0F0F0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"48u".as_ptr(),
                c"CountPopulation(uint64_t{0xFFF0F0FFFFF0F0FF})".as_ptr(),
                &48,
                &CountPopulation_usize(0xFFF0F0FFFFF0F0FF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"CountPopulation(uint64_t{0xFFFFFFFFFFFFFFFF})".as_ptr(),
                &64,
                &CountPopulation_usize(0xFFFFFFFFFFFFFFFF),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
    }
}

pub static Bits_CountPopulation64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountPopulation64_Test_test_info_() {
    *Bits_CountPopulation64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3898);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountPopulation64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    48,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                48,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                48,
            ),
            unique_ptr_3898::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountPopulation64_Test>>(TestFactoryImpl::<
                    Bits_CountPopulation64_Test,
                >::internal_new_dff1e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountPopulation64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountLeadingZeros16_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountLeadingZeros16_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountLeadingZeros16_Test),
    pub delete: unsafe fn(*mut Bits_CountLeadingZeros16_Test),
    pub SetUp: unsafe fn(*mut Bits_CountLeadingZeros16_Test),
    pub TearDown: unsafe fn(*mut Bits_CountLeadingZeros16_Test),
    pub TestBody: unsafe fn(*mut Bits_CountLeadingZeros16_Test),
    pub Setup: unsafe fn(*mut Bits_CountLeadingZeros16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountLeadingZeros16_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountLeadingZeros16_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountLeadingZeros16_Test_vtable {
            destroy: Bits_CountLeadingZeros16_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountLeadingZeros16_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountLeadingZeros16_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountLeadingZeros16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountLeadingZeros16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountLeadingZeros(uint16_t{0})".as_ptr(),
                &16,
                &CountLeadingZeros_u16_16(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"15u".as_ptr(),
                c"CountLeadingZeros(uint16_t{1})".as_ptr(),
                &15,
                &CountLeadingZeros_u16_16(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut shift_i: u16 = 0;
        while shift_i <= 15 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_65, ScopedTrace);
                        {
                            rt::temp!(t_7, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_65,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                65,
                                Message::op_shl_u16(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_7.p());
                                                t_7.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_65 = rt::guard(gtest_trace_65);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"15u - shift".as_ptr(),
                                    c"CountLeadingZeros(static_cast<uint16_t>(1 << shift))".as_ptr(),
                                    &15u32.wrapping_sub(shift as u32),
                                    &CountLeadingZeros_u16_16(1i32.wrapping_shl(shift as u32) as u16),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            67,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountLeadingZeros(uint16_t{0x0F0F})".as_ptr(),
                &4,
                &CountLeadingZeros_u16_16(0x0F0F),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static Bits_CountLeadingZeros16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountLeadingZeros16_Test_test_info_() {
    *Bits_CountLeadingZeros16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_99b0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountLeadingZeros16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    62,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                62,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                62,
            ),
            unique_ptr_99b0::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountLeadingZeros16_Test>>(TestFactoryImpl::<
                    Bits_CountLeadingZeros16_Test,
                >::internal_new_ca079(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountLeadingZeros16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountLeadingZeros32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountLeadingZeros32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountLeadingZeros32_Test),
    pub delete: unsafe fn(*mut Bits_CountLeadingZeros32_Test),
    pub SetUp: unsafe fn(*mut Bits_CountLeadingZeros32_Test),
    pub TearDown: unsafe fn(*mut Bits_CountLeadingZeros32_Test),
    pub TestBody: unsafe fn(*mut Bits_CountLeadingZeros32_Test),
    pub Setup: unsafe fn(*mut Bits_CountLeadingZeros32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountLeadingZeros32_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountLeadingZeros32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountLeadingZeros32_Test_vtable {
            destroy: Bits_CountLeadingZeros32_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountLeadingZeros32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountLeadingZeros32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountLeadingZeros32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountLeadingZeros32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountLeadingZeros(uint32_t{0})".as_ptr(),
                &32,
                &CountLeadingZeros_u32_32(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        73,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"31u".as_ptr(),
                c"CountLeadingZeros(uint32_t{1})".as_ptr(),
                &31,
                &CountLeadingZeros_u32_32(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        74,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_75, ScopedTrace);
                        {
                            rt::temp!(t_7, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_75,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                75,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_7.p());
                                                t_7.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_75 = rt::guard(gtest_trace_75);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"31u - shift".as_ptr(),
                                    c"CountLeadingZeros(uint32_t{1} << shift)".as_ptr(),
                                    &31u32.wrapping_sub(shift),
                                    &CountLeadingZeros_u32_32(1u32.wrapping_shl(shift)),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            76,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountLeadingZeros(uint32_t{0x0F0F0F0F})".as_ptr(),
                &4,
                &CountLeadingZeros_u32_32(0x0F0F0F0F),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static Bits_CountLeadingZeros32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountLeadingZeros32_Test_test_info_() {
    *Bits_CountLeadingZeros32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ed89);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountLeadingZeros32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    72,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                72,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                72,
            ),
            unique_ptr_ed89::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountLeadingZeros32_Test>>(TestFactoryImpl::<
                    Bits_CountLeadingZeros32_Test,
                >::internal_new_349fe(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountLeadingZeros32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountLeadingZeros64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountLeadingZeros64_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountLeadingZeros64_Test),
    pub delete: unsafe fn(*mut Bits_CountLeadingZeros64_Test),
    pub SetUp: unsafe fn(*mut Bits_CountLeadingZeros64_Test),
    pub TearDown: unsafe fn(*mut Bits_CountLeadingZeros64_Test),
    pub TestBody: unsafe fn(*mut Bits_CountLeadingZeros64_Test),
    pub Setup: unsafe fn(*mut Bits_CountLeadingZeros64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountLeadingZeros64_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountLeadingZeros64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountLeadingZeros64_Test_vtable {
            destroy: Bits_CountLeadingZeros64_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountLeadingZeros64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountLeadingZeros64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountLeadingZeros64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountLeadingZeros64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"CountLeadingZeros(uint64_t{0})".as_ptr(),
                &64,
                &CountLeadingZeros_usize_64(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"63u".as_ptr(),
                c"CountLeadingZeros(uint64_t{1})".as_ptr(),
                &63,
                &CountLeadingZeros_usize_64(1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_84, ScopedTrace);
                        {
                            rt::temp!(t_7, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_84,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                84,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_7.p());
                                                t_7.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_84 = rt::guard(gtest_trace_84);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"63u - shift".as_ptr(),
                                    c"CountLeadingZeros(uint64_t{1} << shift)".as_ptr(),
                                    &63u32.wrapping_sub(shift),
                                    &CountLeadingZeros_usize_64(1usize.wrapping_shl(shift)),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            85,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"36u".as_ptr(),
                c"CountLeadingZeros(uint64_t{0x0F0F0F0F})".as_ptr(),
                &36,
                &CountLeadingZeros_usize_64(0x0F0F0F0F),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountLeadingZeros(uint64_t{0x0F0F0F0F00000000})".as_ptr(),
                &4,
                &CountLeadingZeros_usize_64(0x0F0F0F0F00000000),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static Bits_CountLeadingZeros64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountLeadingZeros64_Test_test_info_() {
    *Bits_CountLeadingZeros64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9d56);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountLeadingZeros64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    81,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                81,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                81,
            ),
            unique_ptr_9d56::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountLeadingZeros64_Test>>(TestFactoryImpl::<
                    Bits_CountLeadingZeros64_Test,
                >::internal_new_3745d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountLeadingZeros64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountTrailingZeros16_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountTrailingZeros16_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountTrailingZeros16_Test),
    pub delete: unsafe fn(*mut Bits_CountTrailingZeros16_Test),
    pub SetUp: unsafe fn(*mut Bits_CountTrailingZeros16_Test),
    pub TearDown: unsafe fn(*mut Bits_CountTrailingZeros16_Test),
    pub TestBody: unsafe fn(*mut Bits_CountTrailingZeros16_Test),
    pub Setup: unsafe fn(*mut Bits_CountTrailingZeros16_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountTrailingZeros16_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountTrailingZeros16_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountTrailingZeros16_Test_vtable {
            destroy: Bits_CountTrailingZeros16_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountTrailingZeros16_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountTrailingZeros16_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountTrailingZeros16_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountTrailingZeros16_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"16u".as_ptr(),
                c"CountTrailingZeros(uint16_t{0})".as_ptr(),
                &16,
                &CountTrailingZeros_u16_16(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        92,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"15u".as_ptr(),
                c"CountTrailingZeros(uint16_t{0x8000})".as_ptr(),
                &15,
                &CountTrailingZeros_u16_16(0x8000),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        93,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut shift_i: u16 = 0;
        while shift_i <= 15 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_94, ScopedTrace);
                        {
                            rt::temp!(t_7, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_94,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                94,
                                Message::op_shl_u16(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_7.p());
                                                t_7.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_94 = rt::guard(gtest_trace_94);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u16_u32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"CountTrailingZeros(static_cast<uint16_t>(1 << shift))".as_ptr(),
                                    &raw const shift,
                                    &CountTrailingZeros_u16_16(1i32.wrapping_shl(shift as u32) as u16),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            95,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountTrailingZeros(uint16_t{0xF0F0u})".as_ptr(),
                &4,
                &CountTrailingZeros_u16_16(0xF0F0),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static Bits_CountTrailingZeros16_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountTrailingZeros16_Test_test_info_() {
    *Bits_CountTrailingZeros16_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9bea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountTrailingZeros16".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                91,
            ),
            unique_ptr_9bea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountTrailingZeros16_Test>>(TestFactoryImpl::<
                    Bits_CountTrailingZeros16_Test,
                >::internal_new_81bb4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountTrailingZeros16_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountTrailingZerosu32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountTrailingZerosu32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountTrailingZerosu32_Test),
    pub delete: unsafe fn(*mut Bits_CountTrailingZerosu32_Test),
    pub SetUp: unsafe fn(*mut Bits_CountTrailingZerosu32_Test),
    pub TearDown: unsafe fn(*mut Bits_CountTrailingZerosu32_Test),
    pub TestBody: unsafe fn(*mut Bits_CountTrailingZerosu32_Test),
    pub Setup: unsafe fn(*mut Bits_CountTrailingZerosu32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountTrailingZerosu32_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountTrailingZerosu32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountTrailingZerosu32_Test_vtable {
            destroy: Bits_CountTrailingZerosu32_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountTrailingZerosu32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountTrailingZerosu32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountTrailingZerosu32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountTrailingZerosu32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountTrailingZeros(uint32_t{0})".as_ptr(),
                &32,
                &CountTrailingZeros_u32_32(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"31u".as_ptr(),
                c"CountTrailingZeros(uint32_t{0x80000000})".as_ptr(),
                &31,
                &CountTrailingZeros_u32_32(0x80000000),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_103, ScopedTrace);
                        {
                            rt::temp!(t_7, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_103,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                103,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_7.p());
                                                t_7.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_103 = rt::guard(gtest_trace_103);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"CountTrailingZeros(uint32_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &CountTrailingZeros_u32_32(1u32.wrapping_shl(shift)),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            104,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountTrailingZeros(uint32_t{0xF0F0F0F0u})".as_ptr(),
                &4,
                &CountTrailingZeros_u32_32(0xF0F0F0F0),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static Bits_CountTrailingZerosu32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountTrailingZerosu32_Test_test_info_() {
    *Bits_CountTrailingZerosu32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5f40);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountTrailingZerosu32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    100,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                100,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                100,
            ),
            unique_ptr_5f40::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountTrailingZerosu32_Test>>(TestFactoryImpl::<
                    Bits_CountTrailingZerosu32_Test,
                >::internal_new_ad59b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountTrailingZerosu32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountTrailingZerosi32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountTrailingZerosi32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountTrailingZerosi32_Test),
    pub delete: unsafe fn(*mut Bits_CountTrailingZerosi32_Test),
    pub SetUp: unsafe fn(*mut Bits_CountTrailingZerosi32_Test),
    pub TearDown: unsafe fn(*mut Bits_CountTrailingZerosi32_Test),
    pub TestBody: unsafe fn(*mut Bits_CountTrailingZerosi32_Test),
    pub Setup: unsafe fn(*mut Bits_CountTrailingZerosi32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountTrailingZerosi32_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountTrailingZerosi32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountTrailingZerosi32_Test_vtable {
            destroy: Bits_CountTrailingZerosi32_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountTrailingZerosi32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountTrailingZerosi32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountTrailingZerosi32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountTrailingZerosi32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"32u".as_ptr(),
                c"CountTrailingZeros(int32_t{0})".as_ptr(),
                &32,
                &CountTrailingZeros_i32_32(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_111, ScopedTrace);
                        {
                            rt::temp!(t_4, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_111,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                111,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_4.p());
                                                t_4.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_111 = rt::guard(gtest_trace_111);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"CountTrailingZeros(int32_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &CountTrailingZeros_i32_32(1i32.wrapping_shl(shift)),
                                );
                                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_5, Message);
                                        rt::temp!(t_7, AssertHelper);
                                        Message::ctor(t_5.p());
                                        let a_6 = t_5.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_7.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            112,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_7.live(), a_6);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountTrailingZeros(int32_t{0x70F0F0F0u})".as_ptr(),
                &4,
                &CountTrailingZeros_i32_32(0x70F0F0F0),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        114,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"CountTrailingZeros(int32_t{-4})".as_ptr(),
                &2,
                &CountTrailingZeros_i32_32(-4),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"CountTrailingZeros(int32_t{-1})".as_ptr(),
                &0,
                &CountTrailingZeros_i32_32(-1),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static Bits_CountTrailingZerosi32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountTrailingZerosi32_Test_test_info_() {
    *Bits_CountTrailingZerosi32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77be);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountTrailingZerosi32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                109,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                109,
            ),
            unique_ptr_77be::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountTrailingZerosi32_Test>>(TestFactoryImpl::<
                    Bits_CountTrailingZerosi32_Test,
                >::internal_new_fb658(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountTrailingZerosi32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountTrailingZeros64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_CountTrailingZeros64_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_CountTrailingZeros64_Test),
    pub delete: unsafe fn(*mut Bits_CountTrailingZeros64_Test),
    pub SetUp: unsafe fn(*mut Bits_CountTrailingZeros64_Test),
    pub TearDown: unsafe fn(*mut Bits_CountTrailingZeros64_Test),
    pub TestBody: unsafe fn(*mut Bits_CountTrailingZeros64_Test),
    pub Setup: unsafe fn(*mut Bits_CountTrailingZeros64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_CountTrailingZeros64_Test_VTABLE: rt::Const<(rt::VTable<Bits_CountTrailingZeros64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_CountTrailingZeros64_Test_vtable {
            destroy: Bits_CountTrailingZeros64_Test::dtor,
            delete: |p0| unsafe {
                Bits_CountTrailingZeros64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_CountTrailingZeros64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_CountTrailingZeros64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_CountTrailingZeros64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"64u".as_ptr(),
                c"CountTrailingZeros(uint64_t{0})".as_ptr(),
                &64,
                &CountTrailingZeros_usize_64(0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"63u".as_ptr(),
                c"CountTrailingZeros(uint64_t{0x8000000000000000})".as_ptr(),
                &63,
                &CountTrailingZeros_usize_64(0x8000000000000000),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_122, ScopedTrace);
                        {
                            rt::temp!(t_7, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_122,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                122,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_7.p());
                                                t_7.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_122 = rt::guard(gtest_trace_122);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"CountTrailingZeros(uint64_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &CountTrailingZeros_usize_64(1usize.wrapping_shl(shift)),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            123,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"4u".as_ptr(),
                c"CountTrailingZeros(uint64_t{0xF0F0F0F0})".as_ptr(),
                &4,
                &CountTrailingZeros_usize_64(0xF0F0F0F0),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"36u".as_ptr(),
                c"CountTrailingZeros(uint64_t{0xF0F0F0F000000000})".as_ptr(),
                &36,
                &CountTrailingZeros_usize_64(0xF0F0F0F000000000),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static Bits_CountTrailingZeros64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_CountTrailingZeros64_Test_test_info_() {
    *Bits_CountTrailingZeros64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_adb3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CountTrailingZeros64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                119,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                119,
            ),
            unique_ptr_adb3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_CountTrailingZeros64_Test>>(TestFactoryImpl::<
                    Bits_CountTrailingZeros64_Test,
                >::internal_new_e566f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_CountTrailingZeros64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_IsPowerOfTwo32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_IsPowerOfTwo32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_IsPowerOfTwo32_Test),
    pub delete: unsafe fn(*mut Bits_IsPowerOfTwo32_Test),
    pub SetUp: unsafe fn(*mut Bits_IsPowerOfTwo32_Test),
    pub TearDown: unsafe fn(*mut Bits_IsPowerOfTwo32_Test),
    pub TestBody: unsafe fn(*mut Bits_IsPowerOfTwo32_Test),
    pub Setup: unsafe fn(*mut Bits_IsPowerOfTwo32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_IsPowerOfTwo32_Test_VTABLE: rt::Const<(rt::VTable<Bits_IsPowerOfTwo32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_IsPowerOfTwo32_Test_vtable {
            destroy: Bits_IsPowerOfTwo32_Test::dtor,
            delete: |p0| unsafe {
                Bits_IsPowerOfTwo32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_IsPowerOfTwo32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_IsPowerOfTwo32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_IsPowerOfTwo32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_u32(0)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        130,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPowerOfTwo(0U)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_131, ScopedTrace);
                        {
                            rt::temp!(t_5, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_131,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                131,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_5.p());
                                                t_5.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_131 = rt::guard(gtest_trace_131);
                        while !shift_done {
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_u32(
                                        1u32.wrapping_shl(shift),
                                    )),
                                    expected_result: true,
                                };
                                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_6, Message);
                                        rt::temp!(t_9, basic_string<i8>);
                                        rt::temp!(t_8, AssertHelper);
                                        Message::ctor(t_6.p());
                                        let a_7 = t_6.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_8.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size_: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            132,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_9.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo(1U << shift)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_9.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_8.live(), a_7);
                                    }
                                }
                            }
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_u32(
                                        1u32.wrapping_shl(shift).wrapping_add(5),
                                    )),
                                    expected_result: false,
                                };
                                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_10, Message);
                                        rt::temp!(t_13, basic_string<i8>);
                                        rt::temp!(t_12, AssertHelper);
                                        Message::ctor(t_10.p());
                                        let a_11 = t_10.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_12.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size_: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            133,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_13.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo((1U << shift) + 5U)".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_13.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_12.live(), a_11);
                                    }
                                }
                            }
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_u32(
                                        !1u32.wrapping_shl(shift),
                                    )),
                                    expected_result: false,
                                };
                                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_14, Message);
                                        rt::temp!(t_17, basic_string<i8>);
                                        rt::temp!(t_16, AssertHelper);
                                        Message::ctor(t_14.p());
                                        let a_15 = t_14.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_16.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size_: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            134,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_17.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo(~(1U << shift))".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_17.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_16.live(), a_15);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        let mut shift_i: u32 = 2;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_136, ScopedTrace);
                        {
                            rt::temp!(t_18, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_136,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                136,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_18.p());
                                                t_18.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_136 = rt::guard(gtest_trace_136);
                        while !shift_done {
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_u32(
                                        1u32.wrapping_shl(shift).wrapping_sub(1),
                                    )),
                                    expected_result: false,
                                };
                                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_19, Message);
                                        rt::temp!(t_22, basic_string<i8>);
                                        rt::temp!(t_21, AssertHelper);
                                        Message::ctor(t_19.p());
                                        let a_20 = t_19.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_21.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size_: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            137,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_22.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo((1U << shift) - 1U)".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_22.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_21.live(), a_20);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_u32(0xFFFFFFFF)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPowerOfTwo(0xFFFFFFFF)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }
}

pub static Bits_IsPowerOfTwo32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_IsPowerOfTwo32_Test_test_info_() {
    *Bits_IsPowerOfTwo32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_a719_9a719);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsPowerOfTwo32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    129,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                129,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                129,
            ),
            __Cr_unique_ptr_a719_9a719::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_IsPowerOfTwo32_Test>>(TestFactoryImpl::<
                    Bits_IsPowerOfTwo32_Test,
                >::internal_new_3edad(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_IsPowerOfTwo32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_IsPowerOfTwo64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_IsPowerOfTwo64_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_IsPowerOfTwo64_Test),
    pub delete: unsafe fn(*mut Bits_IsPowerOfTwo64_Test),
    pub SetUp: unsafe fn(*mut Bits_IsPowerOfTwo64_Test),
    pub TearDown: unsafe fn(*mut Bits_IsPowerOfTwo64_Test),
    pub TestBody: unsafe fn(*mut Bits_IsPowerOfTwo64_Test),
    pub Setup: unsafe fn(*mut Bits_IsPowerOfTwo64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_IsPowerOfTwo64_Test_VTABLE: rt::Const<(rt::VTable<Bits_IsPowerOfTwo64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_IsPowerOfTwo64_Test_vtable {
            destroy: Bits_IsPowerOfTwo64_Test::dtor,
            delete: |p0| unsafe {
                Bits_IsPowerOfTwo64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_IsPowerOfTwo64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_IsPowerOfTwo64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_IsPowerOfTwo64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_usize(0)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        143,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPowerOfTwo(uint64_t{0})".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut shift_i: u32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_144, ScopedTrace);
                        {
                            rt::temp!(t_5, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_144,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                144,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_5.p());
                                                t_5.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_144 = rt::guard(gtest_trace_144);
                        while !shift_done {
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_usize(
                                        1usize.wrapping_shl(shift),
                                    )),
                                    expected_result: true,
                                };
                                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_6, Message);
                                        rt::temp!(t_9, basic_string<i8>);
                                        rt::temp!(t_8, AssertHelper);
                                        Message::ctor(t_6.p());
                                        let a_7 = t_6.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_8.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size_: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            145,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_9.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo(uint64_t{1} << shift)".as_ptr(),
                                                    c"false".as_ptr(),
                                                    c"true".as_ptr(),
                                                );
                                                t_9.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_8.live(), a_7);
                                    }
                                }
                            }
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_usize(
                                        1usize.wrapping_shl(shift).wrapping_add(5),
                                    )),
                                    expected_result: false,
                                };
                                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_10, Message);
                                        rt::temp!(t_13, basic_string<i8>);
                                        rt::temp!(t_12, AssertHelper);
                                        Message::ctor(t_10.p());
                                        let a_11 = t_10.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_12.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size_: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            146,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_13.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo((uint64_t{1} << shift) + 5U)".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_13.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_12.live(), a_11);
                                    }
                                }
                            }
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_usize(
                                        !1usize.wrapping_shl(shift),
                                    )),
                                    expected_result: false,
                                };
                                let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_14, Message);
                                        rt::temp!(t_17, basic_string<i8>);
                                        rt::temp!(t_16, AssertHelper);
                                        Message::ctor(t_14.p());
                                        let a_15 = t_14.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_16.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size_: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            147,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_17.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo(~(uint64_t{1} << shift))".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_17.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_16.live(), a_15);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        let mut shift_i: u32 = 2;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_149, ScopedTrace);
                        {
                            rt::temp!(t_18, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_149,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                149,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_18.p());
                                                t_18.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_149 = rt::guard(gtest_trace_149);
                        while !shift_done {
                            {
                                let mut gtest_are_ = AssertionResultExpectation {
                                    assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_usize(
                                        1usize.wrapping_shl(shift).wrapping_sub(1),
                                    )),
                                    expected_result: false,
                                };
                                let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                    {
                                        rt::temp!(t_19, Message);
                                        rt::temp!(t_22, basic_string<i8>);
                                        rt::temp!(t_21, AssertHelper);
                                        Message::ctor(t_19.p());
                                        let a_20 = t_19.live() as *const Message;
                                        AssertHelper::ctor_string_view(
                                            t_21.p(),
                                            TestPartResult::kNonFatalFailure,
                                            basic_string_view::<i8, char_traits_i8> {
                                                __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                __size_: 42,
                                                _of: std::marker::PhantomData,
                                            },
                                            150,
                                            <basic_string<i8>>::to_string_view({
                                                GetBoolAssertionFailureMessage(
                                                    t_22.p(),
                                                    &raw const gtest_are_.assertion_result,
                                                    c"IsPowerOfTwo((uint64_t{1} << shift) - 1U)".as_ptr(),
                                                    c"true".as_ptr(),
                                                    c"false".as_ptr(),
                                                );
                                                t_22.live()
                                            }),
                                        );
                                        AssertHelper::op_assign(t_21.live(), a_20);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(IsPowerOfTwo_usize(0xFFFFFFFFFFFFFFFF)),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_26, basic_string<i8>);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_26.p(),
                                &raw const gtest_are_.assertion_result,
                                c"IsPowerOfTwo(uint64_t{0xFFFFFFFFFFFFFFFF})".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_26.live()
                        }),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
    }
}

pub static Bits_IsPowerOfTwo64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_IsPowerOfTwo64_Test_test_info_() {
    *Bits_IsPowerOfTwo64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8059);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IsPowerOfTwo64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    142,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                142,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                142,
            ),
            unique_ptr_8059::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_IsPowerOfTwo64_Test>>(TestFactoryImpl::<
                    Bits_IsPowerOfTwo64_Test,
                >::internal_new_6564c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_IsPowerOfTwo64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_WhichPowerOfTwo32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_WhichPowerOfTwo32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_WhichPowerOfTwo32_Test),
    pub delete: unsafe fn(*mut Bits_WhichPowerOfTwo32_Test),
    pub SetUp: unsafe fn(*mut Bits_WhichPowerOfTwo32_Test),
    pub TearDown: unsafe fn(*mut Bits_WhichPowerOfTwo32_Test),
    pub TestBody: unsafe fn(*mut Bits_WhichPowerOfTwo32_Test),
    pub Setup: unsafe fn(*mut Bits_WhichPowerOfTwo32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_WhichPowerOfTwo32_Test_VTABLE: rt::Const<(rt::VTable<Bits_WhichPowerOfTwo32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_WhichPowerOfTwo32_Test_vtable {
            destroy: Bits_WhichPowerOfTwo32_Test::dtor,
            delete: |p0| unsafe {
                Bits_WhichPowerOfTwo32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_WhichPowerOfTwo32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_WhichPowerOfTwo32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_WhichPowerOfTwo32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shift_i: i32 = 0;
        while shift_i <= 30 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_156, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_156,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                156,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_156 = rt::guard(gtest_trace_156);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"WhichPowerOfTwo(int32_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &WhichPowerOfTwo_i32(1i32.wrapping_shl(shift as u32)),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            157,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        let mut shift_i: i32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_159, ScopedTrace);
                        {
                            rt::temp!(t_5, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_159,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                159,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_5.p());
                                                t_5.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_159 = rt::guard(gtest_trace_159);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"WhichPowerOfTwo(uint32_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &WhichPowerOfTwo_u32(1u32.wrapping_shl(shift as u32)),
                                );
                                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_6, Message);
                                        rt::temp!(t_8, AssertHelper);
                                        Message::ctor(t_6.p());
                                        let a_7 = t_6.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_8.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            160,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_8.live(), a_7);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
    }
}

pub static Bits_WhichPowerOfTwo32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_WhichPowerOfTwo32_Test_test_info_() {
    *Bits_WhichPowerOfTwo32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_66fc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WhichPowerOfTwo32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    155,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                155,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                155,
            ),
            unique_ptr_66fc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_WhichPowerOfTwo32_Test>>(TestFactoryImpl::<
                    Bits_WhichPowerOfTwo32_Test,
                >::internal_new_45659(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_WhichPowerOfTwo32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_WhichPowerOfTwo64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_WhichPowerOfTwo64_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_WhichPowerOfTwo64_Test),
    pub delete: unsafe fn(*mut Bits_WhichPowerOfTwo64_Test),
    pub SetUp: unsafe fn(*mut Bits_WhichPowerOfTwo64_Test),
    pub TearDown: unsafe fn(*mut Bits_WhichPowerOfTwo64_Test),
    pub TestBody: unsafe fn(*mut Bits_WhichPowerOfTwo64_Test),
    pub Setup: unsafe fn(*mut Bits_WhichPowerOfTwo64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_WhichPowerOfTwo64_Test_VTABLE: rt::Const<(rt::VTable<Bits_WhichPowerOfTwo64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_WhichPowerOfTwo64_Test_vtable {
            destroy: Bits_WhichPowerOfTwo64_Test::dtor,
            delete: |p0| unsafe {
                Bits_WhichPowerOfTwo64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_WhichPowerOfTwo64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_WhichPowerOfTwo64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_WhichPowerOfTwo64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shift_i: i32 = 0;
        while shift_i <= 62 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_165, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_165,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                165,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_165 = rt::guard(gtest_trace_165);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"WhichPowerOfTwo(int64_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &WhichPowerOfTwo_isize(1isize.wrapping_shl(shift as u32)),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            166,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        let mut shift_i: i32 = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_168, ScopedTrace);
                        {
                            rt::temp!(t_5, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_168,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                168,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_5.p());
                                                t_5.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_168 = rt::guard(gtest_trace_168);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"shift".as_ptr(),
                                    c"WhichPowerOfTwo(uint64_t{1} << shift)".as_ptr(),
                                    &raw const shift,
                                    &WhichPowerOfTwo_usize(1usize.wrapping_shl(shift as u32)),
                                );
                                let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_6, Message);
                                        rt::temp!(t_8, AssertHelper);
                                        Message::ctor(t_6.p());
                                        let a_7 = t_6.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_8.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            169,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_8.live(), a_7);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
    }
}

pub static Bits_WhichPowerOfTwo64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_WhichPowerOfTwo64_Test_test_info_() {
    *Bits_WhichPowerOfTwo64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8eb7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WhichPowerOfTwo64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    164,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                164,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                164,
            ),
            unique_ptr_8eb7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_WhichPowerOfTwo64_Test>>(TestFactoryImpl::<
                    Bits_WhichPowerOfTwo64_Test,
                >::internal_new_51875(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_WhichPowerOfTwo64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_RotateRight32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_RotateRight32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_RotateRight32_Test),
    pub delete: unsafe fn(*mut Bits_RotateRight32_Test),
    pub SetUp: unsafe fn(*mut Bits_RotateRight32_Test),
    pub TearDown: unsafe fn(*mut Bits_RotateRight32_Test),
    pub TestBody: unsafe fn(*mut Bits_RotateRight32_Test),
    pub Setup: unsafe fn(*mut Bits_RotateRight32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_RotateRight32_Test_VTABLE: rt::Const<(rt::VTable<Bits_RotateRight32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_RotateRight32_Test_vtable {
            destroy: Bits_RotateRight32_Test::dtor,
            delete: |p0| unsafe {
                Bits_RotateRight32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_RotateRight32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_RotateRight32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_RotateRight32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shift_i: u32 = 0;
        while shift_i <= 31 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_175, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_175,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                175,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_175 = rt::guard(gtest_trace_175);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"0u".as_ptr(),
                                    c"RotateRight32(0u, shift)".as_ptr(),
                                    &0,
                                    &RotateRight32(0, shift),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            176,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RotateRight32(1, 0)".as_ptr(),
                &1,
                &RotateRight32(1, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        178,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RotateRight32(2, 1)".as_ptr(),
                &1,
                &RotateRight32(2, 1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0x80000000u".as_ptr(),
                c"RotateRight32(1, 1)".as_ptr(),
                &0x80000000,
                &RotateRight32(1, 1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static Bits_RotateRight32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_RotateRight32_Test_test_info_() {
    *Bits_RotateRight32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_4313);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RotateRight32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    174,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                174,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                174,
            ),
            unique_ptr_4313::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_RotateRight32_Test>>(TestFactoryImpl::<
                    Bits_RotateRight32_Test,
                >::internal_new_a1c9c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_RotateRight32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_RotateRight64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_RotateRight64_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_RotateRight64_Test),
    pub delete: unsafe fn(*mut Bits_RotateRight64_Test),
    pub SetUp: unsafe fn(*mut Bits_RotateRight64_Test),
    pub TearDown: unsafe fn(*mut Bits_RotateRight64_Test),
    pub TestBody: unsafe fn(*mut Bits_RotateRight64_Test),
    pub Setup: unsafe fn(*mut Bits_RotateRight64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_RotateRight64_Test_VTABLE: rt::Const<(rt::VTable<Bits_RotateRight64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_RotateRight64_Test_vtable {
            destroy: Bits_RotateRight64_Test::dtor,
            delete: |p0| unsafe {
                Bits_RotateRight64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_RotateRight64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_RotateRight64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_RotateRight64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut shift_i: usize = 0;
        while shift_i <= 63 {
            let mut shift_done = false;
            while !shift_done {
                let shift = shift_i;
                while !shift_done {
                    {
                        rt::local!(gtest_trace_185, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_185,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                185,
                                Message::op_shl_usize(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<6>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"shift".as_ptr() as *const [i8; 6],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    shift,
                                ),
                            );
                        }
                        let _gtest_trace_185 = rt::guard(gtest_trace_185);
                        while !shift_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_usize(
                                    &raw mut gtest_ar,
                                    c"0u".as_ptr(),
                                    c"RotateRight64(0u, shift)".as_ptr(),
                                    &0,
                                    &RotateRight64(0, shift),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            186,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                            shift_done = true;
                        }
                    }
                }
            }
            shift_i = shift_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RotateRight64(1, 0)".as_ptr(),
                &1,
                &RotateRight64(1, 0),
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        188,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"RotateRight64(2, 1)".as_ptr(),
                &1,
                &RotateRight64(2, 1),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"uint64_t{0x8000000000000000}".as_ptr(),
                c"RotateRight64(1, 1)".as_ptr(),
                &0x8000000000000000,
                &RotateRight64(1, 1),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
    }
}

pub static Bits_RotateRight64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_RotateRight64_Test_test_info_() {
    *Bits_RotateRight64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ee7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RotateRight64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    184,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                184,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                184,
            ),
            unique_ptr_2ee7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_RotateRight64_Test>>(TestFactoryImpl::<
                    Bits_RotateRight64_Test,
                >::internal_new_35444(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_RotateRight64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedAddOverflow32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedAddOverflow32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_SignedAddOverflow32_Test),
    pub delete: unsafe fn(*mut Bits_SignedAddOverflow32_Test),
    pub SetUp: unsafe fn(*mut Bits_SignedAddOverflow32_Test),
    pub TearDown: unsafe fn(*mut Bits_SignedAddOverflow32_Test),
    pub TestBody: unsafe fn(*mut Bits_SignedAddOverflow32_Test),
    pub Setup: unsafe fn(*mut Bits_SignedAddOverflow32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_SignedAddOverflow32_Test_VTABLE: rt::Const<(rt::VTable<Bits_SignedAddOverflow32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_SignedAddOverflow32_Test_vtable {
            destroy: Bits_SignedAddOverflow32_Test::dtor,
            delete: |p0| unsafe {
                Bits_SignedAddOverflow32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_SignedAddOverflow32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_SignedAddOverflow32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_SignedAddOverflow32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut val: i32 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignedAddOverflow32(0, 0, &raw mut val)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        196,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedAddOverflow32(0, 0, &val)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"val".as_ptr(), &0, &raw const val);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        197,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignedAddOverflow32(i32::MAX, 1, &raw mut val)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        199,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedAddOverflow32(std::numeric_limits<int32_t>::max(), 1, &val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::min()".as_ptr(),
                c"val".as_ptr(),
                &i32::MIN,
                &raw const val,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        200,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignedAddOverflow32(i32::MIN, -1, &raw mut val)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        202,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedAddOverflow32(std::numeric_limits<int32_t>::min(), -1, &val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::max()".as_ptr(),
                c"val".as_ptr(),
                &i32::MAX,
                &raw const val,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignedAddOverflow32(i32::MAX, i32::MAX, &raw mut val)),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_25, basic_string<i8>);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        205,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_25.p(), &raw const gtest_are_.assertion_result, c"SignedAddOverflow32(std::numeric_limits<int32_t>::max(), std::numeric_limits<int32_t>::max(), &val)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"-2".as_ptr(), c"val".as_ptr(), &-2, &raw const val);
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_207, ScopedTrace);
                        {
                            rt::temp!(t_29, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_207,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                207,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_29.p());
                                                t_29.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_207 = rt::guard(gtest_trace_207);
                        while !i_done {
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_208, ScopedTrace);
                                            {
                                                rt::temp!(t_30, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_208,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    208,
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_30.p());
                                                                    t_30.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_208 = rt::guard(gtest_trace_208);
                                            while !j_done {
                                                {
                                                    let mut gtest_are_ = AssertionResultExpectation {
                                                        assertion_result: AssertionResult::new_bool_0(
                                                            SignedAddOverflow32(i, j, &raw mut val),
                                                        ),
                                                        expected_result: false,
                                                    };
                                                    let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
                                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                        {
                                                            rt::temp!(t_31, Message);
                                                            rt::temp!(t_34, basic_string<i8>);
                                                            rt::temp!(t_33, AssertHelper);
                                                            Message::ctor(t_31.p());
                                                            let a_32 = t_31.live() as *const Message;
                                                            AssertHelper::ctor_string_view(
                                                                t_33.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                basic_string_view::<i8, char_traits_i8> {
                                                                    __data_:
                                                                        c"../../test/unittests/base/bits-unittest.cc"
                                                                            .as_ptr(),
                                                                    __size_: 42,
                                                                    _of: std::marker::PhantomData,
                                                                },
                                                                209,
                                                                <basic_string<i8>>::to_string_view({
                                                                    GetBoolAssertionFailureMessage(
                                                                        t_34.p(),
                                                                        &raw const gtest_are_.assertion_result,
                                                                        c"SignedAddOverflow32(i, j, &val)".as_ptr(),
                                                                        c"true".as_ptr(),
                                                                        c"false".as_ptr(),
                                                                    );
                                                                    t_34.live()
                                                                }),
                                                            );
                                                            AssertHelper::op_assign(t_33.live(), a_32);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"i + j".as_ptr(),
                                                        c"val".as_ptr(),
                                                        &i.wrapping_add(j),
                                                        &raw const val,
                                                    );
                                                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_35, Message);
                                                            rt::temp!(t_37, AssertHelper);
                                                            Message::ctor(t_35.p());
                                                            let a_36 = t_35.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_37.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                210,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_37.live(), a_36);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
    }
}

pub static Bits_SignedAddOverflow32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_SignedAddOverflow32_Test_test_info_() {
    *Bits_SignedAddOverflow32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7322);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignedAddOverflow32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    194,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                194,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                194,
            ),
            unique_ptr_7322::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_SignedAddOverflow32_Test>>(TestFactoryImpl::<
                    Bits_SignedAddOverflow32_Test,
                >::internal_new_7b802(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_SignedAddOverflow32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedSubOverflow32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedSubOverflow32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_SignedSubOverflow32_Test),
    pub delete: unsafe fn(*mut Bits_SignedSubOverflow32_Test),
    pub SetUp: unsafe fn(*mut Bits_SignedSubOverflow32_Test),
    pub TearDown: unsafe fn(*mut Bits_SignedSubOverflow32_Test),
    pub TestBody: unsafe fn(*mut Bits_SignedSubOverflow32_Test),
    pub Setup: unsafe fn(*mut Bits_SignedSubOverflow32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_SignedSubOverflow32_Test_VTABLE: rt::Const<(rt::VTable<Bits_SignedSubOverflow32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_SignedSubOverflow32_Test_vtable {
            destroy: Bits_SignedSubOverflow32_Test::dtor,
            delete: |p0| unsafe {
                Bits_SignedSubOverflow32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_SignedSubOverflow32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_SignedSubOverflow32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_SignedSubOverflow32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut val: i32 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignedSubOverflow32(0, 0, &raw mut val)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        218,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedSubOverflow32(0, 0, &val)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(&raw mut gtest_ar, c"0".as_ptr(), c"val".as_ptr(), &0, &raw const val);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        219,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignedSubOverflow32(i32::MIN, 1, &raw mut val)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        221,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedSubOverflow32(std::numeric_limits<int32_t>::min(), 1, &val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::max()".as_ptr(),
                c"val".as_ptr(),
                &i32::MAX,
                &raw const val,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        222,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SignedSubOverflow32(i32::MAX, -1, &raw mut val)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        224,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"SignedSubOverflow32(std::numeric_limits<int32_t>::max(), -1, &val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::min()".as_ptr(),
                c"val".as_ptr(),
                &i32::MIN,
                &raw const val,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_19, Message);
                    rt::temp!(t_21, AssertHelper);
                    Message::ctor(t_19.p());
                    let a_20 = t_19.live() as *const Message;
                    AssertHelper::ctor(
                        t_21.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        225,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_226, ScopedTrace);
                        {
                            rt::temp!(t_22, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_226,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                226,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_22.p());
                                                t_22.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_226 = rt::guard(gtest_trace_226);
                        while !i_done {
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_227, ScopedTrace);
                                            {
                                                rt::temp!(t_23, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_227,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    227,
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_23.p());
                                                                    t_23.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_227 = rt::guard(gtest_trace_227);
                                            while !j_done {
                                                {
                                                    let mut gtest_are_ = AssertionResultExpectation {
                                                        assertion_result: AssertionResult::new_bool_0(
                                                            SignedSubOverflow32(i, j, &raw mut val),
                                                        ),
                                                        expected_result: false,
                                                    };
                                                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                        {
                                                            rt::temp!(t_24, Message);
                                                            rt::temp!(t_27, basic_string<i8>);
                                                            rt::temp!(t_26, AssertHelper);
                                                            Message::ctor(t_24.p());
                                                            let a_25 = t_24.live() as *const Message;
                                                            AssertHelper::ctor_string_view(
                                                                t_26.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                basic_string_view::<i8, char_traits_i8> {
                                                                    __data_:
                                                                        c"../../test/unittests/base/bits-unittest.cc"
                                                                            .as_ptr(),
                                                                    __size_: 42,
                                                                    _of: std::marker::PhantomData,
                                                                },
                                                                228,
                                                                <basic_string<i8>>::to_string_view({
                                                                    GetBoolAssertionFailureMessage(
                                                                        t_27.p(),
                                                                        &raw const gtest_are_.assertion_result,
                                                                        c"SignedSubOverflow32(i, j, &val)".as_ptr(),
                                                                        c"true".as_ptr(),
                                                                        c"false".as_ptr(),
                                                                    );
                                                                    t_27.live()
                                                                }),
                                                            );
                                                            AssertHelper::op_assign(t_26.live(), a_25);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"i - j".as_ptr(),
                                                        c"val".as_ptr(),
                                                        &i.wrapping_sub(j),
                                                        &raw const val,
                                                    );
                                                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_28, Message);
                                                            rt::temp!(t_30, AssertHelper);
                                                            Message::ctor(t_28.p());
                                                            let a_29 = t_28.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_30.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                229,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_30.live(), a_29);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
    }
}

pub static Bits_SignedSubOverflow32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_SignedSubOverflow32_Test_test_info_() {
    *Bits_SignedSubOverflow32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_23ae_623ae);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignedSubOverflow32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    216,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                216,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                216,
            ),
            __Cr_unique_ptr_23ae_623ae::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_SignedSubOverflow32_Test>>(TestFactoryImpl::<
                    Bits_SignedSubOverflow32_Test,
                >::internal_new_311c4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_SignedSubOverflow32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedMulHigh32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedMulHigh32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_SignedMulHigh32_Test),
    pub delete: unsafe fn(*mut Bits_SignedMulHigh32_Test),
    pub SetUp: unsafe fn(*mut Bits_SignedMulHigh32_Test),
    pub TearDown: unsafe fn(*mut Bits_SignedMulHigh32_Test),
    pub TestBody: unsafe fn(*mut Bits_SignedMulHigh32_Test),
    pub Setup: unsafe fn(*mut Bits_SignedMulHigh32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_SignedMulHigh32_Test_VTABLE: rt::Const<(rt::VTable<Bits_SignedMulHigh32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_SignedMulHigh32_Test_vtable {
            destroy: Bits_SignedMulHigh32_Test::dtor,
            delete: |p0| unsafe {
                Bits_SignedMulHigh32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_SignedMulHigh32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_SignedMulHigh32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_SignedMulHigh32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SignedMulHigh32(0, 0)".as_ptr(),
                &0,
                &SignedMulHigh32(0, 0),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_237, ScopedTrace);
                        {
                            rt::temp!(t_4, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_237,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                237,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_4.p());
                                                t_4.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_237 = rt::guard(gtest_trace_237);
                        while !i_done {
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_238, ScopedTrace);
                                            {
                                                rt::temp!(t_5, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_238,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    238,
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_5.p());
                                                                    t_5.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_238 = rt::guard(gtest_trace_238);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"0".as_ptr(),
                                                        c"SignedMulHigh32(i, j)".as_ptr(),
                                                        &0,
                                                        &SignedMulHigh32(i, j),
                                                    );
                                                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_6, Message);
                                                            rt::temp!(t_8, AssertHelper);
                                                            Message::ctor(t_6.p());
                                                            let a_7 = t_6.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_8.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                238,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_8.live(), a_7);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1073741824".as_ptr(),
                c"SignedMulHigh32(std::numeric_limits<int32_t>::max(), std::numeric_limits<int32_t>::min())".as_ptr(),
                &-1073741824,
                &SignedMulHigh32(i32::MAX, i32::MIN),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"-1073741824".as_ptr(),
                c"SignedMulHigh32(std::numeric_limits<int32_t>::min(), std::numeric_limits<int32_t>::max())".as_ptr(),
                &-1073741824,
                &SignedMulHigh32(i32::MIN, i32::MAX),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        243,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"1".as_ptr(),
                c"SignedMulHigh32(1024 * 1024 * 1024, 4)".as_ptr(),
                &1,
                &SignedMulHigh32(1024 * 1024 * 1024, 4),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"2".as_ptr(),
                c"SignedMulHigh32(8 * 1024, 1024 * 1024)".as_ptr(),
                &2,
                &SignedMulHigh32(8 * 1024, 1024 * 1024),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        245,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
    }
}

pub static Bits_SignedMulHigh32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_SignedMulHigh32_Test_test_info_() {
    *Bits_SignedMulHigh32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8205);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignedMulHigh32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    235,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                235,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                235,
            ),
            unique_ptr_8205::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_SignedMulHigh32_Test>>(TestFactoryImpl::<
                    Bits_SignedMulHigh32_Test,
                >::internal_new_eb9e3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_SignedMulHigh32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedMulHighAndAdd32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedMulHighAndAdd32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_SignedMulHighAndAdd32_Test),
    pub delete: unsafe fn(*mut Bits_SignedMulHighAndAdd32_Test),
    pub SetUp: unsafe fn(*mut Bits_SignedMulHighAndAdd32_Test),
    pub TearDown: unsafe fn(*mut Bits_SignedMulHighAndAdd32_Test),
    pub TestBody: unsafe fn(*mut Bits_SignedMulHighAndAdd32_Test),
    pub Setup: unsafe fn(*mut Bits_SignedMulHighAndAdd32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_SignedMulHighAndAdd32_Test_VTABLE: rt::Const<(rt::VTable<Bits_SignedMulHighAndAdd32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_SignedMulHighAndAdd32_Test_vtable {
            destroy: Bits_SignedMulHighAndAdd32_Test::dtor,
            delete: |p0| unsafe {
                Bits_SignedMulHighAndAdd32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_SignedMulHighAndAdd32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_SignedMulHighAndAdd32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_SignedMulHighAndAdd32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i_i: i32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_250, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_250,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                250,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_250 = rt::guard(gtest_trace_250);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"i".as_ptr(),
                                    c"SignedMulHighAndAdd32(0, 0, i)".as_ptr(),
                                    &raw const i,
                                    &SignedMulHighAndAdd32(0, 0, i),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            251,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_252, ScopedTrace);
                                            {
                                                rt::temp!(t_5, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_252,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    252,
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_5.p());
                                                                    t_5.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_252 = rt::guard(gtest_trace_252);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"i".as_ptr(),
                                                        c"SignedMulHighAndAdd32(j, j, i)".as_ptr(),
                                                        &raw const i,
                                                        &SignedMulHighAndAdd32(j, j, i),
                                                    );
                                                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_6, Message);
                                                            rt::temp!(t_8, AssertHelper);
                                                            Message::ctor(t_6.p());
                                                            let a_7 = t_6.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_8.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                253,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_8.live(), a_7);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"i + 1".as_ptr(),
                                    c"SignedMulHighAndAdd32(1024 * 1024 * 1024, 4, i)".as_ptr(),
                                    &i.wrapping_add(1),
                                    &SignedMulHighAndAdd32(1024 * 1024 * 1024, 4, i),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_9, Message);
                                        rt::temp!(t_11, AssertHelper);
                                        Message::ctor(t_9.p());
                                        let a_10 = t_9.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_11.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            255,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_11.live(), a_10);
                                    }
                                }
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
    }
}

pub static Bits_SignedMulHighAndAdd32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_SignedMulHighAndAdd32_Test_test_info_() {
    *Bits_SignedMulHighAndAdd32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ef2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignedMulHighAndAdd32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    249,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                249,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                249,
            ),
            unique_ptr_2ef2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_SignedMulHighAndAdd32_Test>>(TestFactoryImpl::<
                    Bits_SignedMulHighAndAdd32_Test,
                >::internal_new_dcf5d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_SignedMulHighAndAdd32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedDiv32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedDiv32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_SignedDiv32_Test),
    pub delete: unsafe fn(*mut Bits_SignedDiv32_Test),
    pub SetUp: unsafe fn(*mut Bits_SignedDiv32_Test),
    pub TearDown: unsafe fn(*mut Bits_SignedDiv32_Test),
    pub TestBody: unsafe fn(*mut Bits_SignedDiv32_Test),
    pub Setup: unsafe fn(*mut Bits_SignedDiv32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_SignedDiv32_Test_VTABLE: rt::Const<(rt::VTable<Bits_SignedDiv32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_SignedDiv32_Test_vtable {
            destroy: Bits_SignedDiv32_Test::dtor,
            delete: |p0| unsafe {
                Bits_SignedDiv32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_SignedDiv32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_SignedDiv32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_SignedDiv32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::min()".as_ptr(),
                c"SignedDiv32(std::numeric_limits<int32_t>::min(), -1)".as_ptr(),
                &i32::MIN,
                &SignedDiv32(i32::MIN, -1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        262,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"std::numeric_limits<int32_t>::max()".as_ptr(),
                c"SignedDiv32(std::numeric_limits<int32_t>::max(), 1)".as_ptr(),
                &i32::MAX,
                &SignedDiv32(i32::MAX, 1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        264,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut i_i: i32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_265, ScopedTrace);
                        {
                            rt::temp!(t_7, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_265,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                265,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_7.p());
                                                t_7.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_265 = rt::guard(gtest_trace_265);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"0".as_ptr(),
                                    c"SignedDiv32(i, 0)".as_ptr(),
                                    &0,
                                    &SignedDiv32(i, 0),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            266,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_267, ScopedTrace);
                                            {
                                                rt::temp!(t_11, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_267,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    267,
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_11.p());
                                                                    t_11.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_267 = rt::guard(gtest_trace_267);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"1".as_ptr(),
                                                        c"SignedDiv32(j, j)".as_ptr(),
                                                        &1,
                                                        &SignedDiv32(j, j),
                                                    );
                                                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_12, Message);
                                                            rt::temp!(t_14, AssertHelper);
                                                            Message::ctor(t_12.p());
                                                            let a_13 = t_12.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_14.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                268,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_14.live(), a_13);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"i / j".as_ptr(),
                                                        c"SignedDiv32(i, j)".as_ptr(),
                                                        &rt::div(i, j),
                                                        &SignedDiv32(i, j),
                                                    );
                                                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_15, Message);
                                                            rt::temp!(t_17, AssertHelper);
                                                            Message::ctor(t_15.p());
                                                            let a_16 = t_15.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_17.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                269,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_17.live(), a_16);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"-i / j".as_ptr(),
                                                        c"SignedDiv32(i, -j)".as_ptr(),
                                                        &rt::div(i.wrapping_neg(), j),
                                                        &SignedDiv32(i, j.wrapping_neg()),
                                                    );
                                                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_18, Message);
                                                            rt::temp!(t_20, AssertHelper);
                                                            Message::ctor(t_18.p());
                                                            let a_19 = t_18.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_20.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                270,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_20.live(), a_19);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
    }
}

pub static Bits_SignedDiv32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_SignedDiv32_Test_test_info_() {
    *Bits_SignedDiv32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8fe4);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignedDiv32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    260,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                260,
            ),
            unique_ptr_8fe4::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_SignedDiv32_Test>>(TestFactoryImpl::<
                    Bits_SignedDiv32_Test,
                >::internal_new_16a33(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_SignedDiv32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedMod32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_SignedMod32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_SignedMod32_Test),
    pub delete: unsafe fn(*mut Bits_SignedMod32_Test),
    pub SetUp: unsafe fn(*mut Bits_SignedMod32_Test),
    pub TearDown: unsafe fn(*mut Bits_SignedMod32_Test),
    pub TestBody: unsafe fn(*mut Bits_SignedMod32_Test),
    pub Setup: unsafe fn(*mut Bits_SignedMod32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_SignedMod32_Test_VTABLE: rt::Const<(rt::VTable<Bits_SignedMod32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_SignedMod32_Test_vtable {
            destroy: Bits_SignedMod32_Test::dtor,
            delete: |p0| unsafe {
                Bits_SignedMod32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_SignedMod32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_SignedMod32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_SignedMod32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SignedMod32(std::numeric_limits<int32_t>::min(), -1)".as_ptr(),
                &0,
                &SignedMod32(i32::MIN, -1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        277,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"SignedMod32(std::numeric_limits<int32_t>::max(), 1)".as_ptr(),
                &0,
                &SignedMod32(i32::MAX, 1),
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
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        278,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut i_i: i32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_279, ScopedTrace);
                        {
                            rt::temp!(t_7, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_279,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                279,
                                Message::op_shl_i32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_7.p());
                                                t_7.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_279 = rt::guard(gtest_trace_279);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_i32_i32(
                                    &raw mut gtest_ar,
                                    c"0".as_ptr(),
                                    c"SignedMod32(i, 0)".as_ptr(),
                                    &0,
                                    &SignedMod32(i, 0),
                                );
                                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_8, Message);
                                        rt::temp!(t_10, AssertHelper);
                                        Message::ctor(t_8.p());
                                        let a_9 = t_8.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_10.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            280,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_10.live(), a_9);
                                    }
                                }
                            }
                            let mut j_i: i32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_281, ScopedTrace);
                                            {
                                                rt::temp!(t_11, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_281,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    281,
                                                    Message::op_shl_i32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_11.p());
                                                                    t_11.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_281 = rt::guard(gtest_trace_281);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"0".as_ptr(),
                                                        c"SignedMod32(j, j)".as_ptr(),
                                                        &0,
                                                        &SignedMod32(j, j),
                                                    );
                                                    let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_12, Message);
                                                            rt::temp!(t_14, AssertHelper);
                                                            Message::ctor(t_12.p());
                                                            let a_13 = t_12.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_14.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                282,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_14.live(), a_13);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"i % j".as_ptr(),
                                                        c"SignedMod32(i, j)".as_ptr(),
                                                        &rt::rem(i, j),
                                                        &SignedMod32(i, j),
                                                    );
                                                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_15, Message);
                                                            rt::temp!(t_17, AssertHelper);
                                                            Message::ctor(t_15.p());
                                                            let a_16 = t_15.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_17.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                283,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_17.live(), a_16);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_i32_i32(
                                                        &raw mut gtest_ar,
                                                        c"i % j".as_ptr(),
                                                        c"SignedMod32(i, -j)".as_ptr(),
                                                        &rt::rem(i, j),
                                                        &SignedMod32(i, j.wrapping_neg()),
                                                    );
                                                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_18, Message);
                                                            rt::temp!(t_20, AssertHelper);
                                                            Message::ctor(t_18.p());
                                                            let a_19 = t_18.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_20.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                284,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_20.live(), a_19);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
    }
}

pub static Bits_SignedMod32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_SignedMod32_Test_test_info_() {
    *Bits_SignedMod32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7ce1);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SignedMod32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    276,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                276,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                276,
            ),
            unique_ptr_7ce1::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_SignedMod32_Test>>(TestFactoryImpl::<
                    Bits_SignedMod32_Test,
                >::internal_new_f01fc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_SignedMod32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_UnsignedAddOverflow32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_UnsignedAddOverflow32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_UnsignedAddOverflow32_Test),
    pub delete: unsafe fn(*mut Bits_UnsignedAddOverflow32_Test),
    pub SetUp: unsafe fn(*mut Bits_UnsignedAddOverflow32_Test),
    pub TearDown: unsafe fn(*mut Bits_UnsignedAddOverflow32_Test),
    pub TestBody: unsafe fn(*mut Bits_UnsignedAddOverflow32_Test),
    pub Setup: unsafe fn(*mut Bits_UnsignedAddOverflow32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_UnsignedAddOverflow32_Test_VTABLE: rt::Const<(rt::VTable<Bits_UnsignedAddOverflow32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_UnsignedAddOverflow32_Test_vtable {
            destroy: Bits_UnsignedAddOverflow32_Test::dtor,
            delete: |p0| unsafe {
                Bits_UnsignedAddOverflow32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_UnsignedAddOverflow32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_UnsignedAddOverflow32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_UnsignedAddOverflow32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut val: u32 = 0;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(UnsignedAddOverflow32(0, 0, &raw mut val)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        292,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"UnsignedAddOverflow32(0, 0, &val)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"val".as_ptr(), &0, &raw const val);
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        293,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(UnsignedAddOverflow32(u32::MAX, 1, &raw mut val)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_11, basic_string<i8>);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        295,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"UnsignedAddOverflow32(std::numeric_limits<uint32_t>::max(), 1u, &val)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"std::numeric_limits<uint32_t>::min()".as_ptr(),
                c"val".as_ptr(),
                &u32::MIN,
                &raw const val,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                        296,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(UnsignedAddOverflow32(u32::MAX, u32::MAX, &raw mut val)),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_18, basic_string<i8>);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            __size_: 42,
                            _of: std::marker::PhantomData,
                        },
                        299,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(t_18.p(), &raw const gtest_are_.assertion_result, c"UnsignedAddOverflow32(std::numeric_limits<uint32_t>::max(), std::numeric_limits<uint32_t>::max(), &val)".as_ptr(), c"false".as_ptr(), c"true".as_ptr());
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        let mut i_i: u32 = 1;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_300, ScopedTrace);
                        {
                            rt::temp!(t_19, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_300,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                300,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_19.p());
                                                t_19.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_300 = rt::guard(gtest_trace_300);
                        while !i_done {
                            let mut j_i: u32 = 1;
                            while j_i <= i {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_301, ScopedTrace);
                                            {
                                                rt::temp!(t_20, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_301,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    301,
                                                    Message::op_shl_u32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_20.p());
                                                                    t_20.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_301 = rt::guard(gtest_trace_301);
                                            while !j_done {
                                                {
                                                    let mut gtest_are_ = AssertionResultExpectation {
                                                        assertion_result: AssertionResult::new_bool_0(
                                                            UnsignedAddOverflow32(i, j, &raw mut val),
                                                        ),
                                                        expected_result: false,
                                                    };
                                                    let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
                                                    if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                                        {
                                                            rt::temp!(t_21, Message);
                                                            rt::temp!(t_24, basic_string<i8>);
                                                            rt::temp!(t_23, AssertHelper);
                                                            Message::ctor(t_21.p());
                                                            let a_22 = t_21.live() as *const Message;
                                                            AssertHelper::ctor_string_view(
                                                                t_23.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                basic_string_view::<i8, char_traits_i8> {
                                                                    __data_:
                                                                        c"../../test/unittests/base/bits-unittest.cc"
                                                                            .as_ptr(),
                                                                    __size_: 42,
                                                                    _of: std::marker::PhantomData,
                                                                },
                                                                302,
                                                                <basic_string<i8>>::to_string_view({
                                                                    GetBoolAssertionFailureMessage(
                                                                        t_24.p(),
                                                                        &raw const gtest_are_.assertion_result,
                                                                        c"UnsignedAddOverflow32(i, j, &val)".as_ptr(),
                                                                        c"true".as_ptr(),
                                                                        c"false".as_ptr(),
                                                                    );
                                                                    t_24.live()
                                                                }),
                                                            );
                                                            AssertHelper::op_assign(t_23.live(), a_22);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_u32_u32(
                                                        &raw mut gtest_ar,
                                                        c"i + j".as_ptr(),
                                                        c"val".as_ptr(),
                                                        &i.wrapping_add(j),
                                                        &raw const val,
                                                    );
                                                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_25, Message);
                                                            rt::temp!(t_27, AssertHelper);
                                                            Message::ctor(t_25.p());
                                                            let a_26 = t_25.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_27.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                303,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_27.live(), a_26);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
    }
}

pub static Bits_UnsignedAddOverflow32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_UnsignedAddOverflow32_Test_test_info_() {
    *Bits_UnsignedAddOverflow32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_427f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnsignedAddOverflow32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    290,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                290,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                290,
            ),
            unique_ptr_427f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_UnsignedAddOverflow32_Test>>(TestFactoryImpl::<
                    Bits_UnsignedAddOverflow32_Test,
                >::internal_new_ac9af(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_UnsignedAddOverflow32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_UnsignedDiv32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_UnsignedDiv32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_UnsignedDiv32_Test),
    pub delete: unsafe fn(*mut Bits_UnsignedDiv32_Test),
    pub SetUp: unsafe fn(*mut Bits_UnsignedDiv32_Test),
    pub TearDown: unsafe fn(*mut Bits_UnsignedDiv32_Test),
    pub TestBody: unsafe fn(*mut Bits_UnsignedDiv32_Test),
    pub Setup: unsafe fn(*mut Bits_UnsignedDiv32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_UnsignedDiv32_Test_VTABLE: rt::Const<(rt::VTable<Bits_UnsignedDiv32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_UnsignedDiv32_Test_vtable {
            destroy: Bits_UnsignedDiv32_Test::dtor,
            delete: |p0| unsafe {
                Bits_UnsignedDiv32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_UnsignedDiv32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_UnsignedDiv32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_UnsignedDiv32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i_i: u32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_310, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_310,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                310,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_310 = rt::guard(gtest_trace_310);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"0u".as_ptr(),
                                    c"UnsignedDiv32(i, 0)".as_ptr(),
                                    &0,
                                    &UnsignedDiv32(i, 0),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            311,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                            let mut j_i = i.wrapping_add(1);
                            while j_i <= 100 {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_312, ScopedTrace);
                                            {
                                                rt::temp!(t_5, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_312,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    312,
                                                    Message::op_shl_u32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_5.p());
                                                                    t_5.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_312 = rt::guard(gtest_trace_312);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_u32_u32(
                                                        &raw mut gtest_ar,
                                                        c"1u".as_ptr(),
                                                        c"UnsignedDiv32(j, j)".as_ptr(),
                                                        &1,
                                                        &UnsignedDiv32(j, j),
                                                    );
                                                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_6, Message);
                                                            rt::temp!(t_8, AssertHelper);
                                                            Message::ctor(t_6.p());
                                                            let a_7 = t_6.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_8.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                313,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_8.live(), a_7);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_u32_u32(
                                                        &raw mut gtest_ar,
                                                        c"i / j".as_ptr(),
                                                        c"UnsignedDiv32(i, j)".as_ptr(),
                                                        &rt::div(i, j),
                                                        &UnsignedDiv32(i, j),
                                                    );
                                                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_9, Message);
                                                            rt::temp!(t_11, AssertHelper);
                                                            Message::ctor(t_9.p());
                                                            let a_10 = t_9.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_11.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                314,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_11.live(), a_10);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
    }
}

pub static Bits_UnsignedDiv32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_UnsignedDiv32_Test_test_info_() {
    *Bits_UnsignedDiv32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_bb16);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnsignedDiv32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    309,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                309,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                309,
            ),
            unique_ptr_bb16::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_UnsignedDiv32_Test>>(TestFactoryImpl::<
                    Bits_UnsignedDiv32_Test,
                >::internal_new_237d4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_UnsignedDiv32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_UnsignedMod32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Bits_UnsignedMod32_Test_vtable {
    pub destroy: unsafe fn(*mut Bits_UnsignedMod32_Test),
    pub delete: unsafe fn(*mut Bits_UnsignedMod32_Test),
    pub SetUp: unsafe fn(*mut Bits_UnsignedMod32_Test),
    pub TearDown: unsafe fn(*mut Bits_UnsignedMod32_Test),
    pub TestBody: unsafe fn(*mut Bits_UnsignedMod32_Test),
    pub Setup: unsafe fn(*mut Bits_UnsignedMod32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static Bits_UnsignedMod32_Test_VTABLE: rt::Const<(rt::VTable<Bits_UnsignedMod32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: Bits_UnsignedMod32_Test_vtable {
            destroy: Bits_UnsignedMod32_Test::dtor,
            delete: |p0| unsafe {
                Bits_UnsignedMod32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: Bits_UnsignedMod32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl Bits_UnsignedMod32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const Bits_UnsignedMod32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut i_i: u32 = 0;
        while i_i <= 50 {
            let mut i_done = false;
            while !i_done {
                let i = i_i;
                while !i_done {
                    {
                        rt::local!(gtest_trace_321, ScopedTrace);
                        {
                            rt::temp!(t_1, Message);
                            ScopedTrace::ctor_Message(
                                gtest_trace_321,
                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                321,
                                Message::op_shl_u32(
                                    Message::op_shl_i8_array_ref::<4>(
                                        Message::op_shl_i8_array_ref::<2>(
                                            {
                                                Message::ctor(t_1.p());
                                                t_1.live()
                                            },
                                            c"i".as_ptr() as *const [i8; 2],
                                        ),
                                        c" = ".as_ptr() as *const [i8; 4],
                                    ),
                                    i,
                                ),
                            );
                        }
                        let _gtest_trace_321 = rt::guard(gtest_trace_321);
                        while !i_done {
                            {
                                let mut gtest_ar = rt::room!(AssertionResult);
                                EqHelper::Compare_u32_u32(
                                    &raw mut gtest_ar,
                                    c"0u".as_ptr(),
                                    c"UnsignedMod32(i, 0)".as_ptr(),
                                    &0,
                                    &UnsignedMod32(i, 0),
                                );
                                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                if !AssertionResult::to_bool(&raw const gtest_ar) {
                                    {
                                        rt::temp!(t_2, Message);
                                        rt::temp!(t_4, AssertHelper);
                                        Message::ctor(t_2.p());
                                        let a_3 = t_2.live() as *const Message;
                                        AssertHelper::ctor(
                                            t_4.p(),
                                            TestPartResult::kNonFatalFailure,
                                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                            322,
                                            AssertionResult::failure_message(&raw const gtest_ar),
                                        );
                                        AssertHelper::op_assign(t_4.live(), a_3);
                                    }
                                }
                            }
                            let mut j_i = i.wrapping_add(1);
                            while j_i <= 100 {
                                let mut j_done = false;
                                while !j_done {
                                    let j = j_i;
                                    while !j_done {
                                        {
                                            rt::local!(gtest_trace_323, ScopedTrace);
                                            {
                                                rt::temp!(t_5, Message);
                                                ScopedTrace::ctor_Message(
                                                    gtest_trace_323,
                                                    c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                    323,
                                                    Message::op_shl_u32(
                                                        Message::op_shl_i8_array_ref::<4>(
                                                            Message::op_shl_i8_array_ref::<2>(
                                                                {
                                                                    Message::ctor(t_5.p());
                                                                    t_5.live()
                                                                },
                                                                c"j".as_ptr() as *const [i8; 2],
                                                            ),
                                                            c" = ".as_ptr() as *const [i8; 4],
                                                        ),
                                                        j,
                                                    ),
                                                );
                                            }
                                            let _gtest_trace_323 = rt::guard(gtest_trace_323);
                                            while !j_done {
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_u32_u32(
                                                        &raw mut gtest_ar,
                                                        c"0u".as_ptr(),
                                                        c"UnsignedMod32(j, j)".as_ptr(),
                                                        &0,
                                                        &UnsignedMod32(j, j),
                                                    );
                                                    let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_6, Message);
                                                            rt::temp!(t_8, AssertHelper);
                                                            Message::ctor(t_6.p());
                                                            let a_7 = t_6.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_8.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                324,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_8.live(), a_7);
                                                        }
                                                    }
                                                }
                                                {
                                                    let mut gtest_ar = rt::room!(AssertionResult);
                                                    EqHelper::Compare_u32_u32(
                                                        &raw mut gtest_ar,
                                                        c"i % j".as_ptr(),
                                                        c"UnsignedMod32(i, j)".as_ptr(),
                                                        &rt::rem(i, j),
                                                        &UnsignedMod32(i, j),
                                                    );
                                                    let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                                                        {
                                                            rt::temp!(t_9, Message);
                                                            rt::temp!(t_11, AssertHelper);
                                                            Message::ctor(t_9.p());
                                                            let a_10 = t_9.live() as *const Message;
                                                            AssertHelper::ctor(
                                                                t_11.p(),
                                                                TestPartResult::kNonFatalFailure,
                                                                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                                                                325,
                                                                AssertionResult::failure_message(&raw const gtest_ar),
                                                            );
                                                            AssertHelper::op_assign(t_11.live(), a_10);
                                                        }
                                                    }
                                                }
                                                j_done = true;
                                            }
                                        }
                                    }
                                }
                                j_i = j_i.wrapping_add(1);
                            }
                            i_done = true;
                        }
                    }
                }
            }
            i_i = i_i.wrapping_add(1);
        }
    }
}

pub static Bits_UnsignedMod32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_Bits_UnsignedMod32_Test_test_info_() {
    *Bits_UnsignedMod32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2d68);
        <basic_string<i8>>::ctor_0(t_1.p(), c"Bits".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnsignedMod32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    320,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                320,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/bits-unittest.cc".as_ptr(),
                320,
            ),
            unique_ptr_2d68::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<Bits_UnsignedMod32_Test>>(TestFactoryImpl::<
                    Bits_UnsignedMod32_Test,
                >::internal_new_6cd8b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl Bits_UnsignedMod32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
