// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/division-by-constant-unittest.cc

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_c651_ec651, make_unique_T_712, unique_ptr_62fd, unique_ptr_9f3b, unique_ptr_e877,
};
use crate::lib::string::basic_string;
use crate::src::base::division_by_constant::{
    MagicNumbersForDivision, SignedDivisionByConstant_u32, SignedDivisionByConstant_usize,
    UnsignedDivisionByConstant_u32, UnsignedDivisionByConstant_usize,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetTestTypeId, MakeAndRegisterTestInfo};

// Check all examples from table 10-1 of "Hacker's Delight".

pub unsafe fn op_shl_u32(os: *mut ostream, mag: *const MagicNumbersForDivision<u32>) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_bool(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_u32(
                            op_shl_char_traits_i8_i8_ptr(os, c"{ multiplier: ".as_ptr()),
                            (*mag).multiplier,
                        ),
                        c", shift: ".as_ptr(),
                    ),
                    (*mag).shift,
                ),
                c", add: ".as_ptr(),
            ),
            (*mag).add,
        ),
        c" }".as_ptr(),
    )
}

pub unsafe fn op_shl_usize(os: *mut ostream, mag: *const MagicNumbersForDivision<usize>) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        ostream::op_shl_bool(
            op_shl_char_traits_i8_i8_ptr(
                ostream::op_shl_u32(
                    op_shl_char_traits_i8_i8_ptr(
                        ostream::op_shl_usize(
                            op_shl_char_traits_i8_i8_ptr(os, c"{ multiplier: ".as_ptr()),
                            (*mag).multiplier,
                        ),
                        c", shift: ".as_ptr(),
                    ),
                    (*mag).shift,
                ),
                c", add: ".as_ptr(),
            ),
            (*mag).add,
        ),
        c" }".as_ptr(),
    )
}

pub unsafe fn s32(d: i32) -> MagicNumbersForDivision<u32> { SignedDivisionByConstant_u32(d as u32) }

pub unsafe fn s64(d: isize) -> MagicNumbersForDivision<usize> { SignedDivisionByConstant_usize(d as usize) }

pub unsafe fn u32_(d: u32) -> MagicNumbersForDivision<u32> { UnsignedDivisionByConstant_u32(d, 0) }

