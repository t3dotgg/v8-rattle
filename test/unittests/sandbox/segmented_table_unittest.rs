// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/sandbox/segmented-table-unittest.cc

use crate::include::v8_internal::kNullAddress_;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_295f_8295f, __Cr_unique_ptr_405f_a405f, __Cr_unique_ptr_5c63_c5c63, __Cr_unique_ptr_adf5_9adf5,
    make_unique_T_712, unique_ptr_0967, unique_ptr_5281, unique_ptr_56b5, unique_ptr_6cf0, unique_ptr_6e27,
    unique_ptr_6ea5, unique_ptr_7445, unique_ptr_DeathTest, unique_ptr_a4e7, unique_ptr_a628, unique_ptr_b4a3,
    unique_ptr_ef7e,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_SegmentBase_1};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::vector_SegmentBase;
use crate::lib::set::set_u32;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::sandbox::segmented_table::{
    SegmentedTableBase, SegmentedTableBase_SegmentBase, SegmentedTableBase_UnsealReadOnlySegmentScope,
    SegmentedTableBase_kSegmentSize_,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_u32_usize, CmpHelperLT_SegmentBase_SegmentBase, CmpHelperLT_u32_usize,
    CmpHelperNE_SegmentBase_SegmentBase, internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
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
use crate::third_party::googletest::src::googletest::src::gtest::{
    AlwaysTrue, GetBoolAssertionFailureMessage, GetTestTypeId, MakeAndRegisterTestInfo,
};
use crate::third_party::googletest::src::googletest::src::gtest_death_test::{
    DeathTestImpl, ExitedUnsuccessfully, ForkingDeathTest,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TestSegmentedTable {
    pub base: SegmentedTableBase,
}

impl rt::Destroy for TestSegmentedTable {
    #[inline(always)]
    unsafe fn destroy(this: *mut TestSegmentedTable) { TestSegmentedTable::dtor(this) }
}

impl TestSegmentedTable {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: SegmentedTableBase::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if SegmentedTableBase::is_initialized(this as *const SegmentedTableBase) {
            SegmentedTableBase::TearDown(this as *mut SegmentedTableBase);
        }
    }
}

#[inline(never)]
pub unsafe fn ReadMemory(addr: usize) -> u8 { rt::load_volatile(addr as *const u8) }

#[inline(never)]
pub unsafe fn WriteMemory(addr: usize, value: u8) { rt::store_volatile(addr as *mut u8, value); }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_SegmentBaseProperties_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_SegmentBaseProperties_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTest_SegmentBaseProperties_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseTest_SegmentBaseProperties_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseTest_SegmentBaseProperties_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseTest_SegmentBaseProperties_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseTest_SegmentBaseProperties_Test),
    pub Setup:
        unsafe fn(*mut SegmentedTableBaseTest_SegmentBaseProperties_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseTest_SegmentBaseProperties_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTest_SegmentBaseProperties_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTest_SegmentBaseProperties_Test_vtable {
        destroy: SegmentedTableBaseTest_SegmentBaseProperties_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseTest_SegmentBaseProperties_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseTest_SegmentBaseProperties_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseTest_SegmentBaseProperties_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseTest_SegmentBaseProperties_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let seg0 = SegmentedTableBase_SegmentBase::At(0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"seg0.number()".as_ptr(), &0, &seg0.number());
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"0u".as_ptr(), c"seg0.offset()".as_ptr(), &0, &seg0.offset());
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        58,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let seg1 = SegmentedTableBase_SegmentBase::At(SegmentedTableBase::kSegmentSize as u32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"1u".as_ptr(), c"seg1.number()".as_ptr(), &1, &seg1.number());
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"TestSegmentedTable::kSegmentSize".as_ptr(),
                c"seg1.offset()".as_ptr(),
                SegmentedTableBase_kSegmentSize_.p(),
                &seg1.offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let seg3 = SegmentedTableBase_SegmentBase::At((3 * SegmentedTableBase::kSegmentSize) as u32);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(&raw mut gtest_ar, c"3u".as_ptr(), c"seg3.number()".as_ptr(), &3, &seg3.number());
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"3 * TestSegmentedTable::kSegmentSize".as_ptr(),
                c"seg3.offset()".as_ptr(),
                &(3 * SegmentedTableBase::kSegmentSize),
                &seg3.offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SegmentBase_SegmentBase(
                &raw mut gtest_ar,
                c"seg0".as_ptr(),
                c"seg0".as_ptr(),
                &raw const seg0,
                &raw const seg0,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_SegmentBase_SegmentBase(
                &raw mut gtest_ar,
                c"seg0".as_ptr(),
                c"seg1".as_ptr(),
                &raw const seg0,
                &raw const seg1,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_SegmentBase_SegmentBase(
                &raw mut gtest_ar,
                c"seg0".as_ptr(),
                c"seg1".as_ptr(),
                &raw const seg0,
                &raw const seg1,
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(seg1.op_lt(seg0)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_31, basic_string<i8>);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        73,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_31.p(),
                                &raw const gtest_are_.assertion_result,
                                c"seg1 < seg0".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_31.live()
                        }),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(seg0.op_lt(seg0)),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_32, Message);
                    rt::temp!(t_35, basic_string<i8>);
                    rt::temp!(t_34, AssertHelper);
                    Message::ctor(t_32.p());
                    let a_33 = t_32.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_34.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        74,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_35.p(),
                                &raw const gtest_are_.assertion_result,
                                c"seg0 < seg0".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_35.live()
                        }),
                    );
                    AssertHelper::op_assign(t_34.live(), a_33);
                }
            }
        }
    }
}

