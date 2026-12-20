// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/flags-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_2846_42846, __Cr_unique_ptr_8d93_68d93, make_unique_T_712, unique_ptr_f29b,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::flags::{Flags, base_op_and_T_T_26ac5, base_op_or_T_T_bc933};
use crate::test_::unittests::copies::src::base::flags::op_and;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperNE_Flags1_Flags1;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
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

pub type Flag1 = u32;
pub const kFlag1None: Flag1 = 0;
pub const kFlag1First: Flag1 = 1 << 1;
pub const kFlag1Second: Flag1 = 1 << 2;
pub const kFlag1All: Flag1 = kFlag1None | kFlag1First | kFlag1Second;

#[inline]
pub unsafe fn op_or(lhs: Flag1, rhs: Flag1) -> Flags<u32> {
    base_op_or_T_T_bc933(<Flags<u32>>::base_new_T_a7beb(lhs), rhs)
}

pub unsafe fn bar(flags1: Flags<u32>) -> Flags<u32> { flags1 }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTest_BasicOperations_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTest_BasicOperations_Test_vtable {
    pub destroy: unsafe fn(*mut FlagsTest_BasicOperations_Test),
    pub delete: unsafe fn(*mut FlagsTest_BasicOperations_Test),
    pub SetUp: unsafe fn(*mut FlagsTest_BasicOperations_Test),
    pub TearDown: unsafe fn(*mut FlagsTest_BasicOperations_Test),
    pub TestBody: unsafe fn(*mut FlagsTest_BasicOperations_Test),
    pub Setup: unsafe fn(*mut FlagsTest_BasicOperations_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagsTest_BasicOperations_Test_VTABLE: rt::Const<(rt::VTable<FlagsTest_BasicOperations_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagsTest_BasicOperations_Test_vtable {
            destroy: FlagsTest_BasicOperations_Test::dtor,
            delete: |p0| unsafe {
                FlagsTest_BasicOperations_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagsTest_BasicOperations_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagsTest_BasicOperations_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FlagsTest_BasicOperations_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut a = <Flags<u32>>::base_new_fa6b1();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
                &raw mut gtest_ar,
                c"kFlag1None".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &kFlag1None,
                &(a.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut a, kFlag1First);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
                &raw mut gtest_ar,
                c"kFlag1First".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &kFlag1First,
                &(a.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        a = base_op_or_T_T_bc933(a, kFlag1Second);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
                &raw mut gtest_ar,
                c"kFlag1All".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &kFlag1All,
                &(a.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        <Flags<u32>>::op_and_assign_Flag1(&raw mut a, kFlag1Second);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
                &raw mut gtest_ar,
                c"kFlag1Second".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &kFlag1Second,
                &(a.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        38,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        a = op_and(kFlag1None, a);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
                &raw mut gtest_ar,
                c"kFlag1None".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &kFlag1None,
                &(a.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        <Flags<u32>>::base_op_xor_assign_T_bf6b3(&raw mut a, op_or(kFlag1All, kFlag1None));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
                &raw mut gtest_ar,
                c"kFlag1All".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &kFlag1All,
                &(a.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        let b = a.base_op_not_const_0d4b9();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
                &raw mut gtest_ar,
                c"kFlag1All".as_ptr(),
                c"static_cast<int>(a)".as_ptr(),
                &kFlag1All,
                &(a.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"~static_cast<int>(a)".as_ptr(),
                c"static_cast<int>(b)".as_ptr(),
                &!(a.to_u32() as i32),
                &(b.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        let c = a;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_36c6f(
                &raw mut gtest_ar,
                c"a".as_ptr(),
                c"c".as_ptr(),
                &raw const a,
                &raw const c,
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_Flags1_Flags1(&raw mut gtest_ar, c"a".as_ptr(), c"b".as_ptr(), &raw const a, &raw const b);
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_36c6f(
                &raw mut gtest_ar,
                c"a".as_ptr(),
                c"bar(a)".as_ptr(),
                &raw const a,
                &bar(a),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_36c6f(
                &raw mut gtest_ar,
                c"a".as_ptr(),
                c"bar(kFlag1All)".as_ptr(),
                &raw const a,
                &bar(<Flags<u32>>::base_new_T_a7beb(kFlag1All)),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static FlagsTest_BasicOperations_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagsTest_BasicOperations_Test_test_info_() {
    *FlagsTest_BasicOperations_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_f29b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"BasicOperations".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                30,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                30,
            ),
            unique_ptr_f29b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagsTest_BasicOperations_Test>>(TestFactoryImpl::<
                    FlagsTest_BasicOperations_Test,
                >::internal_new_d9f08(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagsTest_BasicOperations_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

pub type Option_ = u32;
pub const kNoOptions: Option_ = 0;
pub const kOption1: Option_ = 1;
pub const kOption2: Option_ = 2;
pub const kAllOptions: Option_ = kNoOptions | kOption1 | kOption2;

#[inline]
pub unsafe fn op_or_Option_(lhs: Option_, rhs: Option_) -> Flags<u32> {
    base_op_or_T_T_bc933(<Flags<u32>>::base_new_T_a7beb(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTest_NamespaceScope_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTest_NamespaceScope_Test_vtable {
    pub destroy: unsafe fn(*mut FlagsTest_NamespaceScope_Test),
    pub delete: unsafe fn(*mut FlagsTest_NamespaceScope_Test),
    pub SetUp: unsafe fn(*mut FlagsTest_NamespaceScope_Test),
    pub TearDown: unsafe fn(*mut FlagsTest_NamespaceScope_Test),
    pub TestBody: unsafe fn(*mut FlagsTest_NamespaceScope_Test),
    pub Setup: unsafe fn(*mut FlagsTest_NamespaceScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagsTest_NamespaceScope_Test_VTABLE: rt::Const<(rt::VTable<FlagsTest_NamespaceScope_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagsTest_NamespaceScope_Test_vtable {
            destroy: FlagsTest_NamespaceScope_Test::dtor,
            delete: |p0| unsafe {
                FlagsTest_NamespaceScope_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagsTest_NamespaceScope_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagsTest_NamespaceScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FlagsTest_NamespaceScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut options = <Flags<u32>>::base_new_fa6b1();
        <Flags<u32>>::base_op_xor_assign_T_8c923(&raw mut options, kNoOptions);
        <Flags<u32>>::base_op_or_assign_T_81149(&raw mut options, op_or_Option_(kOption1, kOption2));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i8_ptr_i8_ptr_T_i32_ref_1415(
                &raw mut gtest_ar,
                c"foo::kAllOptions".as_ptr(),
                c"static_cast<int>(options)".as_ptr(),
                &kAllOptions,
                &(options.to_u32() as i32),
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
                        c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                        77,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static FlagsTest_NamespaceScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagsTest_NamespaceScope_Test_test_info_() {
    *FlagsTest_NamespaceScope_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_2846_42846);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"NamespaceScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    73,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                73,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                73,
            ),
            __Cr_unique_ptr_2846_42846::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagsTest_NamespaceScope_Test>>(TestFactoryImpl::<
                    FlagsTest_NamespaceScope_Test,
                >::internal_new_77b8b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagsTest_NamespaceScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Foo {
    pub _empty: u8,
}

pub type Foo_Enum = u32;
impl Foo {
    pub const kEnum1: Foo_Enum = 1;
    pub const kEnum2: Foo_Enum = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTest_ClassScope_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlagsTest_ClassScope_Test_vtable {
    pub destroy: unsafe fn(*mut FlagsTest_ClassScope_Test),
    pub delete: unsafe fn(*mut FlagsTest_ClassScope_Test),
    pub SetUp: unsafe fn(*mut FlagsTest_ClassScope_Test),
    pub TearDown: unsafe fn(*mut FlagsTest_ClassScope_Test),
    pub TestBody: unsafe fn(*mut FlagsTest_ClassScope_Test),
    pub Setup: unsafe fn(*mut FlagsTest_ClassScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static FlagsTest_ClassScope_Test_VTABLE: rt::Const<(rt::VTable<FlagsTest_ClassScope_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FlagsTest_ClassScope_Test_vtable {
            destroy: FlagsTest_ClassScope_Test::dtor,
            delete: |p0| unsafe {
                FlagsTest_ClassScope_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: FlagsTest_ClassScope_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl FlagsTest_ClassScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const FlagsTest_ClassScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut enums = <Flags<u32>>::base_new_fa6b1();
        <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut enums, Foo::kEnum1);
        <Flags<u32>>::base_op_or_assign_T_1775b(&raw mut enums, Foo::kEnum2);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_Flags_Enum_u32_0(base_op_and_T_T_26ac5(enums, Foo::kEnum1)),
                expected_result: true,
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
                            __data_: c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                            __size_: 43,
                            _of: std::marker::PhantomData,
                        },
                        98,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"enums & Foo::kEnum1".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_Flags_Enum_u32_0(base_op_and_T_T_26ac5(enums, Foo::kEnum2)),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_5, Message);
                    rt::temp!(t_8, basic_string<i8>);
                    rt::temp!(t_7, AssertHelper);
                    Message::ctor(t_5.p());
                    let a_6 = t_5.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_7.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                            __size_: 43,
                            _of: std::marker::PhantomData,
                        },
                        99,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"enums & Foo::kEnum2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }
}

pub static FlagsTest_ClassScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_FlagsTest_ClassScope_Test_test_info_() {
    *FlagsTest_ClassScope_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8d93_68d93);
        <basic_string<i8>>::ctor_0(t_1.p(), c"FlagsTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ClassScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    94,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                94,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/flags-unittest.cc".as_ptr(),
                94,
            ),
            __Cr_unique_ptr_8d93_68d93::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<FlagsTest_ClassScope_Test>>(TestFactoryImpl::<
                    FlagsTest_ClassScope_Test,
                >::internal_new_3428f(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl FlagsTest_ClassScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