pub unsafe fn u64_(d: usize) -> MagicNumbersForDivision<usize> { UnsignedDivisionByConstant_usize(d, 0) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstant_Signed32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstant_Signed32_Test_vtable {
    pub destroy: unsafe fn(*mut DivisionByConstant_Signed32_Test),
    pub delete: unsafe fn(*mut DivisionByConstant_Signed32_Test),
    pub SetUp: unsafe fn(*mut DivisionByConstant_Signed32_Test),
    pub TearDown: unsafe fn(*mut DivisionByConstant_Signed32_Test),
    pub TestBody: unsafe fn(*mut DivisionByConstant_Signed32_Test),
    pub Setup: unsafe fn(*mut DivisionByConstant_Signed32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DivisionByConstant_Signed32_Test_VTABLE: rt::Const<(rt::VTable<DivisionByConstant_Signed32_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DivisionByConstant_Signed32_Test_vtable {
            destroy: DivisionByConstant_Signed32_Test::dtor,
            delete: |p0| unsafe {
                DivisionByConstant_Signed32_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DivisionByConstant_Signed32_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DivisionByConstant_Signed32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DivisionByConstant_Signed32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x99999999U, 1, false)".as_ptr(),
                c"s32(-5)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x99999999, 1, false),
                &s32(-5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x55555555U, 1, false)".as_ptr(),
                c"s32(-3)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x55555555, 1, false),
                &s32(-3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut d: i32 = -1;
        let mut k: u32 = 1;
        while k <= (32i32 - 1) as u32 {
            d = d.wrapping_mul(2);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_6cd0(
                    &raw mut gtest_ar,
                    c"M32(0x7FFFFFFFU, k - 1, false)".as_ptr(),
                    c"s32(d)".as_ptr(),
                    &MagicNumbersForDivision::<u32>::new(0x7FFFFFFF, k.wrapping_sub(1), false),
                    &s32(d),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            51,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            k = k.wrapping_add(1);
        }
        let mut k: u32 = 1;
        while k <= (32i32 - 2) as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_6cd0(
                    &raw mut gtest_ar,
                    c"M32(0x80000001U, k - 1, false)".as_ptr(),
                    c"s32(1 << k)".as_ptr(),
                    &MagicNumbersForDivision::<u32>::new(0x80000001, k.wrapping_sub(1), false),
                    &s32(1i32.wrapping_shl(k)),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            54,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            k = k.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x55555556U, 0, false)".as_ptr(),
                c"s32(3)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x55555556, 0, false),
                &s32(3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x66666667U, 1, false)".as_ptr(),
                c"s32(5)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x66666667, 1, false),
                &s32(5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x2AAAAAABU, 0, false)".as_ptr(),
                c"s32(6)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x2AAAAAAB, 0, false),
                &s32(6),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x92492493U, 2, false)".as_ptr(),
                c"s32(7)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x92492493, 2, false),
                &s32(7),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        59,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x38E38E39U, 1, false)".as_ptr(),
                c"s32(9)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x38E38E39, 1, false),
                &s32(9),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x66666667U, 2, false)".as_ptr(),
                c"s32(10)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x66666667, 2, false),
                &s32(10),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x2E8BA2E9U, 1, false)".as_ptr(),
                c"s32(11)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x2E8BA2E9, 1, false),
                &s32(11),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x2AAAAAABU, 1, false)".as_ptr(),
                c"s32(12)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x2AAAAAAB, 1, false),
                &s32(12),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x51EB851FU, 3, false)".as_ptr(),
                c"s32(25)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x51EB851F, 3, false),
                &s32(25),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x10624DD3U, 3, false)".as_ptr(),
                c"s32(125)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x10624DD3, 3, false),
                &s32(125),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        65,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x68DB8BADU, 8, false)".as_ptr(),
                c"s32(625)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x68DB8BAD, 8, false),
                &s32(625),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
    }
}