pub static SegmentedTableBaseTest_SegmentBaseProperties_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseTest_SegmentBaseProperties_Test_test_info_() {
    *SegmentedTableBaseTest_SegmentBaseProperties_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_295f_8295f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentBaseProperties".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                55,
            ),
            __Cr_unique_ptr_295f_8295f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SegmentedTableBaseTest_SegmentBaseProperties_Test>>(
                    TestFactoryImpl::<SegmentedTableBaseTest_SegmentBaseProperties_Test>::internal_new_4062b(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseTest_SegmentBaseProperties_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_InitializationAndTearDown_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_InitializationAndTearDown_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTest_InitializationAndTearDown_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseTest_InitializationAndTearDown_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseTest_InitializationAndTearDown_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseTest_InitializationAndTearDown_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseTest_InitializationAndTearDown_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseTest_InitializationAndTearDown_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseTest_InitializationAndTearDown_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTest_InitializationAndTearDown_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTest_InitializationAndTearDown_Test_vtable {
        destroy: SegmentedTableBaseTest_InitializationAndTearDown_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseTest_InitializationAndTearDown_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseTest_InitializationAndTearDown_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseTest_InitializationAndTearDown_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseTest_InitializationAndTearDown_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut table = TestSegmentedTable::new();
        let _table = rt::guard(&raw mut table);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SegmentedTableBase::is_initialized(
                    &raw const table.base,
                )),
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
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        79,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"TestSegmentedTable::BaseOffset()".as_ptr(),
                &0,
                &SegmentedTableBase::BaseOffset(),
            );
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
        SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SegmentedTableBase::is_initialized(
                    &raw const table.base,
                )),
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
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        84,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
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
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"table.base()".as_ptr(),
                kNullAddress_.p(),
                &SegmentedTableBase::base(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        SegmentedTableBase::TearDown(&raw mut table.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SegmentedTableBase::is_initialized(
                    &raw const table.base,
                )),
                expected_result: false,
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
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        92,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_18.live()
                        }),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        // Can be re-initialized after TearDown.
        SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SegmentedTableBase::is_initialized(
                    &raw const table.base,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        96,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_22.live()
                        }),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_usize_usize_i8_ptr_i8_ptr_usize_ref_usize_ref_1477_f75db(
                &raw mut gtest_ar,
                c"kNullAddress".as_ptr(),
                c"table.base()".as_ptr(),
                kNullAddress_.p(),
                &SegmentedTableBase::base(&raw const table.base),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        SegmentedTableBase::TearDown(&raw mut table.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(SegmentedTableBase::is_initialized(
                    &raw const table.base,
                )),
                expected_result: false,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        103,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.is_initialized()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }
}

pub static SegmentedTableBaseTest_InitializationAndTearDown_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseTest_InitializationAndTearDown_Test_test_info_() {
    *SegmentedTableBaseTest_InitializationAndTearDown_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b4a3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InitializationAndTearDown".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    77,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                77,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                77,
            ),
            unique_ptr_b4a3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SegmentedTableBaseTest_InitializationAndTearDown_Test>>(
                    TestFactoryImpl::<SegmentedTableBaseTest_InitializationAndTearDown_Test>::internal_new_75438(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseTest_InitializationAndTearDown_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_AllocateAndFreeSegment_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_AllocateAndFreeSegment_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTest_AllocateAndFreeSegment_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseTest_AllocateAndFreeSegment_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseTest_AllocateAndFreeSegment_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseTest_AllocateAndFreeSegment_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseTest_AllocateAndFreeSegment_Test),
    pub Setup:
        unsafe fn(*mut SegmentedTableBaseTest_AllocateAndFreeSegment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseTest_AllocateAndFreeSegment_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTest_AllocateAndFreeSegment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTest_AllocateAndFreeSegment_Test_vtable {
        destroy: SegmentedTableBaseTest_AllocateAndFreeSegment_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseTest_AllocateAndFreeSegment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseTest_AllocateAndFreeSegment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseTest_AllocateAndFreeSegment_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseTest_AllocateAndFreeSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut table = TestSegmentedTable::new();
        let _table = rt::guard(&raw mut table);
        let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
        SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
        let mut segment_opt = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    segment_opt.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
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
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        112,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment_opt.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_4.live()
                        }),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
                return;
            }
        }
        let segment = *__Cr_optional_695cf::<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1>::__Cr_op_deref_6bdcb(&raw mut segment_opt);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"segment.offset()".as_ptr(),
                c"segment.number() * TestSegmentedTable::kSegmentSize".as_ptr(),
                &segment.offset(),
                &(segment.number() as usize).wrapping_mul(SegmentedTableBase::kSegmentSize),
            );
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_u32_usize(
                &raw mut gtest_ar,
                c"segment.offset()".as_ptr(),
                c"kReservationSize".as_ptr(),
                &segment.offset(),
                &raw const kReservationSize,
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_8, Message);
                    rt::temp!(t_10, AssertHelper);
                    Message::ctor(t_8.p());
                    let a_9 = t_8.live() as *const Message;
                    AssertHelper::ctor(
                        t_10.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        let base_addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(segment.offset() as usize);
        WriteMemory(base_addr, 0xAA);
        WriteMemory(base_addr.wrapping_add(SegmentedTableBase::kSegmentSize / 2), 0xBB);
        WriteMemory(base_addr.wrapping_add(SegmentedTableBase::kSegmentSize).wrapping_sub(1), 0xCC);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0xAA".as_ptr(),
                c"ReadMemory(base_addr)".as_ptr(),
                &0xAA,
                &ReadMemory(base_addr),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0xBB".as_ptr(),
                c"ReadMemory(base_addr + TestSegmentedTable::kSegmentSize / 2)".as_ptr(),
                &0xBB,
                &ReadMemory(base_addr.wrapping_add(SegmentedTableBase::kSegmentSize / 2)),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_14, Message);
                    rt::temp!(t_16, AssertHelper);
                    Message::ctor(t_14.p());
                    let a_15 = t_14.live() as *const Message;
                    AssertHelper::ctor(
                        t_16.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0xCC".as_ptr(),
                c"ReadMemory(base_addr + TestSegmentedTable::kSegmentSize - 1)".as_ptr(),
                &0xCC,
                &ReadMemory(base_addr.wrapping_add(SegmentedTableBase::kSegmentSize).wrapping_sub(1)),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        SegmentedTableBase::FreeTableSegment(&raw mut table.base, segment);
    }
}

