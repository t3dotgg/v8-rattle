// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/schedule-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_12eb_112eb, __Cr_unique_ptr_473f_8473f, __Cr_unique_ptr_d613_ed613, __Cr_unique_ptr_f7f8_7f7f8,
    make_unique_T_712, unique_ptr_2849, unique_ptr_3c31, unique_ptr_5376, unique_ptr_55c9, unique_ptr_74ad,
    unique_ptr_873d, unique_ptr_dc66,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::lib::tuple::{__Cr_tuple_39ed7, tuple_BasicBlock_ptr_BasicBlock_ptr, tuple_Node_ptr_Node_ptr};
use crate::src::base::flags::Flags;
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::node::Node;
use crate::src::compiler::opcodes::IrOpcode;
use crate::src::compiler::operator::Operator;
use crate::src::compiler::schedule::{BasicBlock, BasicBlock_Id, Schedule};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre_BasicBlock_ptr_BasicBlock_ptr, ElementsAre_Node_ptr_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperGT_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    GetTypeId_ScheduleTest, GetTypeId_TestWithIsolateAndZone,
};
use crate::test_::unittests::test_utils::{
    TestWithIsolate, WithDefaultPlatformMixin, WithInternalIsolateMixin, WithZoneMixin,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ElementsAre, ElementsAreMatcher, PredicateFormatterFromMatcher, PredicateFormatterFromMatcher_3f99,
    PredicateFormatterFromMatcher_f3f0, internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
    internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793, internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, SuiteApiResolver_TestWithIsolateAndZone, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTest_Constructor_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTest_Constructor_Test_vtable {
    pub destroy: unsafe fn(*mut BasicBlockTest_Constructor_Test),
    pub delete: unsafe fn(*mut BasicBlockTest_Constructor_Test),
    pub SetUp: unsafe fn(*mut BasicBlockTest_Constructor_Test),
    pub TearDown: unsafe fn(*mut BasicBlockTest_Constructor_Test),
    pub TestBody: unsafe fn(*mut BasicBlockTest_Constructor_Test),
    pub Setup: unsafe fn(*mut BasicBlockTest_Constructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicBlockTest_Constructor_Test_VTABLE: rt::Const<(rt::VTable<BasicBlockTest_Constructor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicBlockTest_Constructor_Test_vtable {
            destroy: BasicBlockTest_Constructor_Test::dtor,
            delete: |p0| unsafe {
                BasicBlockTest_Constructor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: BasicBlockTest_Constructor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl BasicBlockTest_Constructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BasicBlockTest_Constructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let id = RandomNumberGenerator::NextInt(WithInternalIsolateMixin::<TestWithIsolate>::random_number_generator(
            this as *const WithInternalIsolateMixin<TestWithIsolate>,
        ));
        rt::local!(b, BasicBlock);
        BasicBlock::ctor(
            b,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(id),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(BasicBlock::deferred(b)),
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
                            __data_: c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        23,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"b.deferred()".as_ptr(),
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
            CmpHelperGT_i32_i32(
                &raw mut gtest_ar,
                c"0".as_ptr(),
                c"b.dominator_depth()".as_ptr(),
                &0,
                &BasicBlock::dominator_depth(b),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        24,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"b.dominator()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicBlock::dominator(b),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"b.rpo_next()".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                BasicBlock::rpo_next(b),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        26,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"id".as_ptr(),
                c"b.id().ToInt()".as_ptr(),
                &raw const id,
                &BasicBlock::id(b).ToInt(),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
    }
}

pub static BasicBlockTest_Constructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicBlockTest_Constructor_Test_test_info_() {
    *BasicBlockTest_Constructor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2849);
        <basic_string<i8>>::ctor_0(t_1.p(), c"BasicBlockTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    20,
                );
                t_2.live()
            },
            GetTypeId_TestWithIsolateAndZone(),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                20,
            ),
            SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                20,
            ),
            unique_ptr_2849::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicBlockTest_Constructor_Test>>(TestFactoryImpl::<
                    BasicBlockTest_Constructor_Test,
                >::internal_new_5c4fd(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl BasicBlockTest_Constructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTest_GetCommonDominator1_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTest_GetCommonDominator1_Test_vtable {
    pub destroy: unsafe fn(*mut BasicBlockTest_GetCommonDominator1_Test),
    pub delete: unsafe fn(*mut BasicBlockTest_GetCommonDominator1_Test),
    pub SetUp: unsafe fn(*mut BasicBlockTest_GetCommonDominator1_Test),
    pub TearDown: unsafe fn(*mut BasicBlockTest_GetCommonDominator1_Test),
    pub TestBody: unsafe fn(*mut BasicBlockTest_GetCommonDominator1_Test),
    pub Setup: unsafe fn(*mut BasicBlockTest_GetCommonDominator1_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicBlockTest_GetCommonDominator1_Test_VTABLE: rt::Const<(
    rt::VTable<BasicBlockTest_GetCommonDominator1_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicBlockTest_GetCommonDominator1_Test_vtable {
        destroy: BasicBlockTest_GetCommonDominator1_Test::dtor,
        delete: |p0| unsafe {
            BasicBlockTest_GetCommonDominator1_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BasicBlockTest_GetCommonDominator1_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BasicBlockTest_GetCommonDominator1_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BasicBlockTest_GetCommonDominator1_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(b, BasicBlock);
        BasicBlock::ctor(
            b,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(0),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b, &b)".as_ptr(),
                &{ b },
                &BasicBlock::GetCommonDominator(b, b),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }
}

pub static BasicBlockTest_GetCommonDominator1_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicBlockTest_GetCommonDominator1_Test_test_info_() {
    *BasicBlockTest_GetCommonDominator1_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_f7f8_7f7f8);
            <basic_string<i8>>::ctor_0(t_1.p(), c"BasicBlockTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetCommonDominator1".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        31,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    31,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    31,
                ),
                __Cr_unique_ptr_f7f8_7f7f8::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicBlockTest_GetCommonDominator1_Test>>(
                        TestFactoryImpl::<BasicBlockTest_GetCommonDominator1_Test>::internal_new_1d1c7(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BasicBlockTest_GetCommonDominator1_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTest_GetCommonDominator2_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTest_GetCommonDominator2_Test_vtable {
    pub destroy: unsafe fn(*mut BasicBlockTest_GetCommonDominator2_Test),
    pub delete: unsafe fn(*mut BasicBlockTest_GetCommonDominator2_Test),
    pub SetUp: unsafe fn(*mut BasicBlockTest_GetCommonDominator2_Test),
    pub TearDown: unsafe fn(*mut BasicBlockTest_GetCommonDominator2_Test),
    pub TestBody: unsafe fn(*mut BasicBlockTest_GetCommonDominator2_Test),
    pub Setup: unsafe fn(*mut BasicBlockTest_GetCommonDominator2_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicBlockTest_GetCommonDominator2_Test_VTABLE: rt::Const<(
    rt::VTable<BasicBlockTest_GetCommonDominator2_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicBlockTest_GetCommonDominator2_Test_vtable {
        destroy: BasicBlockTest_GetCommonDominator2_Test::dtor,
        delete: |p0| unsafe {
            BasicBlockTest_GetCommonDominator2_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BasicBlockTest_GetCommonDominator2_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BasicBlockTest_GetCommonDominator2_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BasicBlockTest_GetCommonDominator2_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(b0, BasicBlock);
        BasicBlock::ctor(
            b0,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(0),
        );
        rt::local!(b1, BasicBlock);
        BasicBlock::ctor(
            b1,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(1),
        );
        rt::local!(b2, BasicBlock);
        BasicBlock::ctor(
            b2,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(2),
        );
        BasicBlock::set_dominator_depth(b0, 0);
        BasicBlock::set_dominator(b1, b0);
        BasicBlock::set_dominator_depth(b1, 1);
        BasicBlock::set_dominator(b2, b1);
        BasicBlock::set_dominator_depth(b2, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b0, &b1)".as_ptr(),
                &{ b0 },
                &BasicBlock::GetCommonDominator(b0, b1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b0, &b2)".as_ptr(),
                &{ b0 },
                &BasicBlock::GetCommonDominator(b0, b2),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b1, &b0)".as_ptr(),
                &{ b0 },
                &BasicBlock::GetCommonDominator(b1, b0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b2, &b0)".as_ptr(),
                &{ b0 },
                &BasicBlock::GetCommonDominator(b2, b0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b1".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b1, &b2)".as_ptr(),
                &{ b1 },
                &BasicBlock::GetCommonDominator(b1, b2),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        50,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b1".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b2, &b1)".as_ptr(),
                &{ b1 },
                &BasicBlock::GetCommonDominator(b2, b1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
    }
}

pub static BasicBlockTest_GetCommonDominator2_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicBlockTest_GetCommonDominator2_Test_test_info_() {
    *BasicBlockTest_GetCommonDominator2_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_55c9);
            <basic_string<i8>>::ctor_0(t_1.p(), c"BasicBlockTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetCommonDominator2".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        37,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    37,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    37,
                ),
                unique_ptr_55c9::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicBlockTest_GetCommonDominator2_Test>>(
                        TestFactoryImpl::<BasicBlockTest_GetCommonDominator2_Test>::internal_new_36691(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BasicBlockTest_GetCommonDominator2_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTest_GetCommonDominator3_Test {
    pub base: WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicBlockTest_GetCommonDominator3_Test_vtable {
    pub destroy: unsafe fn(*mut BasicBlockTest_GetCommonDominator3_Test),
    pub delete: unsafe fn(*mut BasicBlockTest_GetCommonDominator3_Test),
    pub SetUp: unsafe fn(*mut BasicBlockTest_GetCommonDominator3_Test),
    pub TearDown: unsafe fn(*mut BasicBlockTest_GetCommonDominator3_Test),
    pub TestBody: unsafe fn(*mut BasicBlockTest_GetCommonDominator3_Test),
    pub Setup: unsafe fn(*mut BasicBlockTest_GetCommonDominator3_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static BasicBlockTest_GetCommonDominator3_Test_VTABLE: rt::Const<(
    rt::VTable<BasicBlockTest_GetCommonDominator3_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: BasicBlockTest_GetCommonDominator3_Test_vtable {
        destroy: BasicBlockTest_GetCommonDominator3_Test::dtor,
        delete: |p0| unsafe {
            BasicBlockTest_GetCommonDominator3_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: BasicBlockTest_GetCommonDominator3_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl BasicBlockTest_GetCommonDominator3_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_ctor_19131(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
        *(this as *mut *const rt::Table) =
            &raw const BasicBlockTest_GetCommonDominator3_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(b0, BasicBlock);
        BasicBlock::ctor(
            b0,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(0),
        );
        rt::local!(b1, BasicBlock);
        BasicBlock::ctor(
            b1,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(1),
        );
        rt::local!(b2, BasicBlock);
        BasicBlock::ctor(
            b2,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(2),
        );
        rt::local!(b3, BasicBlock);
        BasicBlock::ctor(
            b3,
            WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
            ),
            BasicBlock_Id::FromInt(3),
        );
        BasicBlock::set_dominator_depth(b0, 0);
        BasicBlock::set_dominator(b1, b0);
        BasicBlock::set_dominator_depth(b1, 1);
        BasicBlock::set_dominator(b2, b0);
        BasicBlock::set_dominator_depth(b2, 1);
        BasicBlock::set_dominator(b3, b2);
        BasicBlock::set_dominator_depth(b3, 2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b1, &b3)".as_ptr(),
                &{ b0 },
                &BasicBlock::GetCommonDominator(b1, b3),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        67,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"&b0".as_ptr(),
                c"BasicBlock::GetCommonDominator(&b3, &b1)".as_ptr(),
                &{ b0 },
                &BasicBlock::GetCommonDominator(b3, b1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static BasicBlockTest_GetCommonDominator3_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_BasicBlockTest_GetCommonDominator3_Test_test_info_() {
    *BasicBlockTest_GetCommonDominator3_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_12eb_112eb);
            <basic_string<i8>>::ctor_0(t_1.p(), c"BasicBlockTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetCommonDominator3".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        55,
                    );
                    t_2.live()
                },
                GetTypeId_TestWithIsolateAndZone(),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    55,
                ),
                SuiteApiResolver_TestWithIsolateAndZone::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                    55,
                ),
                __Cr_unique_ptr_12eb_112eb::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<BasicBlockTest_GetCommonDominator3_Test>>(
                        TestFactoryImpl::<BasicBlockTest_GetCommonDominator3_Test>::internal_new_fe197(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl BasicBlockTest_GetCommonDominator3_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithInternalIsolateMixin<TestWithIsolate>>::internal_dtor_8de5d(
            this as *mut WithZoneMixin<WithInternalIsolateMixin<TestWithIsolate>>,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest {
    pub base: WithZoneMixin<WithDefaultPlatformMixin<Test>>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_vtable {
    pub destroy: unsafe fn(*mut ScheduleTest),
    pub delete: unsafe fn(*mut ScheduleTest),
    pub SetUp: unsafe fn(*mut ScheduleTest),
    pub TearDown: unsafe fn(*mut ScheduleTest),
    pub TestBody: unsafe fn(*mut ScheduleTest),
    pub Setup: unsafe fn(*mut ScheduleTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScheduleTest_VTABLE: rt::Const<(rt::VTable<ScheduleTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ScheduleTest_vtable {
        destroy: ScheduleTest::dtor,
        delete: |p0| unsafe {
            ScheduleTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ScheduleTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_dtor_c236d(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        WithZoneMixin::<WithDefaultPlatformMixin<Test>>::internal_ctor_8ea3e(
            this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
        );
        *(this as *mut *const rt::Table) = &raw const ScheduleTest_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static kCallOperator: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kCallOperator() {
    Operator::ctor(
        kCallOperator.start(),
        IrOpcode::kCall as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"MockCall".as_ptr(),
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub static kBranchOperator: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kBranchOperator() {
    Operator::ctor(
        kBranchOperator.start(),
        IrOpcode::kBranch as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"MockBranch".as_ptr(),
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

pub static kDummyOperator: rt::Late<Operator> = rt::Late::zeroed();

pub unsafe fn start_kDummyOperator() {
    Operator::ctor(
        kDummyOperator.start(),
        IrOpcode::kParameter as u16,
        <Flags<u8>>::base_new_T_a7beb(Operator::kNoProperties),
        c"Dummy".as_ptr(),
        0,
        0,
        0,
        0,
        0,
        0,
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_Constructor_Test {
    pub base: ScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_Constructor_Test_vtable {
    pub destroy: unsafe fn(*mut ScheduleTest_Constructor_Test),
    pub delete: unsafe fn(*mut ScheduleTest_Constructor_Test),
    pub SetUp: unsafe fn(*mut ScheduleTest_Constructor_Test),
    pub TearDown: unsafe fn(*mut ScheduleTest_Constructor_Test),
    pub TestBody: unsafe fn(*mut ScheduleTest_Constructor_Test),
    pub Setup: unsafe fn(*mut ScheduleTest_Constructor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScheduleTest_Constructor_Test_VTABLE: rt::Const<(rt::VTable<ScheduleTest_Constructor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleTest_Constructor_Test_vtable {
            destroy: ScheduleTest_Constructor_Test::dtor,
            delete: |p0| unsafe {
                ScheduleTest_Constructor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScheduleTest_Constructor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScheduleTest_Constructor_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScheduleTest::ctor(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) =
            &raw const ScheduleTest_Constructor_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(schedule, Schedule);
        Schedule::ctor(
            schedule,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"schedule.start()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Schedule::start(schedule),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.start()".as_ptr(),
                c"schedule.GetBlockById(BasicBlock::Id::FromInt(0))".as_ptr(),
                &Schedule::start(schedule),
                &Schedule::GetBlockById(schedule, BasicBlock_Id::FromInt(0)),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_mutrtcvoid_ref_T_1477_b6d79::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"schedule.end()".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &Schedule::end(schedule),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        89,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.end()".as_ptr(),
                c"schedule.GetBlockById(BasicBlock::Id::FromInt(1))".as_ptr(),
                &Schedule::end(schedule),
                &Schedule::GetBlockById(schedule, BasicBlock_Id::FromInt(1)),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        90,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            internal_CmpHelperNE_i8_ptr_i8_ptr_T_T_1477_3c793::<BasicBlock>(
                &raw mut gtest_ar,
                c"schedule.start()".as_ptr(),
                c"schedule.end()".as_ptr(),
                &Schedule::start(schedule),
                &Schedule::end(schedule),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        91,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
    }
}

pub static ScheduleTest_Constructor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScheduleTest_Constructor_Test_test_info_() {
    *ScheduleTest_Constructor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_473f_8473f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Constructor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    84,
                );
                t_2.live()
            },
            GetTypeId_ScheduleTest(),
            SuiteApiResolver::<ScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                84,
            ),
            SuiteApiResolver::<ScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                84,
            ),
            __Cr_unique_ptr_473f_8473f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScheduleTest_Constructor_Test>>(TestFactoryImpl::<
                    ScheduleTest_Constructor_Test,
                >::internal_new_76b36(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTest_Constructor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScheduleTest::dtor(this as *mut ScheduleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddNode_Test {
    pub base: ScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddNode_Test_vtable {
    pub destroy: unsafe fn(*mut ScheduleTest_AddNode_Test),
    pub delete: unsafe fn(*mut ScheduleTest_AddNode_Test),
    pub SetUp: unsafe fn(*mut ScheduleTest_AddNode_Test),
    pub TearDown: unsafe fn(*mut ScheduleTest_AddNode_Test),
    pub TestBody: unsafe fn(*mut ScheduleTest_AddNode_Test),
    pub Setup: unsafe fn(*mut ScheduleTest_AddNode_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScheduleTest_AddNode_Test_VTABLE: rt::Const<(rt::VTable<ScheduleTest_AddNode_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleTest_AddNode_Test_vtable {
            destroy: ScheduleTest_AddNode_Test::dtor,
            delete: |p0| unsafe {
                ScheduleTest_AddNode_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScheduleTest_AddNode_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScheduleTest_AddNode_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScheduleTest::ctor(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) = &raw const ScheduleTest_AddNode_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(schedule, Schedule);
        Schedule::ctor(
            schedule,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
        );
        let start = Schedule::start(schedule);
        let node0 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kDummyOperator.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"schedule.block(node0)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Schedule::block(schedule, node0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Schedule::AddNode(schedule, start, node0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"schedule.block(node0)".as_ptr(),
                &raw const start,
                &Schedule::block(schedule, node0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_3f99::internal_call_BasicBlock_i8_ptr_BasicBlock_ref_const_1693_fbdb5(
                &raw mut gtest_ar,
                &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<
                    ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>,
                >(ElementsAre::<*mut Node>(node0)),
                c"*start".as_ptr(),
                start,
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        103,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let node1 = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            1,
            kDummyOperator.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<BasicBlock>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"schedule.block(node1)".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                Schedule::block(schedule, node1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        Schedule::AddNode(schedule, start, node1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"schedule.block(node1)".as_ptr(),
                &raw const start,
                &Schedule::block(schedule, node1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        108,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>::internal_call_BasicBlock_i8_ptr_BasicBlock_ref_const_1693_08160(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>(ElementsAre_Node_ptr_Node_ptr(node0, node1)), c"*start".as_ptr(), start);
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Schedule::SameBasicBlock(schedule, node0, node1)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            __size_: 50,
                            _of: std::marker::PhantomData,
                        },
                        111,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_22.p(),
                                &raw const gtest_are_.assertion_result,
                                c"schedule.SameBasicBlock(node0, node1)".as_ptr(),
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
    }
}

pub static ScheduleTest_AddNode_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScheduleTest_AddNode_Test_test_info_() {
    *ScheduleTest_AddNode_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3c31);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    95,
                );
                t_2.live()
            },
            GetTypeId_ScheduleTest(),
            SuiteApiResolver::<ScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                95,
            ),
            SuiteApiResolver::<ScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                95,
            ),
            unique_ptr_3c31::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScheduleTest_AddNode_Test>>(TestFactoryImpl::<
                    ScheduleTest_AddNode_Test,
                >::internal_new_01c0c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTest_AddNode_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScheduleTest::dtor(this as *mut ScheduleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddGoto_Test {
    pub base: ScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddGoto_Test_vtable {
    pub destroy: unsafe fn(*mut ScheduleTest_AddGoto_Test),
    pub delete: unsafe fn(*mut ScheduleTest_AddGoto_Test),
    pub SetUp: unsafe fn(*mut ScheduleTest_AddGoto_Test),
    pub TearDown: unsafe fn(*mut ScheduleTest_AddGoto_Test),
    pub TestBody: unsafe fn(*mut ScheduleTest_AddGoto_Test),
    pub Setup: unsafe fn(*mut ScheduleTest_AddGoto_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScheduleTest_AddGoto_Test_VTABLE: rt::Const<(rt::VTable<ScheduleTest_AddGoto_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleTest_AddGoto_Test_vtable {
            destroy: ScheduleTest_AddGoto_Test::dtor,
            delete: |p0| unsafe {
                ScheduleTest_AddGoto_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScheduleTest_AddGoto_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScheduleTest_AddGoto_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScheduleTest::ctor(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) = &raw const ScheduleTest_AddGoto_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(schedule, Schedule);
        Schedule::ctor(
            schedule,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
        );
        let start = Schedule::start(schedule);
        let end = Schedule::end(schedule);
        let block = Schedule::NewBasicBlock(schedule);
        Schedule::AddGoto(schedule, start, block);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::PredecessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        123,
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
                c"start->SuccessorCount()".as_ptr(),
                &1,
                &BasicBlock::SuccessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        124,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"block".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const block,
                &BasicBlock::SuccessorAt(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        125,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(block)), c"start->successors()".as_ptr(), BasicBlock::successors(start));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"block->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::PredecessorCount(block),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"block->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::SuccessorCount(block),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"block->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::PredecessorAt(block, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(start)), c"block->predecessors()".as_ptr(), BasicBlock::predecessors(block));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"end->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::PredecessorCount(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"end->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::SuccessorCount(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
    }
}

pub static ScheduleTest_AddGoto_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScheduleTest_AddGoto_Test_test_info_() {
    *ScheduleTest_AddGoto_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_74ad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddGoto".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    115,
                );
                t_2.live()
            },
            GetTypeId_ScheduleTest(),
            SuiteApiResolver::<ScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                115,
            ),
            SuiteApiResolver::<ScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                115,
            ),
            unique_ptr_74ad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScheduleTest_AddGoto_Test>>(TestFactoryImpl::<
                    ScheduleTest_AddGoto_Test,
                >::internal_new_7dd20(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTest_AddGoto_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScheduleTest::dtor(this as *mut ScheduleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddCall_Test {
    pub base: ScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddCall_Test_vtable {
    pub destroy: unsafe fn(*mut ScheduleTest_AddCall_Test),
    pub delete: unsafe fn(*mut ScheduleTest_AddCall_Test),
    pub SetUp: unsafe fn(*mut ScheduleTest_AddCall_Test),
    pub TearDown: unsafe fn(*mut ScheduleTest_AddCall_Test),
    pub TestBody: unsafe fn(*mut ScheduleTest_AddCall_Test),
    pub Setup: unsafe fn(*mut ScheduleTest_AddCall_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScheduleTest_AddCall_Test_VTABLE: rt::Const<(rt::VTable<ScheduleTest_AddCall_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleTest_AddCall_Test_vtable {
            destroy: ScheduleTest_AddCall_Test::dtor,
            delete: |p0| unsafe {
                ScheduleTest_AddCall_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScheduleTest_AddCall_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScheduleTest_AddCall_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScheduleTest::ctor(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) = &raw const ScheduleTest_AddCall_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(schedule, Schedule);
        Schedule::ctor(
            schedule,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
        );
        let start = Schedule::start(schedule);
        let call = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kCallOperator.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let sblock = Schedule::NewBasicBlock(schedule);
        let eblock = Schedule::NewBasicBlock(schedule);
        Schedule::AddCall(schedule, start, call, sblock, eblock);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"schedule.block(call)".as_ptr(),
                &raw const start,
                &Schedule::block(schedule, call),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        147,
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
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::PredecessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        149,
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
                c"2u".as_ptr(),
                c"start->SuccessorCount()".as_ptr(),
                &2,
                &BasicBlock::SuccessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        150,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"sblock".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const sblock,
                &BasicBlock::SuccessorAt(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        151,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"eblock".as_ptr(),
                c"start->SuccessorAt(1)".as_ptr(),
                &raw const eblock,
                &BasicBlock::SuccessorAt(start, 1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        152,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>>::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_3fcc6(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>>(ElementsAre_BasicBlock_ptr_BasicBlock_ptr(sblock, eblock)), c"start->successors()".as_ptr(), BasicBlock::successors(start));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        153,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"sblock->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::PredecessorCount(sblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        155,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"sblock->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::SuccessorCount(sblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        156,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"sblock->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::PredecessorAt(sblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        157,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(start)), c"sblock->predecessors()".as_ptr(), BasicBlock::predecessors(sblock));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        158,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"eblock->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::PredecessorCount(eblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        160,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"eblock->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::SuccessorCount(eblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        161,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"eblock->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::PredecessorAt(eblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        162,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(start)), c"eblock->predecessors()".as_ptr(), BasicBlock::predecessors(eblock));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        163,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
    }
}

pub static ScheduleTest_AddCall_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScheduleTest_AddCall_Test_test_info_() {
    *ScheduleTest_AddCall_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_873d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddCall".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    138,
                );
                t_2.live()
            },
            GetTypeId_ScheduleTest(),
            SuiteApiResolver::<ScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                138,
            ),
            SuiteApiResolver::<ScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                138,
            ),
            unique_ptr_873d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScheduleTest_AddCall_Test>>(TestFactoryImpl::<
                    ScheduleTest_AddCall_Test,
                >::internal_new_68b18(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTest_AddCall_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScheduleTest::dtor(this as *mut ScheduleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddBranch_Test {
    pub base: ScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddBranch_Test_vtable {
    pub destroy: unsafe fn(*mut ScheduleTest_AddBranch_Test),
    pub delete: unsafe fn(*mut ScheduleTest_AddBranch_Test),
    pub SetUp: unsafe fn(*mut ScheduleTest_AddBranch_Test),
    pub TearDown: unsafe fn(*mut ScheduleTest_AddBranch_Test),
    pub TestBody: unsafe fn(*mut ScheduleTest_AddBranch_Test),
    pub Setup: unsafe fn(*mut ScheduleTest_AddBranch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScheduleTest_AddBranch_Test_VTABLE: rt::Const<(rt::VTable<ScheduleTest_AddBranch_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleTest_AddBranch_Test_vtable {
            destroy: ScheduleTest_AddBranch_Test::dtor,
            delete: |p0| unsafe {
                ScheduleTest_AddBranch_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScheduleTest_AddBranch_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScheduleTest_AddBranch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScheduleTest::ctor(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) = &raw const ScheduleTest_AddBranch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(schedule, Schedule);
        Schedule::ctor(
            schedule,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
        );
        let start = Schedule::start(schedule);
        let branch = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kBranchOperator.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let tblock = Schedule::NewBasicBlock(schedule);
        let fblock = Schedule::NewBasicBlock(schedule);
        Schedule::AddBranch(schedule, start, branch, tblock, fblock);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"schedule.block(branch)".as_ptr(),
                &raw const start,
                &Schedule::block(schedule, branch),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        176,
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
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::PredecessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        178,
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
                c"2u".as_ptr(),
                c"start->SuccessorCount()".as_ptr(),
                &2,
                &BasicBlock::SuccessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        179,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"tblock".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const tblock,
                &BasicBlock::SuccessorAt(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        180,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"fblock".as_ptr(),
                c"start->SuccessorAt(1)".as_ptr(),
                &raw const fblock,
                &BasicBlock::SuccessorAt(start, 1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        181,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>>::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_3fcc6(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>>(ElementsAre_BasicBlock_ptr_BasicBlock_ptr(tblock, fblock)), c"start->successors()".as_ptr(), BasicBlock::successors(start));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        182,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"tblock->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::PredecessorCount(tblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"tblock->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::SuccessorCount(tblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        185,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"tblock->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::PredecessorAt(tblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        186,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(start)), c"tblock->predecessors()".as_ptr(), BasicBlock::predecessors(tblock));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        187,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"fblock->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::PredecessorCount(fblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        189,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"fblock->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::SuccessorCount(fblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        190,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"start".as_ptr(),
                c"fblock->PredecessorAt(0)".as_ptr(),
                &raw const start,
                &BasicBlock::PredecessorAt(fblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        191,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(start)), c"fblock->predecessors()".as_ptr(), BasicBlock::predecessors(fblock));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        192,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
    }
}

pub static ScheduleTest_AddBranch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScheduleTest_AddBranch_Test_test_info_() {
    *ScheduleTest_AddBranch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dc66);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddBranch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    167,
                );
                t_2.live()
            },
            GetTypeId_ScheduleTest(),
            SuiteApiResolver::<ScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                167,
            ),
            SuiteApiResolver::<ScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                167,
            ),
            unique_ptr_dc66::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScheduleTest_AddBranch_Test>>(TestFactoryImpl::<
                    ScheduleTest_AddBranch_Test,
                >::internal_new_78c32(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTest_AddBranch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScheduleTest::dtor(this as *mut ScheduleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddReturn_Test {
    pub base: ScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_AddReturn_Test_vtable {
    pub destroy: unsafe fn(*mut ScheduleTest_AddReturn_Test),
    pub delete: unsafe fn(*mut ScheduleTest_AddReturn_Test),
    pub SetUp: unsafe fn(*mut ScheduleTest_AddReturn_Test),
    pub TearDown: unsafe fn(*mut ScheduleTest_AddReturn_Test),
    pub TestBody: unsafe fn(*mut ScheduleTest_AddReturn_Test),
    pub Setup: unsafe fn(*mut ScheduleTest_AddReturn_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScheduleTest_AddReturn_Test_VTABLE: rt::Const<(rt::VTable<ScheduleTest_AddReturn_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleTest_AddReturn_Test_vtable {
            destroy: ScheduleTest_AddReturn_Test::dtor,
            delete: |p0| unsafe {
                ScheduleTest_AddReturn_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScheduleTest_AddReturn_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScheduleTest_AddReturn_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScheduleTest::ctor(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) = &raw const ScheduleTest_AddReturn_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(schedule, Schedule);
        Schedule::ctor(
            schedule,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
        );
        let start = Schedule::start(schedule);
        let end = Schedule::end(schedule);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kDummyOperator.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        Schedule::AddReturn(schedule, start, node);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::PredecessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        204,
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
                c"start->SuccessorCount()".as_ptr(),
                &1,
                &BasicBlock::SuccessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        205,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const end,
                &BasicBlock::SuccessorAt(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        206,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(end)), c"start->successors()".as_ptr(), BasicBlock::successors(start));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        207,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static ScheduleTest_AddReturn_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScheduleTest_AddReturn_Test_test_info_() {
    *ScheduleTest_AddReturn_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_d613_ed613);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddReturn".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    196,
                );
                t_2.live()
            },
            GetTypeId_ScheduleTest(),
            SuiteApiResolver::<ScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                196,
            ),
            SuiteApiResolver::<ScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                196,
            ),
            __Cr_unique_ptr_d613_ed613::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScheduleTest_AddReturn_Test>>(TestFactoryImpl::<
                    ScheduleTest_AddReturn_Test,
                >::internal_new_2ac1d(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTest_AddReturn_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScheduleTest::dtor(this as *mut ScheduleTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_InsertBranch_Test {
    pub base: ScheduleTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ScheduleTest_InsertBranch_Test_vtable {
    pub destroy: unsafe fn(*mut ScheduleTest_InsertBranch_Test),
    pub delete: unsafe fn(*mut ScheduleTest_InsertBranch_Test),
    pub SetUp: unsafe fn(*mut ScheduleTest_InsertBranch_Test),
    pub TearDown: unsafe fn(*mut ScheduleTest_InsertBranch_Test),
    pub TestBody: unsafe fn(*mut ScheduleTest_InsertBranch_Test),
    pub Setup: unsafe fn(*mut ScheduleTest_InsertBranch_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ScheduleTest_InsertBranch_Test_VTABLE: rt::Const<(rt::VTable<ScheduleTest_InsertBranch_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ScheduleTest_InsertBranch_Test_vtable {
            destroy: ScheduleTest_InsertBranch_Test::dtor,
            delete: |p0| unsafe {
                ScheduleTest_InsertBranch_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: ScheduleTest_InsertBranch_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ScheduleTest_InsertBranch_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ScheduleTest::ctor(this as *mut ScheduleTest);
        *(this as *mut *const rt::Table) =
            &raw const ScheduleTest_InsertBranch_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(schedule, Schedule);
        Schedule::ctor(
            schedule,
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
        );
        let start = Schedule::start(schedule);
        let end = Schedule::end(schedule);
        let node = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kDummyOperator.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let branch = Node::New(
            WithZoneMixin::<WithDefaultPlatformMixin<Test>>::zone(
                this as *mut WithZoneMixin<WithDefaultPlatformMixin<Test>>,
            ),
            0,
            kBranchOperator.p(),
            0,
            std::ptr::null::<*mut Node>(),
            false,
        );
        let tblock = Schedule::NewBasicBlock(schedule);
        let fblock = Schedule::NewBasicBlock(schedule);
        let mblock = Schedule::NewBasicBlock(schedule);
        Schedule::AddReturn(schedule, start, node);
        Schedule::AddGoto(schedule, tblock, mblock);
        Schedule::AddGoto(schedule, fblock, mblock);
        Schedule::InsertBranch(schedule, start, mblock, branch, tblock, fblock);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"start->PredecessorCount()".as_ptr(),
                &0,
                &BasicBlock::PredecessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        227,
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
                c"2u".as_ptr(),
                c"start->SuccessorCount()".as_ptr(),
                &2,
                &BasicBlock::SuccessorCount(start),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        228,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"tblock".as_ptr(),
                c"start->SuccessorAt(0)".as_ptr(),
                &raw const tblock,
                &BasicBlock::SuccessorAt(start, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        229,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"fblock".as_ptr(),
                c"start->SuccessorAt(1)".as_ptr(),
                &raw const fblock,
                &BasicBlock::SuccessorAt(start, 1),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>>::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_3fcc6(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>>(ElementsAre_BasicBlock_ptr_BasicBlock_ptr(tblock, fblock)), c"start->successors()".as_ptr(), BasicBlock::successors(start));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        231,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"mblock->PredecessorCount()".as_ptr(),
                &2,
                &BasicBlock::PredecessorCount(mblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"mblock->SuccessorCount()".as_ptr(),
                &1,
                &BasicBlock::SuccessorCount(mblock),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        234,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"end".as_ptr(),
                c"mblock->SuccessorAt(0)".as_ptr(),
                &raw const end,
                &BasicBlock::SuccessorAt(mblock, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        235,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher::<ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>>::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_3fcc6(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>>(ElementsAre_BasicBlock_ptr_BasicBlock_ptr(tblock, fblock)), c"mblock->predecessors()".as_ptr(), BasicBlock::predecessors(mblock));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        236,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(end)), c"mblock->successors()".as_ptr(), BasicBlock::successors(mblock));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        237,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"end->PredecessorCount()".as_ptr(),
                &1,
                &BasicBlock::PredecessorCount(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        239,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"end->SuccessorCount()".as_ptr(),
                &0,
                &BasicBlock::SuccessorCount(end),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        240,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<BasicBlock>(
                &raw mut gtest_ar,
                c"mblock".as_ptr(),
                c"end->PredecessorAt(0)".as_ptr(),
                &raw const mblock,
                &BasicBlock::PredecessorAt(end, 0),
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            PredicateFormatterFromMatcher_f3f0::internal_call_ZoneVector_BasicBlock_ptr_i8_ptr_ZoneVector_BasicBlock_ptr_ref_const_1693_ae30b(&raw mut gtest_ar, &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>(ElementsAre::<*mut BasicBlock>(mblock)), c"end->predecessors()".as_ptr(), BasicBlock::predecessors(end));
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
                        c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                        242,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
    }
}

pub static ScheduleTest_InsertBranch_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ScheduleTest_InsertBranch_Test_test_info_() {
    *ScheduleTest_InsertBranch_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5376);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ScheduleTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"InsertBranch".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    211,
                );
                t_2.live()
            },
            GetTypeId_ScheduleTest(),
            SuiteApiResolver::<ScheduleTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                211,
            ),
            SuiteApiResolver::<ScheduleTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/schedule-unittest.cc".as_ptr(),
                211,
            ),
            unique_ptr_5376::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ScheduleTest_InsertBranch_Test>>(TestFactoryImpl::<
                    ScheduleTest_InsertBranch_Test,
                >::internal_new_d2e63(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ScheduleTest_InsertBranch_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ScheduleTest::dtor(this as *mut ScheduleTest); }
}