pub static DivisionByConstant_Signed32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DivisionByConstant_Signed32_Test_test_info_() {
    *DivisionByConstant_Signed32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_c651_ec651);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DivisionByConstant".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Signed32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    45,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                45,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                45,
            ),
            __Cr_unique_ptr_c651_ec651::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DivisionByConstant_Signed32_Test>>(TestFactoryImpl::<
                    DivisionByConstant_Signed32_Test,
                >::internal_new_6192f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DivisionByConstant_Signed32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstant_Unsigned32_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstant_Unsigned32_Test_vtable {
    pub destroy: unsafe fn(*mut DivisionByConstant_Unsigned32_Test),
    pub delete: unsafe fn(*mut DivisionByConstant_Unsigned32_Test),
    pub SetUp: unsafe fn(*mut DivisionByConstant_Unsigned32_Test),
    pub TearDown: unsafe fn(*mut DivisionByConstant_Unsigned32_Test),
    pub TestBody: unsafe fn(*mut DivisionByConstant_Unsigned32_Test),
    pub Setup: unsafe fn(*mut DivisionByConstant_Unsigned32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DivisionByConstant_Unsigned32_Test_VTABLE: rt::Const<(
    rt::VTable<DivisionByConstant_Unsigned32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DivisionByConstant_Unsigned32_Test_vtable {
        destroy: DivisionByConstant_Unsigned32_Test::dtor,
        delete: |p0| unsafe {
            DivisionByConstant_Unsigned32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DivisionByConstant_Unsigned32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DivisionByConstant_Unsigned32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DivisionByConstant_Unsigned32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x00000000U, 0, true)".as_ptr(),
                c"u32(1)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0, 0, true),
                &u32_(1),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut k: u32 = 1;
        while k <= 30 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_6cd0(
                    &raw mut gtest_ar,
                    c"M32(1U << (32 - k), 0, false)".as_ptr(),
                    c"u32(1U << k)".as_ptr(),
                    &MagicNumbersForDivision::<u32>::new(1u32.wrapping_shl(32u32.wrapping_sub(k)), 0, false),
                    &u32_(1u32.wrapping_shl(k)),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            73,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            k = k.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0xAAAAAAABU, 1, false)".as_ptr(),
                c"u32(3)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 1, false),
                &u32_(3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0xCCCCCCCDU, 2, false)".as_ptr(),
                c"u32(5)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xCCCCCCCD, 2, false),
                &u32_(5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        76,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0xAAAAAAABU, 2, false)".as_ptr(),
                c"u32(6)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 2, false),
                &u32_(6),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x24924925U, 3, true)".as_ptr(),
                c"u32(7)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x24924925, 3, true),
                &u32_(7),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        78,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x38E38E39U, 1, false)".as_ptr(),
                c"u32(9)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x38E38E39, 1, false),
                &u32_(9),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0xCCCCCCCDU, 3, false)".as_ptr(),
                c"u32(10)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xCCCCCCCD, 3, false),
                &u32_(10),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0xBA2E8BA3U, 3, false)".as_ptr(),
                c"u32(11)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xBA2E8BA3, 3, false),
                &u32_(11),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0xAAAAAAABU, 3, false)".as_ptr(),
                c"u32(12)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xAAAAAAAB, 3, false),
                &u32_(12),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x51EB851FU, 3, false)".as_ptr(),
                c"u32(25)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x51EB851F, 3, false),
                &u32_(25),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        83,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0x10624DD3U, 3, false)".as_ptr(),
                c"u32(125)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0x10624DD3, 3, false),
                &u32_(125),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_6cd0(
                &raw mut gtest_ar,
                c"M32(0xD1B71759U, 9, false)".as_ptr(),
                c"u32(625)".as_ptr(),
                &MagicNumbersForDivision::<u32>::new(0xD1B71759, 9, false),
                &u32_(625),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }
}