pub static SegmentedTableBaseTest_AllocateAndFreeSegment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseTest_AllocateAndFreeSegment_Test_test_info_() {
    *SegmentedTableBaseTest_AllocateAndFreeSegment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a4e7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateAndFreeSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    106,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                106,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                106,
            ),
            unique_ptr_a4e7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SegmentedTableBaseTest_AllocateAndFreeSegment_Test>>(
                    TestFactoryImpl::<SegmentedTableBaseTest_AllocateAndFreeSegment_Test>::internal_new_dcf1e(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseTest_AllocateAndFreeSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_AllocateMultipleSegments_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_AllocateMultipleSegments_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTest_AllocateMultipleSegments_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseTest_AllocateMultipleSegments_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseTest_AllocateMultipleSegments_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseTest_AllocateMultipleSegments_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseTest_AllocateMultipleSegments_Test),
    pub Setup:
        unsafe fn(*mut SegmentedTableBaseTest_AllocateMultipleSegments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseTest_AllocateMultipleSegments_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTest_AllocateMultipleSegments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTest_AllocateMultipleSegments_Test_vtable {
        destroy: SegmentedTableBaseTest_AllocateMultipleSegments_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseTest_AllocateMultipleSegments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseTest_AllocateMultipleSegments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseTest_AllocateMultipleSegments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseTest_AllocateMultipleSegments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut table = TestSegmentedTable::new();
        let _table = rt::guard(&raw mut table);
        let kNumSegments: usize = 4;
        let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
        SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
        let mut segments = vector_SegmentBase::new();
        let _segments = rt::guard(&raw mut segments);
        for _ in 0..kNumSegments {
            let mut seg = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        seg.base.base.base.base.base.__Cr_has_value_const_bef97(),
                    ),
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
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            142,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"seg.has_value()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            vector_SegmentBase::__Cr_push_back_T_7444b(&raw mut segments, *__Cr_optional_695cf::<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1>::__Cr_op_deref_6bdcb(&raw mut seg));
        }
        rt::local!(numbers, set_u32);
        set_u32::ctor(numbers);
        let _numbers = rt::guard(numbers);
        for s in
            rt::each(vector_SegmentBase::begin(&raw mut segments).__i_, vector_SegmentBase::end(&raw mut segments).__i_)
        {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(
                        set_u32::__Cr_insert_u32_ref_1fc8e(numbers, &mut (*s).number()).second,
                    ),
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
                                __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                                __size_: 56,
                                _of: std::marker::PhantomData,
                            },
                            148,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_8.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"numbers.insert(s.number()).second".as_ptr(),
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
            let addr = SegmentedTableBase::base(&raw const table.base).wrapping_add((*s).offset() as usize);
            WriteMemory(addr, (*s).number() as u8);
        }
        for s in
            rt::each(vector_SegmentBase::begin(&raw mut segments).__i_, vector_SegmentBase::end(&raw mut segments).__i_)
        {
            let addr = SegmentedTableBase::base(&raw const table.base).wrapping_add((*s).offset() as usize);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u8_u8(
                    &raw mut gtest_ar,
                    c"static_cast<uint8_t>(s.number())".as_ptr(),
                    c"ReadMemory(addr)".as_ptr(),
                    &((*s).number() as u8),
                    &ReadMemory(addr),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_9, Message);
                        rt::temp!(t_11, AssertHelper);
                        Message::ctor(t_9.p());
                        let a_10 = t_9.live() as *const Message;
                        AssertHelper::ctor(
                            t_11.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            155,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_11.live(), a_10);
                    }
                }
            }
        }
        // On 64-bit with a fixed contiguous subspace, the reservation is full.
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    SegmentedTableBase::TryAllocateSegment(&raw mut table.base)
                        .base
                        .base
                        .base
                        .base
                        .base
                        .__Cr_has_value_const_bef97(),
                ),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_12, Message);
                    rt::temp!(t_15, basic_string<i8>);
                    rt::temp!(t_14, AssertHelper);
                    Message::ctor(t_12.p());
                    let a_13 = t_12.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_14.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        160,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_15.p(),
                                &raw const gtest_are_.assertion_result,
                                c"table.TryAllocateSegment().has_value()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_15.live()
                        }),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        // Free one segment and reallocate into the newly available slot.
        SegmentedTableBase::FreeTableSegment(&raw mut table.base, *vector_SegmentBase::op_index(&raw mut segments, 0));
        let mut new_seg = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    new_seg.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        164,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"new_seg.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_SegmentBase_SegmentBase(&raw mut gtest_ar, c"segments[0]".as_ptr(), c"*new_seg".as_ptr(), vector_SegmentBase::op_index(&raw mut segments, 0), __Cr_optional_695cf::<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1>::__Cr_op_deref_6bdcb(&raw mut new_seg));
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        165,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        for s in
            rt::each(vector_SegmentBase::begin(&raw mut segments).__i_, vector_SegmentBase::end(&raw mut segments).__i_)
        {
            SegmentedTableBase::FreeTableSegment(&raw mut table.base, *s);
        }
    }
}

