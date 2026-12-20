// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/index-generator-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_54c6, unique_ptr_cbb2};
use crate::lib::__optional::nullopt_t::nullopt_;
use crate::lib::string::basic_string;
use crate::src::heap::index_generator::IndexGenerator;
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGeneratorTest_Empty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGeneratorTest_Empty_Test_vtable {
    pub destroy: unsafe fn(*mut IndexGeneratorTest_Empty_Test),
    pub delete: unsafe fn(*mut IndexGeneratorTest_Empty_Test),
    pub SetUp: unsafe fn(*mut IndexGeneratorTest_Empty_Test),
    pub TearDown: unsafe fn(*mut IndexGeneratorTest_Empty_Test),
    pub TestBody: unsafe fn(*mut IndexGeneratorTest_Empty_Test),
    pub Setup: unsafe fn(*mut IndexGeneratorTest_Empty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IndexGeneratorTest_Empty_Test_VTABLE: rt::Const<(rt::VTable<IndexGeneratorTest_Empty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IndexGeneratorTest_Empty_Test_vtable {
            destroy: IndexGeneratorTest_Empty_Test::dtor,
            delete: |p0| unsafe {
                IndexGeneratorTest_Empty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IndexGeneratorTest_Empty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IndexGeneratorTest_Empty_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const IndexGeneratorTest_Empty_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(gen_, IndexGenerator);
        IndexGenerator::ctor(gen_, 0);
        let _gen = rt::guard(gen_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_nullopt_t_optional_usize(
                &raw mut gtest_ar,
                c"std::nullopt".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                nullopt_.p(),
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static IndexGeneratorTest_Empty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IndexGeneratorTest_Empty_Test_test_info_() {
    *IndexGeneratorTest_Empty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cbb2);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IndexGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    14,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                14,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                14,
            ),
            unique_ptr_cbb2::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IndexGeneratorTest_Empty_Test>>(TestFactoryImpl::<
                    IndexGeneratorTest_Empty_Test,
                >::internal_new_4655a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IndexGeneratorTest_Empty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGeneratorTest_GetNext_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexGeneratorTest_GetNext_Test_vtable {
    pub destroy: unsafe fn(*mut IndexGeneratorTest_GetNext_Test),
    pub delete: unsafe fn(*mut IndexGeneratorTest_GetNext_Test),
    pub SetUp: unsafe fn(*mut IndexGeneratorTest_GetNext_Test),
    pub TearDown: unsafe fn(*mut IndexGeneratorTest_GetNext_Test),
    pub TestBody: unsafe fn(*mut IndexGeneratorTest_GetNext_Test),
    pub Setup: unsafe fn(*mut IndexGeneratorTest_GetNext_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static IndexGeneratorTest_GetNext_Test_VTABLE: rt::Const<(rt::VTable<IndexGeneratorTest_GetNext_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: IndexGeneratorTest_GetNext_Test_vtable {
            destroy: IndexGeneratorTest_GetNext_Test::dtor,
            delete: |p0| unsafe {
                IndexGeneratorTest_GetNext_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: IndexGeneratorTest_GetNext_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl IndexGeneratorTest_GetNext_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const IndexGeneratorTest_GetNext_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(gen_, IndexGenerator);
        IndexGenerator::ctor(gen_, 11);
        let _gen = rt::guard(gen_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &0,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"5U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &5,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &2,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"8U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &8,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &1,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"3U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &3,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"6U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &6,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"9U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &9,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"4U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &4,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        31,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"7U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &7,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_optional_usize(
                &raw mut gtest_ar,
                c"10U".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                &10,
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_nullopt_t_optional_usize(
                &raw mut gtest_ar,
                c"std::nullopt".as_ptr(),
                c"gen.GetNext()".as_ptr(),
                nullopt_.p(),
                &IndexGenerator::GetNext(gen_),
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
                        c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
    }
}

pub static IndexGeneratorTest_GetNext_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_IndexGeneratorTest_GetNext_Test_test_info_() {
    *IndexGeneratorTest_GetNext_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_54c6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"IndexGeneratorTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GetNext".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/index-generator-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_54c6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<IndexGeneratorTest_GetNext_Test>>(TestFactoryImpl::<
                    IndexGeneratorTest_GetNext_Test,
                >::internal_new_4d4ca(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl IndexGeneratorTest_GetNext_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