pub static DivisionByConstant_Unsigned32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DivisionByConstant_Unsigned32_Test_test_info_() {
    *DivisionByConstant_Unsigned32_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e877);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DivisionByConstant".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unsigned32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    70,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                70,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                70,
            ),
            unique_ptr_e877::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DivisionByConstant_Unsigned32_Test>>(TestFactoryImpl::<
                    DivisionByConstant_Unsigned32_Test,
                >::internal_new_156eb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DivisionByConstant_Unsigned32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstant_Signed64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstant_Signed64_Test_vtable {
    pub destroy: unsafe fn(*mut DivisionByConstant_Signed64_Test),
    pub delete: unsafe fn(*mut DivisionByConstant_Signed64_Test),
    pub SetUp: unsafe fn(*mut DivisionByConstant_Signed64_Test),
    pub TearDown: unsafe fn(*mut DivisionByConstant_Signed64_Test),
    pub TestBody: unsafe fn(*mut DivisionByConstant_Signed64_Test),
    pub Setup: unsafe fn(*mut DivisionByConstant_Signed64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DivisionByConstant_Signed64_Test_VTABLE: rt::Const<(rt::VTable<DivisionByConstant_Signed64_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DivisionByConstant_Signed64_Test_vtable {
            destroy: DivisionByConstant_Signed64_Test::dtor,
            delete: |p0| unsafe {
                DivisionByConstant_Signed64_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: DivisionByConstant_Signed64_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl DivisionByConstant_Signed64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DivisionByConstant_Signed64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x9999999999999999ULL, 1, false)".as_ptr(),
                c"s64(-5)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x9999999999999999, 1, false),
                &s64(-5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x5555555555555555ULL, 1, false)".as_ptr(),
                c"s64(-3)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x5555555555555555, 1, false),
                &s64(-3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let mut d: isize = -1;
        let mut k: u32 = 1;
        while k <= (64i32 - 1) as u32 {
            d = d.wrapping_mul(2);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_c2de(
                    &raw mut gtest_ar,
                    c"M64(0x7FFFFFFFFFFFFFFFULL, k - 1, false)".as_ptr(),
                    c"s64(d)".as_ptr(),
                    &MagicNumbersForDivision::<usize>::new(0x7FFFFFFFFFFFFFFF, k.wrapping_sub(1), false),
                    &s64(d),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            95,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            k = k.wrapping_add(1);
        }
        let mut k: u32 = 1;
        while k <= (64i32 - 2) as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_c2de(
                    &raw mut gtest_ar,
                    c"M64(0x8000000000000001ULL, k - 1, false)".as_ptr(),
                    c"s64(1LL << k)".as_ptr(),
                    &MagicNumbersForDivision::<usize>::new(0x8000000000000001, k.wrapping_sub(1), false),
                    &s64(1i64.wrapping_shl(k) as isize),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            98,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            k = k.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x5555555555555556ULL, 0, false)".as_ptr(),
                c"s64(3)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x5555555555555556, 0, false),
                &s64(3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x6666666666666667ULL, 1, false)".as_ptr(),
                c"s64(5)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x6666666666666667, 1, false),
                &s64(5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x2AAAAAAAAAAAAAABULL, 0, false)".as_ptr(),
                c"s64(6)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2AAAAAAAAAAAAAAB, 0, false),
                &s64(6),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x4924924924924925ULL, 1, false)".as_ptr(),
                c"s64(7)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x4924924924924925, 1, false),
                &s64(7),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x1C71C71C71C71C72ULL, 0, false)".as_ptr(),
                c"s64(9)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x1C71C71C71C71C72, 0, false),
                &s64(9),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x6666666666666667ULL, 2, false)".as_ptr(),
                c"s64(10)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x6666666666666667, 2, false),
                &s64(10),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x2E8BA2E8BA2E8BA3ULL, 1, false)".as_ptr(),
                c"s64(11)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2E8BA2E8BA2E8BA3, 1, false),
                &s64(11),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x2AAAAAAAAAAAAAABULL, 1, false)".as_ptr(),
                c"s64(12)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2AAAAAAAAAAAAAAB, 1, false),
                &s64(12),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0xA3D70A3D70A3D70BULL, 4, false)".as_ptr(),
                c"s64(25)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xA3D70A3D70A3D70B, 4, false),
                &s64(25),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x20C49BA5E353F7CFULL, 4, false)".as_ptr(),
                c"s64(125)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x20C49BA5E353F7CF, 4, false),
                &s64(125),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x346DC5D63886594BULL, 7, false)".as_ptr(),
                c"s64(625)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x346DC5D63886594B, 7, false),
                &s64(625),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        110,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
    }
}