pub static SegmentedTableBaseTest_AllocateMultipleSegments_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseTest_AllocateMultipleSegments_Test_test_info_() {
    *SegmentedTableBaseTest_AllocateMultipleSegments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5281);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateMultipleSegments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    132,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                132,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                132,
            ),
            unique_ptr_5281::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SegmentedTableBaseTest_AllocateMultipleSegments_Test>>(
                    TestFactoryImpl::<SegmentedTableBaseTest_AllocateMultipleSegments_Test>::internal_new_fd196(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseTest_AllocateMultipleSegments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_ReadOnlySegments_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_ReadOnlySegments_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTest_ReadOnlySegments_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseTest_ReadOnlySegments_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseTest_ReadOnlySegments_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseTest_ReadOnlySegments_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseTest_ReadOnlySegments_Test),
    pub Setup: unsafe fn(*mut SegmentedTableBaseTest_ReadOnlySegments_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseTest_ReadOnlySegments_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTest_ReadOnlySegments_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTest_ReadOnlySegments_Test_vtable {
        destroy: SegmentedTableBaseTest_ReadOnlySegments_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseTest_ReadOnlySegments_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseTest_ReadOnlySegments_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseTest_ReadOnlySegments_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseTest_ReadOnlySegments_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut table = TestSegmentedTable::new();
        let _table = rt::guard(&raw mut table);
        let kNumReadOnlySegments: usize = 2;
        let kReadOnlySize: usize = 2 * SegmentedTableBase::kSegmentSize;
        let kReservationSize: usize = 6 * SegmentedTableBase::kSegmentSize;
        SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, kReadOnlySize, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &0,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let ro_seg0 = SegmentedTableBase::AllocateReadOnlySegment(&raw mut table.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ro_seg0.number()".as_ptr(),
                &0,
                &ro_seg0.number(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        189,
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
                c"0u".as_ptr(),
                c"ro_seg0.offset()".as_ptr(),
                &0,
                &ro_seg0.offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        190,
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
                c"1u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &1,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        let ro_seg1 = SegmentedTableBase::AllocateReadOnlySegment(&raw mut table.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"ro_seg1.number()".as_ptr(),
                &1,
                &ro_seg1.number(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_u32(
                &raw mut gtest_ar,
                c"TestSegmentedTable::kSegmentSize".as_ptr(),
                c"ro_seg1.offset()".as_ptr(),
                SegmentedTableBase_kSegmentSize_.p(),
                &ro_seg1.offset(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        195,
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
                c"2u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &2,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        196,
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
                c"2u".as_ptr(),
                c"table.ResetReadOnlySegments()".as_ptr(),
                &2,
                &SegmentedTableBase::ResetReadOnlySegments(&raw mut table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        198,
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
                c"0u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &0,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        199,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        let ro_seg_again = SegmentedTableBase::AllocateReadOnlySegment(&raw mut table.base);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_u32(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"ro_seg_again.number()".as_ptr(),
                &0,
                &ro_seg_again.number(),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        202,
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
                c"1u".as_ptr(),
                c"table.read_only_segments_used()".as_ptr(),
                &1,
                &SegmentedTableBase::read_only_segments_used(&raw const table.base),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        203,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        // Regular segment allocation must not overlap with read-only segments.
        let mut normal_seg = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    normal_seg.base.base.base.base.base.__Cr_has_value_const_bef97(),
                ),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_37, basic_string<i8>);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_36.p(),
                        TestPartResult::kFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            __size_: 56,
                            _of: std::marker::PhantomData,
                        },
                        207,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_37.p(),
                                &raw const gtest_are_.assertion_result,
                                c"normal_seg.has_value()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_37.live()
                        }),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
                return;
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_u32_usize(&raw mut gtest_ar, c"normal_seg->number()".as_ptr(), c"kNumReadOnlySegments".as_ptr(), &(*__Cr_optional_695cf::<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1>::__Cr_op_arrow_ac7cb(&raw mut normal_seg)).number(), &raw const kNumReadOnlySegments);
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_38, Message);
                    rt::temp!(t_40, AssertHelper);
                    Message::ctor(t_38.p());
                    let a_39 = t_38.live() as *const Message;
                    AssertHelper::ctor(
                        t_40.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        208,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_40.live(), a_39);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperGE_u32_usize(&raw mut gtest_ar, c"normal_seg->offset()".as_ptr(), c"kReadOnlySize".as_ptr(), &(*__Cr_optional_695cf::<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1>::__Cr_op_arrow_ac7cb(&raw mut normal_seg)).offset(), &raw const kReadOnlySize);
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_41, Message);
                    rt::temp!(t_43, AssertHelper);
                    Message::ctor(t_41.p());
                    let a_42 = t_41.live() as *const Message;
                    AssertHelper::ctor(
                        t_43.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        209,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_43.live(), a_42);
                }
            }
        }
        SegmentedTableBase::FreeTableSegment(&raw mut table.base, *__Cr_optional_695cf::<SegmentedTableBase_SegmentBase, __optional_move_base_SegmentBase_1>::__Cr_op_deref_6bdcb(&raw mut normal_seg));
    }
}