pub static DivisionByConstant_Signed64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DivisionByConstant_Signed64_Test_test_info_() {
    *DivisionByConstant_Signed64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f3b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DivisionByConstant".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Signed64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                89,
            ),
            unique_ptr_9f3b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DivisionByConstant_Signed64_Test>>(TestFactoryImpl::<
                    DivisionByConstant_Signed64_Test,
                >::internal_new_0e884(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DivisionByConstant_Signed64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstant_Unsigned64_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DivisionByConstant_Unsigned64_Test_vtable {
    pub destroy: unsafe fn(*mut DivisionByConstant_Unsigned64_Test),
    pub delete: unsafe fn(*mut DivisionByConstant_Unsigned64_Test),
    pub SetUp: unsafe fn(*mut DivisionByConstant_Unsigned64_Test),
    pub TearDown: unsafe fn(*mut DivisionByConstant_Unsigned64_Test),
    pub TestBody: unsafe fn(*mut DivisionByConstant_Unsigned64_Test),
    pub Setup: unsafe fn(*mut DivisionByConstant_Unsigned64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static DivisionByConstant_Unsigned64_Test_VTABLE: rt::Const<(
    rt::VTable<DivisionByConstant_Unsigned64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DivisionByConstant_Unsigned64_Test_vtable {
        destroy: DivisionByConstant_Unsigned64_Test::dtor,
        delete: |p0| unsafe {
            DivisionByConstant_Unsigned64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: DivisionByConstant_Unsigned64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl DivisionByConstant_Unsigned64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const DivisionByConstant_Unsigned64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x0000000000000000ULL, 0, true)".as_ptr(),
                c"u64(1)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0, 0, true),
                &u64_(1),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut k: u32 = 1;
        while k <= (64i32 - 2) as u32 {
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_c2de(
                    &raw mut gtest_ar,
                    c"M64(1ULL << (64 - k), 0, false)".as_ptr(),
                    c"u64(1ULL << k)".as_ptr(),
                    &MagicNumbersForDivision::<usize>::new(1u64.wrapping_shl(64u32.wrapping_sub(k)) as usize, 0, false),
                    &u64_(1u64.wrapping_shl(k) as usize),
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
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            117,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            k = k.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0xAAAAAAAAAAAAAAABULL, 1, false)".as_ptr(),
                c"u64(3)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 1, false),
                &u64_(3),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0xCCCCCCCCCCCCCCCDULL, 2, false)".as_ptr(),
                c"u64(5)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xCCCCCCCCCCCCCCCD, 2, false),
                &u64_(5),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0xAAAAAAAAAAAAAAABULL, 2, false)".as_ptr(),
                c"u64(6)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 2, false),
                &u64_(6),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x2492492492492493ULL, 3, true)".as_ptr(),
                c"u64(7)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2492492492492493, 3, true),
                &u64_(7),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0xE38E38E38E38E38FULL, 3, false)".as_ptr(),
                c"u64(9)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xE38E38E38E38E38F, 3, false),
                &u64_(9),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        123,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0xCCCCCCCCCCCCCCCDULL, 3, false)".as_ptr(),
                c"u64(10)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xCCCCCCCCCCCCCCCD, 3, false),
                &u64_(10),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x2E8BA2E8BA2E8BA3ULL, 1, false)".as_ptr(),
                c"u64(11)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x2E8BA2E8BA2E8BA3, 1, false),
                &u64_(11),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0xAAAAAAAAAAAAAAABULL, 3, false)".as_ptr(),
                c"u64(12)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0xAAAAAAAAAAAAAAAB, 3, false),
                &u64_(12),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x47AE147AE147AE15ULL, 5, true)".as_ptr(),
                c"u64(25)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x47AE147AE147AE15, 5, true),
                &u64_(25),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x0624DD2F1A9FBE77ULL, 7, true)".as_ptr(),
                c"u64(125)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x0624DD2F1A9FBE77, 7, true),
                &u64_(125),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_c2de(
                &raw mut gtest_ar,
                c"M64(0x346DC5D63886594BULL, 7, false)".as_ptr(),
                c"u64(625)".as_ptr(),
                &MagicNumbersForDivision::<usize>::new(0x346DC5D63886594B, 7, false),
                &u64_(625),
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
                        c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
    }
}

pub static DivisionByConstant_Unsigned64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_DivisionByConstant_Unsigned64_Test_test_info_() {
    *DivisionByConstant_Unsigned64_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_62fd);
        <basic_string<i8>>::ctor_0(t_1.p(), c"DivisionByConstant".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Unsigned64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    114,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                114,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/division-by-constant-unittest.cc".as_ptr(),
                114,
            ),
            unique_ptr_62fd::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<DivisionByConstant_Unsigned64_Test>>(TestFactoryImpl::<
                    DivisionByConstant_Unsigned64_Test,
                >::internal_new_a20c4(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DivisionByConstant_Unsigned64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