pub static SegmentedTableBaseTest_ReadOnlySegments_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseTest_ReadOnlySegments_Test_test_info_() {
    *SegmentedTableBaseTest_ReadOnlySegments_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_ef7e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadOnlySegments".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    178,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                178,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                178,
            ),
            unique_ptr_ef7e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SegmentedTableBaseTest_ReadOnlySegments_Test>>(
                    TestFactoryImpl::<SegmentedTableBaseTest_ReadOnlySegments_Test>::internal_new_7c6b9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseTest_ReadOnlySegments_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test_vtable {
        destroy: SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut table = TestSegmentedTable::new();
        let _table = rt::guard(&raw mut table);
        let kReadOnlySize: usize = 2 * SegmentedTableBase::kSegmentSize;
        let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
        SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, kReadOnlySize, false);
        let ro_seg = SegmentedTableBase::AllocateReadOnlySegment(&raw mut table.base);
        let ro_addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(ro_seg.offset() as usize);
        {
            let _scope = rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(
                &raw mut table as *mut SegmentedTableBase,
            ));
            WriteMemory(ro_addr, 0x42);
            WriteMemory(ro_addr.wrapping_add(100), 0x43);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_u8(
                    &raw mut gtest_ar,
                    c"0x42".as_ptr(),
                    c"ReadMemory(ro_addr)".as_ptr(),
                    &0x42,
                    &ReadMemory(ro_addr),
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
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            228,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_u8(
                    &raw mut gtest_ar,
                    c"0x43".as_ptr(),
                    c"ReadMemory(ro_addr + 100)".as_ptr(),
                    &0x43,
                    &ReadMemory(ro_addr.wrapping_add(100)),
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
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            229,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
        }
        // After sealing, reads still return the previously written values.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0x42".as_ptr(),
                c"ReadMemory(ro_addr)".as_ptr(),
                &0x42,
                &ReadMemory(ro_addr),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_u8(
                &raw mut gtest_ar,
                c"0x43".as_ptr(),
                c"ReadMemory(ro_addr + 100)".as_ptr(),
                &0x43,
                &ReadMemory(ro_addr.wrapping_add(100)),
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test_test_info_() {
    *SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5c63_c5c63);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"UnsealReadOnlySegmentsScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    213,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                213,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                213,
            ),
            __Cr_unique_ptr_5c63_c5c63::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test>>(
                    TestFactoryImpl::<SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test>::internal_new_d0789(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseTest_UnsealReadOnlySegmentsScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

/// Tests that accessing freed segment memory immediately crashes.
/// This is critical for sandbox security: freed table segments must be rendered
/// inaccessible (e.g. PROT_NONE), preventing use-after-free exploits.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test_VTABLE.0.0.slots as *const rt::Table;
        // Tests that accessing freed segment memory immediately crashes.
        // This is critical for sandbox security: freed table segments must be rendered
        // inaccessible (e.g. PROT_NONE), preventing use-after-free exploits.
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 250, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset(); WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 253, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); WriteMemory(addr, 0x43); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 257, &raw mut gtest_dt)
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
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
                                    let mut segment = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
                                    {
                                        let mut gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::new_bool_0(
                                                segment.base.base.base.base.base.__Cr_has_value_const_bef97(),
                                            ),
                                            expected_result: true,
                                        };
                                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t_2, Message);
                                                rt::temp!(t_5, basic_string<i8>);
                                                rt::temp!(t_4, AssertHelper);
                                                Message::ctor(t_2.p());
                                                let a_3 = t_2.live() as *const Message;
                                                AssertHelper::ctor_string_view(
                                                    t_4.p(),
                                                    TestPartResult::kFatalFailure,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_:
                                                            c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                                .as_ptr(),
                                                        __size_: 56,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    250,
                                                    <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(
                                                            t_5.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"segment.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_5.live()
                                                    }),
                                                );
                                                AssertHelper::op_assign(t_4.live(), a_3);
                                            }
                                            return;
                                        }
                                    }
                                    let addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_arrow_ac7cb(
                                            &raw mut segment
                                        ))
                                        .offset() as usize,
                                    );
                                    WriteMemory(addr, 0x42);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x42".as_ptr(),
                                            c"ReadMemory(addr)".as_ptr(),
                                            &0x42,
                                            &ReadMemory(addr),
                                        );
                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_6, Message);
                                                rt::temp!(t_8, AssertHelper);
                                                Message::ctor(t_6.p());
                                                let a_7 = t_6.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_8.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    253,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_8.live(), a_7);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::FreeTableSegment(
                                        &raw mut table.base,
                                        *__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_deref_6bdcb(
                                            &raw mut segment
                                        ),
                                    );
                                    WriteMemory(addr, 0x43);
                                }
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        257,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_56b5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteToFreedSegmentCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    242,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                242,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                242,
            ),
            unique_ptr_56b5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test,
                >::internal_new_d5636());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_WriteToFreedSegmentCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test_VTABLE.0.0.slots
            as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 268, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset(); WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 271, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 275, &raw mut gtest_dt)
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
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
                                    let mut segment = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
                                    {
                                        let mut gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::new_bool_0(
                                                segment.base.base.base.base.base.__Cr_has_value_const_bef97(),
                                            ),
                                            expected_result: true,
                                        };
                                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t_2, Message);
                                                rt::temp!(t_5, basic_string<i8>);
                                                rt::temp!(t_4, AssertHelper);
                                                Message::ctor(t_2.p());
                                                let a_3 = t_2.live() as *const Message;
                                                AssertHelper::ctor_string_view(
                                                    t_4.p(),
                                                    TestPartResult::kFatalFailure,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_:
                                                            c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                                .as_ptr(),
                                                        __size_: 56,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    268,
                                                    <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(
                                                            t_5.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"segment.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_5.live()
                                                    }),
                                                );
                                                AssertHelper::op_assign(t_4.live(), a_3);
                                            }
                                            return;
                                        }
                                    }
                                    let addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_arrow_ac7cb(
                                            &raw mut segment
                                        ))
                                        .offset() as usize,
                                    );
                                    WriteMemory(addr, 0x42);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x42".as_ptr(),
                                            c"ReadMemory(addr)".as_ptr(),
                                            &0x42,
                                            &ReadMemory(addr),
                                        );
                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_6, Message);
                                                rt::temp!(t_8, AssertHelper);
                                                Message::ctor(t_6.p());
                                                let a_7 = t_6.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_8.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    271,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_8.live(), a_7);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::FreeTableSegment(
                                        &raw mut table.base,
                                        *__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_deref_6bdcb(
                                            &raw mut segment
                                        ),
                                    );
                                    ReadMemory(addr);
                                }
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        275,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6ea5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadFromFreedSegmentCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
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
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                260,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                260,
            ),
            unique_ptr_6ea5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test,
                >::internal_new_ee269());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_ReadFromFreedSegmentCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 286, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset() + TestSegmentedTable::kSegmentSize - 1; WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 290, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 294, &raw mut gtest_dt)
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
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
                                    let mut segment = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
                                    {
                                        let mut gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::new_bool_0(
                                                segment.base.base.base.base.base.__Cr_has_value_const_bef97(),
                                            ),
                                            expected_result: true,
                                        };
                                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t_2, Message);
                                                rt::temp!(t_5, basic_string<i8>);
                                                rt::temp!(t_4, AssertHelper);
                                                Message::ctor(t_2.p());
                                                let a_3 = t_2.live() as *const Message;
                                                AssertHelper::ctor_string_view(
                                                    t_4.p(),
                                                    TestPartResult::kFatalFailure,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_:
                                                            c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                                .as_ptr(),
                                                        __size_: 56,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    286,
                                                    <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(
                                                            t_5.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"segment.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_5.live()
                                                    }),
                                                );
                                                AssertHelper::op_assign(t_4.live(), a_3);
                                            }
                                            return;
                                        }
                                    }
                                    let addr = SegmentedTableBase::base(&raw const table.base)
                                        .wrapping_add(
                                            (*__Cr_optional_695cf::<
                                                SegmentedTableBase_SegmentBase,
                                                __optional_move_base_SegmentBase_1,
                                            >::__Cr_op_arrow_ac7cb(
                                                &raw mut segment
                                            ))
                                            .offset() as usize,
                                        )
                                        .wrapping_add(SegmentedTableBase::kSegmentSize)
                                        .wrapping_sub(1);
                                    WriteMemory(addr, 0x42);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x42".as_ptr(),
                                            c"ReadMemory(addr)".as_ptr(),
                                            &0x42,
                                            &ReadMemory(addr),
                                        );
                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_6, Message);
                                                rt::temp!(t_8, AssertHelper);
                                                Message::ctor(t_6.p());
                                                let a_7 = t_6.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_8.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    290,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_8.live(), a_7);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::FreeTableSegment(
                                        &raw mut table.base,
                                        *__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_deref_6bdcb(
                                            &raw mut segment
                                        ),
                                    );
                                    ReadMemory(addr);
                                }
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        294,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7445);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadFromFreedSegmentAtEndCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    278,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                278,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                278,
            ),
            unique_ptr_7445::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test,
                >::internal_new_26702());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_ReadFromFreedSegmentAtEndCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto segment = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(segment.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 305, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"segment.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr = table.base() + segment->offset() + TestSegmentedTable::kSegmentSize / 2; WriteMemory(addr, 0x42); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x42\", \"ReadMemory(addr)\", 0x42, ReadMemory(addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 309, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*segment); ReadMemory(addr); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 313, &raw mut gtest_dt)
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
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
                                    let mut segment = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
                                    {
                                        let mut gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::new_bool_0(
                                                segment.base.base.base.base.base.__Cr_has_value_const_bef97(),
                                            ),
                                            expected_result: true,
                                        };
                                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t_2, Message);
                                                rt::temp!(t_5, basic_string<i8>);
                                                rt::temp!(t_4, AssertHelper);
                                                Message::ctor(t_2.p());
                                                let a_3 = t_2.live() as *const Message;
                                                AssertHelper::ctor_string_view(
                                                    t_4.p(),
                                                    TestPartResult::kFatalFailure,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_:
                                                            c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                                .as_ptr(),
                                                        __size_: 56,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    305,
                                                    <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(
                                                            t_5.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"segment.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_5.live()
                                                    }),
                                                );
                                                AssertHelper::op_assign(t_4.live(), a_3);
                                            }
                                            return;
                                        }
                                    }
                                    let addr = SegmentedTableBase::base(&raw const table.base)
                                        .wrapping_add(
                                            (*__Cr_optional_695cf::<
                                                SegmentedTableBase_SegmentBase,
                                                __optional_move_base_SegmentBase_1,
                                            >::__Cr_op_arrow_ac7cb(
                                                &raw mut segment
                                            ))
                                            .offset() as usize,
                                        )
                                        .wrapping_add(SegmentedTableBase::kSegmentSize / 2);
                                    WriteMemory(addr, 0x42);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x42".as_ptr(),
                                            c"ReadMemory(addr)".as_ptr(),
                                            &0x42,
                                            &ReadMemory(addr),
                                        );
                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_6, Message);
                                                rt::temp!(t_8, AssertHelper);
                                                Message::ctor(t_6.p());
                                                let a_7 = t_6.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_8.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    309,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_8.live(), a_7);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::FreeTableSegment(
                                        &raw mut table.base,
                                        *__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_deref_6bdcb(
                                            &raw mut segment
                                        ),
                                    );
                                    ReadMemory(addr);
                                }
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        313,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_adf5_9adf5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ReadFromFreedSegmentInMiddleCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    297,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                297,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                297,
            ),
            __Cr_unique_ptr_adf5_9adf5::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test,
                >::internal_new_b7480());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_ReadFromFreedSegmentInMiddleCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test_VTABLE
                .0
                .0
                .slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                // Free seg1.
                // Accessing seg2 still works normally.
                // Accessing seg1 must crash.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto seg1 = table.TryAllocateSegment(); auto seg2 = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg1.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 326, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg1.has_value()\", \"false\", \"true\")) = ::testing::Message(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg2.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 327, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg2.has_value()\", \"false\", \"true\")) = ::testing::Message(); Address addr1 = table.base() + seg1->offset(); Address addr2 = table.base() + seg2->offset(); WriteMemory(addr1, 0x11); WriteMemory(addr2, 0x22); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x11\", \"ReadMemory(addr1)\", 0x11, ReadMemory(addr1)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 332, gtest_ar.failure_message()) = ::testing::Message(); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x22\", \"ReadMemory(addr2)\", 0x22, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 333, gtest_ar.failure_message()) = ::testing::Message(); table.FreeTableSegment(*seg1); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x22\", \"ReadMemory(addr2)\", 0x22, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 339, gtest_ar.failure_message()) = ::testing::Message(); WriteMemory(addr2, 0x33); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x33\", \"ReadMemory(addr2)\", 0x33, ReadMemory(addr2)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 341, gtest_ar.failure_message()) = ::testing::Message(); ReadMemory(addr1); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 346, &raw mut gtest_dt)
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
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
                                    let mut seg1 = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
                                    let mut seg2 = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
                                    {
                                        let mut gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::new_bool_0(
                                                seg1.base.base.base.base.base.__Cr_has_value_const_bef97(),
                                            ),
                                            expected_result: true,
                                        };
                                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t_2, Message);
                                                rt::temp!(t_5, basic_string<i8>);
                                                rt::temp!(t_4, AssertHelper);
                                                Message::ctor(t_2.p());
                                                let a_3 = t_2.live() as *const Message;
                                                AssertHelper::ctor_string_view(
                                                    t_4.p(),
                                                    TestPartResult::kFatalFailure,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_:
                                                            c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                                .as_ptr(),
                                                        __size_: 56,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    326,
                                                    <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(
                                                            t_5.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"seg1.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_5.live()
                                                    }),
                                                );
                                                AssertHelper::op_assign(t_4.live(), a_3);
                                            }
                                            return;
                                        }
                                    }
                                    {
                                        let mut gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::new_bool_0(
                                                seg2.base.base.base.base.base.__Cr_has_value_const_bef97(),
                                            ),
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
                                                    TestPartResult::kFatalFailure,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_:
                                                            c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                                .as_ptr(),
                                                        __size_: 56,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    327,
                                                    <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(
                                                            t_9.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"seg2.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_9.live()
                                                    }),
                                                );
                                                AssertHelper::op_assign(t_8.live(), a_7);
                                            }
                                            return;
                                        }
                                    }
                                    let addr1 = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_arrow_ac7cb(&raw mut seg1))
                                        .offset() as usize,
                                    );
                                    let addr2 = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_arrow_ac7cb(&raw mut seg2))
                                        .offset() as usize,
                                    );
                                    WriteMemory(addr1, 0x11);
                                    WriteMemory(addr2, 0x22);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x11".as_ptr(),
                                            c"ReadMemory(addr1)".as_ptr(),
                                            &0x11,
                                            &ReadMemory(addr1),
                                        );
                                        let _gtest_ar = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_10, Message);
                                                rt::temp!(t_12, AssertHelper);
                                                Message::ctor(t_10.p());
                                                let a_11 = t_10.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_12.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    332,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_12.live(), a_11);
                                            }
                                        }
                                    }
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x22".as_ptr(),
                                            c"ReadMemory(addr2)".as_ptr(),
                                            &0x22,
                                            &ReadMemory(addr2),
                                        );
                                        let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_13, Message);
                                                rt::temp!(t_15, AssertHelper);
                                                Message::ctor(t_13.p());
                                                let a_14 = t_13.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_15.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    333,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_15.live(), a_14);
                                            }
                                        }
                                    }
                                    SegmentedTableBase::FreeTableSegment(
                                        &raw mut table.base,
                                        *__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_deref_6bdcb(&raw mut seg1),
                                    );
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x22".as_ptr(),
                                            c"ReadMemory(addr2)".as_ptr(),
                                            &0x22,
                                            &ReadMemory(addr2),
                                        );
                                        let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_16, Message);
                                                rt::temp!(t_18, AssertHelper);
                                                Message::ctor(t_16.p());
                                                let a_17 = t_16.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_18.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    339,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_18.live(), a_17);
                                            }
                                        }
                                    }
                                    WriteMemory(addr2, 0x33);
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x33".as_ptr(),
                                            c"ReadMemory(addr2)".as_ptr(),
                                            &0x33,
                                            &ReadMemory(addr2),
                                        );
                                        let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                                        if !AssertionResult::to_bool(&raw const gtest_ar) {
                                            {
                                                rt::temp!(t_19, Message);
                                                rt::temp!(t_21, AssertHelper);
                                                Message::ctor(t_19.p());
                                                let a_20 = t_19.live() as *const Message;
                                                AssertHelper::ctor(
                                                    t_21.p(),
                                                    TestPartResult::kNonFatalFailure,
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    341,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_21.live(), a_20);
                                            }
                                        }
                                    }
                                    ReadMemory(addr1);
                                }
                            }
                            DeathTestImpl::Abort(gtest_dt as *mut DeathTestImpl, DeathTest::TEST_DID_NOT_DIE);
                        }
                        _ => {}
                    }
                }
            } else {
                jump = 0;
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        346,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6e27);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessFreedSegmentWithOtherActiveSegmentsCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    317,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                317,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                317,
            ),
            unique_ptr_6e27::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test,
                >::internal_new_472d9());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_AccessFreedSegmentWithOtherActiveSegmentsCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ Address addr = kNullAddress; { TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, 0, false); auto seg = table.TryAllocateSegment(); switch (0) case 0: default: if (const ::testing::internal::AssertionResultExpectation gtest_are_ = { ::testing::AssertionResult(seg.has_value()), true}) ; else return ::testing::internal::AssertHelper(::testing::TestPartResult::kFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 361, ::testing::internal::GetBoolAssertionFailureMessage( gtest_are_.assertion_result, \"seg.has_value()\", \"false\", \"true\")) = ::testing::Message(); addr = table.base() + seg->offset(); WriteMemory(addr, 0x42); table.TearDown(); } ReadMemory(addr); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 368, &raw mut gtest_dt)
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
                                let addr: usize;
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(&raw mut table.base, kReservationSize, 0, false);
                                    let mut seg = SegmentedTableBase::TryAllocateSegment(&raw mut table.base);
                                    {
                                        let mut gtest_are_ = AssertionResultExpectation {
                                            assertion_result: AssertionResult::new_bool_0(
                                                seg.base.base.base.base.base.__Cr_has_value_const_bef97(),
                                            ),
                                            expected_result: true,
                                        };
                                        let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                                        if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                                            {
                                                rt::temp!(t_2, Message);
                                                rt::temp!(t_5, basic_string<i8>);
                                                rt::temp!(t_4, AssertHelper);
                                                Message::ctor(t_2.p());
                                                let a_3 = t_2.live() as *const Message;
                                                AssertHelper::ctor_string_view(
                                                    t_4.p(),
                                                    TestPartResult::kFatalFailure,
                                                    basic_string_view::<i8, char_traits_i8> {
                                                        __data_:
                                                            c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                                .as_ptr(),
                                                        __size_: 56,
                                                        _of: std::marker::PhantomData,
                                                    },
                                                    361,
                                                    <basic_string<i8>>::to_string_view({
                                                        GetBoolAssertionFailureMessage(
                                                            t_5.p(),
                                                            &raw const gtest_are_.assertion_result,
                                                            c"seg.has_value()".as_ptr(),
                                                            c"false".as_ptr(),
                                                            c"true".as_ptr(),
                                                        );
                                                        t_5.live()
                                                    }),
                                                );
                                                AssertHelper::op_assign(t_4.live(), a_3);
                                            }
                                            return;
                                        }
                                    }
                                    addr = SegmentedTableBase::base(&raw const table.base).wrapping_add(
                                        (*__Cr_optional_695cf::<
                                            SegmentedTableBase_SegmentBase,
                                            __optional_move_base_SegmentBase_1,
                                        >::__Cr_op_arrow_ac7cb(&raw mut seg))
                                        .offset() as usize,
                                    );
                                    WriteMemory(addr, 0x42);
                                    SegmentedTableBase::TearDown(&raw mut table.base);
                                }
                                ReadMemory(addr);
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        368,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_8.live(), a_7);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_6cf0);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AccessAfterTearDownCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    351,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                351,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                351,
            ),
            unique_ptr_6cf0::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test,
                >::internal_new_1b3a8());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_AccessAfterTearDownCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                // Read is allowed on sealed segment.
                // Write to sealed segment must crash.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 2 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); auto ro_seg = table.AllocateReadOnlySegment(); Address ro_addr = table.base() + ro_seg.offset(); ReadMemory(ro_addr); WriteMemory(ro_addr, 0x42); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 386, &raw mut gtest_dt)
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
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    let kReadOnlySize: usize = 2 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(
                                        &raw mut table.base,
                                        kReservationSize,
                                        kReadOnlySize,
                                        false,
                                    );
                                    let ro_seg = SegmentedTableBase::AllocateReadOnlySegment(&raw mut table.base);
                                    let ro_addr = SegmentedTableBase::base(&raw const table.base)
                                        .wrapping_add(ro_seg.offset() as usize);
                                    ReadMemory(ro_addr);
                                    WriteMemory(ro_addr, 0x42);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        386,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0967);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteToSealedReadOnlySegmentCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    371,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                371,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                371,
            ),
            unique_ptr_0967::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test,
                >::internal_new_24bf5());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_WriteToSealedReadOnlySegmentCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                // After scope exit, reading still works.
                // But writing now must crash.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 2 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); auto ro_seg = table.AllocateReadOnlySegment(); Address ro_addr = table.base() + ro_seg.offset(); { TestSegmentedTable::UnsealReadOnlySegmentScope unseal_scope(&table); WriteMemory(ro_addr, 0x55); switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x55\", \"ReadMemory(ro_addr)\", 0x55, ReadMemory(ro_addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 402, gtest_ar.failure_message()) = ::testing::Message(); } switch (0) case 0: default: if (const ::testing::AssertionResult gtest_ar = (::testing::internal::EqHelper::Compare(\"0x55\", \"ReadMemory(ro_addr)\", 0x55, ReadMemory(ro_addr)))) ; else ::testing::internal::AssertHelper(::testing::TestPartResult::kNonFatalFailure, \"../../test/unittests/sandbox/segmented-table-unittest.cc\", 405, gtest_ar.failure_message()) = ::testing::Message(); WriteMemory(ro_addr, 0x66); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 409, &raw mut gtest_dt)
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
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    let kReadOnlySize: usize = 2 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(
                                        &raw mut table.base,
                                        kReservationSize,
                                        kReadOnlySize,
                                        false,
                                    );
                                    let ro_seg = SegmentedTableBase::AllocateReadOnlySegment(&raw mut table.base);
                                    let ro_addr = SegmentedTableBase::base(&raw const table.base)
                                        .wrapping_add(ro_seg.offset() as usize);
                                    {
                                        let _unseal_scope =
                                            rt::scoped(SegmentedTableBase_UnsealReadOnlySegmentScope::new(
                                                &raw mut table as *mut SegmentedTableBase,
                                            ));
                                        WriteMemory(ro_addr, 0x55);
                                        {
                                            let mut gtest_ar = rt::room!(AssertionResult);
                                            EqHelper::Compare_i32_u8(
                                                &raw mut gtest_ar,
                                                c"0x55".as_ptr(),
                                                c"ReadMemory(ro_addr)".as_ptr(),
                                                &0x55,
                                                &ReadMemory(ro_addr),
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
                                                        c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                            .as_ptr(),
                                                        402,
                                                        AssertionResult::failure_message(&raw const gtest_ar),
                                                    );
                                                    AssertHelper::op_assign(t_4.live(), a_3);
                                                }
                                            }
                                        }
                                    }
                                    {
                                        let mut gtest_ar = rt::room!(AssertionResult);
                                        EqHelper::Compare_i32_u8(
                                            &raw mut gtest_ar,
                                            c"0x55".as_ptr(),
                                            c"ReadMemory(ro_addr)".as_ptr(),
                                            &0x55,
                                            &ReadMemory(ro_addr),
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
                                                    c"../../test/unittests/sandbox/segmented-table-unittest.cc"
                                                        .as_ptr(),
                                                    405,
                                                    AssertionResult::failure_message(&raw const gtest_ar),
                                                );
                                                AssertHelper::op_assign(t_7.live(), a_6);
                                            }
                                        }
                                    }
                                    WriteMemory(ro_addr, 0x66);
                                }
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
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        409,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_a628);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WriteAfterUnsealScopeExitCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    389,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                389,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                389,
            ),
            unique_ptr_a628::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test,
                >::internal_new_5cee7());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_WriteAfterUnsealScopeExitCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test_vtable {
    pub destroy: unsafe fn(*mut SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test),
    pub delete: unsafe fn(*mut SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test),
    pub SetUp: unsafe fn(*mut SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test),
    pub TearDown: unsafe fn(*mut SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test),
    pub TestBody: unsafe fn(*mut SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test),
    pub Setup: unsafe fn(
        *mut SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test_VTABLE: rt::Const<(
    rt::VTable<SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test_vtable {
        destroy: SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test::dtor,
        delete: |p0| unsafe {
            SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test_VTABLE.0.0.slots
                as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut jump: i32 = 0;
        loop {
            if jump == 0 && AlwaysTrue() {
                // Second allocation exceeds kReadOnlySize (1 segment), must crash.
                let mut gtest_dt = std::ptr::null_mut::<DeathTest>();
                if {
                    rt::temp!(t_1, Matcher_string_ref);
                    !DeathTest::Create(c"{ TestSegmentedTable table; constexpr size_t kReservationSize = 4 * TestSegmentedTable::kSegmentSize; constexpr size_t kReadOnlySize = 1 * TestSegmentedTable::kSegmentSize; table.Initialize(kReservationSize, kReadOnlySize, false); table.AllocateReadOnlySegment(); table.AllocateReadOnlySegment(); }".as_ptr(), {
                        MakeDeathTestMatcher(t_1.p(), rt::EMPTY.as_ptr());
                        t_1.live()
                    }, c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(), 424, &raw mut gtest_dt)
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
                                {
                                    let mut table = TestSegmentedTable::new();
                                    let _table = rt::guard(&raw mut table);
                                    let kReservationSize: usize = 4 * SegmentedTableBase::kSegmentSize;
                                    let kReadOnlySize: usize = 1 * SegmentedTableBase::kSegmentSize;
                                    SegmentedTableBase::Initialize(
                                        &raw mut table.base,
                                        kReservationSize,
                                        kReadOnlySize,
                                        false,
                                    );
                                    SegmentedTableBase::AllocateReadOnlySegment(&raw mut table.base);
                                    SegmentedTableBase::AllocateReadOnlySegment(&raw mut table.base);
                                }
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
                        c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                        424,
                        DeathTest::LastMessage(),
                    );
                    AssertHelper::op_assign(t_4.live(), a_3);
                }
            }
            break;
        }
    }
}

pub static SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test_test_info_: rt::Late<
    *mut TestInfo,
> = rt::Late::zeroed();

pub unsafe fn start_SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test_test_info_() {
    *SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_405f_a405f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"SegmentedTableBaseDeathTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AllocateReadOnlySegmentBeyondLimitCrashes".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    412,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                412,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/sandbox/segmented-table-unittest.cc".as_ptr(),
                412,
            ),
            __Cr_unique_ptr_405f_a405f::release({
                *t_4.p() = make_unique_T_712::<
                    TestFactoryImpl<SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test>,
                >(TestFactoryImpl::<
                    SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test,
                >::internal_new_738ae());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl SegmentedTableBaseDeathTest_AllocateReadOnlySegmentBeyondLimitCrashes_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
