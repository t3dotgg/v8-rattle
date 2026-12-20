// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/base/worklist-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_5d23_25d23, __Cr_unique_ptr_8026_08026, __Cr_unique_ptr_923c_c923c, __Cr_unique_ptr_e79e_0e79e,
    make_unique_T_712, unique_ptr_0798, unique_ptr_1963, unique_ptr_2ad5, unique_ptr_304e, unique_ptr_5685,
    unique_ptr_606c, unique_ptr_77cc, unique_ptr_7c39, unique_ptr_8616, unique_ptr_8c2b, unique_ptr_98ea,
    unique_ptr_Segment_fn, unique_ptr_af80, unique_ptr_c528, unique_ptr_dcad, unique_ptr_efd6, unique_ptr_f2e5,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::heap::base::worklist::{SegmentBase, Worklist, Worklist_Local, Worklist_Segment};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, CmpHelperNE_SomeObject_ptr_SomeObject_ptr, EqHelper, Test, TestInfo,
    Test_Setup_should_be_spelled_SetUp,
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
pub struct SomeObject {
    pub _empty: u8,
}

pub const kMinSegmentSize: usize = 64;

pub unsafe fn CreateTemporarySegment(min_segment_size: usize) -> unique_ptr_Segment_fn {
    unique_ptr_Segment_fn::new_T_T_176(
        Worklist_Segment::<*mut SomeObject, 64>::Create(min_segment_size as u16),
        CreateTemporarySegment_Lambda::to_fn(&CreateTemporarySegment_Lambda { _empty: 0 }),
    )
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CreateTemporarySegment_Lambda {
    pub _empty: u8,
}

impl CreateTemporarySegment_Lambda {
    #[inline]
    pub unsafe fn __invoke(s: *mut Worklist_Segment<*mut SomeObject, 64>) { Self::call(std::ptr::null::<Self>(), s); }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut Worklist_Segment<*mut SomeObject, 64>)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, s: *mut Worklist_Segment<*mut SomeObject, 64>) {
        Worklist_Segment::<*mut SomeObject, 64>::Delete(s);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentCreate_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentCreate_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SegmentCreate_Test),
    pub delete: unsafe fn(*mut WorkListTest_SegmentCreate_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SegmentCreate_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SegmentCreate_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SegmentCreate_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SegmentCreate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SegmentCreate_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_SegmentCreate_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_SegmentCreate_Test_vtable {
            destroy: WorkListTest_SegmentCreate_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_SegmentCreate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_SegmentCreate_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_SegmentCreate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut segment = CreateTemporarySegment(kMinSegmentSize);
        let _segment = rt::guard(&raw mut segment);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsEmpty()),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        26,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &0,
                &(*segment.__Cr_op_arrow_const_84ff0()).base.Size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsFull()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        28,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsFull()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_11.live()
                        }),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SegmentCreate_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SegmentCreate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SegmentCreate_Test_test_info_() {
    *WorkListTest_SegmentCreate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_8026_08026);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentCreate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    24,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                24,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                24,
            ),
            __Cr_unique_ptr_8026_08026::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_SegmentCreate_Test>>(TestFactoryImpl::<
                    WorkListTest_SegmentCreate_Test,
                >::internal_new_a4127(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SegmentCreate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentPush_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentPush_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SegmentPush_Test),
    pub delete: unsafe fn(*mut WorkListTest_SegmentPush_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SegmentPush_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SegmentPush_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SegmentPush_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SegmentPush_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SegmentPush_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_SegmentPush_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_SegmentPush_Test_vtable {
            destroy: WorkListTest_SegmentPush_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_SegmentPush_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_SegmentPush_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_SegmentPush_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut segment = CreateTemporarySegment(kMinSegmentSize);
        let _segment = rt::guard(&raw mut segment);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &0,
                &(*segment.__Cr_op_arrow_const_84ff0()).base.Size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Worklist_Segment::<*mut SomeObject, 64>::Push(
            segment.__Cr_op_arrow_const_84ff0(),
            std::ptr::null_mut::<SomeObject>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &1,
                &(*segment.__Cr_op_arrow_const_84ff0()).base.Size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SegmentPush_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SegmentPush_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SegmentPush_Test_test_info_() {
    *WorkListTest_SegmentPush_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_efd6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentPush".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    31,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                31,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                31,
            ),
            unique_ptr_efd6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_SegmentPush_Test>>(TestFactoryImpl::<
                    WorkListTest_SegmentPush_Test,
                >::internal_new_bddcd(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SegmentPush_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentPushPop_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentPushPop_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SegmentPushPop_Test),
    pub delete: unsafe fn(*mut WorkListTest_SegmentPushPop_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SegmentPushPop_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SegmentPushPop_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SegmentPushPop_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SegmentPushPop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SegmentPushPop_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_SegmentPushPop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_SegmentPushPop_Test_vtable {
            destroy: WorkListTest_SegmentPushPop_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_SegmentPushPop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_SegmentPushPop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_SegmentPushPop_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut segment = CreateTemporarySegment(kMinSegmentSize);
        let _segment = rt::guard(&raw mut segment);
        Worklist_Segment::<*mut SomeObject, 64>::Push(
            segment.__Cr_op_arrow_const_84ff0(),
            std::ptr::null_mut::<SomeObject>(),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &1,
                &(*segment.__Cr_op_arrow_const_84ff0()).base.Size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut dummy = rt::room!(SomeObject);
        let mut object = &raw mut dummy;
        Worklist_Segment::<*mut SomeObject, 64>::Pop(segment.__Cr_op_arrow_const_84ff0(), &raw mut object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"segment->Size()".as_ptr(),
                &0,
                &(*segment.__Cr_op_arrow_const_84ff0()).base.Size(),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<SomeObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"object".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                object,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SegmentPushPop_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SegmentPushPop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SegmentPushPop_Test_test_info_() {
    *WorkListTest_SegmentPushPop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_923c_c923c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentPushPop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    38,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                38,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                38,
            ),
            __Cr_unique_ptr_923c_c923c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_SegmentPushPop_Test>>(TestFactoryImpl::<
                    WorkListTest_SegmentPushPop_Test,
                >::internal_new_44b7e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SegmentPushPop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentIsEmpty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentIsEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SegmentIsEmpty_Test),
    pub delete: unsafe fn(*mut WorkListTest_SegmentIsEmpty_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SegmentIsEmpty_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SegmentIsEmpty_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SegmentIsEmpty_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SegmentIsEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SegmentIsEmpty_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_SegmentIsEmpty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_SegmentIsEmpty_Test_vtable {
            destroy: WorkListTest_SegmentIsEmpty_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_SegmentIsEmpty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_SegmentIsEmpty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_SegmentIsEmpty_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut segment = CreateTemporarySegment(kMinSegmentSize);
        let _segment = rt::guard(&raw mut segment);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsEmpty()),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        51,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
        Worklist_Segment::<*mut SomeObject, 64>::Push(
            segment.__Cr_op_arrow_const_84ff0(),
            std::ptr::null_mut::<SomeObject>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsEmpty()),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        53,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SegmentIsEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SegmentIsEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SegmentIsEmpty_Test_test_info_() {
    *WorkListTest_SegmentIsEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_77cc);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentIsEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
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
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                49,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                49,
            ),
            unique_ptr_77cc::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_SegmentIsEmpty_Test>>(TestFactoryImpl::<
                    WorkListTest_SegmentIsEmpty_Test,
                >::internal_new_a62a0(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SegmentIsEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentIsFull_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentIsFull_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SegmentIsFull_Test),
    pub delete: unsafe fn(*mut WorkListTest_SegmentIsFull_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SegmentIsFull_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SegmentIsFull_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SegmentIsFull_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SegmentIsFull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SegmentIsFull_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_SegmentIsFull_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_SegmentIsFull_Test_vtable {
            destroy: WorkListTest_SegmentIsFull_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_SegmentIsFull_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_SegmentIsFull_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_SegmentIsFull_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut segment = CreateTemporarySegment(kMinSegmentSize);
        let _segment = rt::guard(&raw mut segment);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsFull()),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        58,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsFull()".as_ptr(),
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
        let mut i: usize = 0;
        while i < (*segment.__Cr_op_arrow_const_84ff0()).base.Capacity() {
            Worklist_Segment::<*mut SomeObject, 64>::Push(
                segment.__Cr_op_arrow_const_84ff0(),
                std::ptr::null_mut::<SomeObject>(),
            );
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsFull()),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        62,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsFull()".as_ptr(),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SegmentIsFull_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SegmentIsFull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SegmentIsFull_Test_test_info_() {
    *WorkListTest_SegmentIsFull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8616);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentIsFull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    56,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                56,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                56,
            ),
            unique_ptr_8616::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_SegmentIsFull_Test>>(TestFactoryImpl::<
                    WorkListTest_SegmentIsFull_Test,
                >::internal_new_06700(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SegmentIsFull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentClear_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentClear_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SegmentClear_Test),
    pub delete: unsafe fn(*mut WorkListTest_SegmentClear_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SegmentClear_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SegmentClear_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SegmentClear_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SegmentClear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SegmentClear_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_SegmentClear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_SegmentClear_Test_vtable {
            destroy: WorkListTest_SegmentClear_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_SegmentClear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_SegmentClear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_SegmentClear_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut segment = CreateTemporarySegment(kMinSegmentSize);
        let _segment = rt::guard(&raw mut segment);
        Worklist_Segment::<*mut SomeObject, 64>::Push(
            segment.__Cr_op_arrow_const_84ff0(),
            std::ptr::null_mut::<SomeObject>(),
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsEmpty()),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        68,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
        SegmentBase::Clear(segment.__Cr_op_arrow_const_84ff0() as *mut SegmentBase);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsEmpty()),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        70,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
        let mut i: usize = 0;
        while i < (*segment.__Cr_op_arrow_const_84ff0()).base.Capacity() {
            Worklist_Segment::<*mut SomeObject, 64>::Push(
                segment.__Cr_op_arrow_const_84ff0(),
                std::ptr::null_mut::<SomeObject>(),
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SegmentClear_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SegmentClear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SegmentClear_Test_test_info_() {
    *WorkListTest_SegmentClear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5d23_25d23);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentClear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    65,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                65,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                65,
            ),
            __Cr_unique_ptr_5d23_25d23::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_SegmentClear_Test>>(TestFactoryImpl::<
                    WorkListTest_SegmentClear_Test,
                >::internal_new_1bafe(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SegmentClear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentUpdateFalse_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentUpdateFalse_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SegmentUpdateFalse_Test),
    pub delete: unsafe fn(*mut WorkListTest_SegmentUpdateFalse_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SegmentUpdateFalse_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SegmentUpdateFalse_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SegmentUpdateFalse_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SegmentUpdateFalse_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SegmentUpdateFalse_Test_VTABLE: rt::Const<(
    rt::VTable<WorkListTest_SegmentUpdateFalse_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTest_SegmentUpdateFalse_Test_vtable {
        destroy: WorkListTest_SegmentUpdateFalse_Test::dtor,
        delete: |p0| unsafe {
            WorkListTest_SegmentUpdateFalse_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkListTest_SegmentUpdateFalse_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkListTest_SegmentUpdateFalse_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut segment = CreateTemporarySegment(kMinSegmentSize);
        let _segment = rt::guard(&raw mut segment);
        let mut object = std::ptr::null_mut::<SomeObject>();
        object = &raw mut object as *mut SomeObject;
        Worklist_Segment::<*mut SomeObject, 64>::Push(segment.__Cr_op_arrow_const_84ff0(), object);
        Worklist_Segment::<*mut SomeObject, 64>::base_Update_Lambda_Lambda_283_cd5cc(
            segment.__Cr_op_arrow_const_84ff0(),
            WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda { _empty: 0 },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0((*segment.__Cr_op_arrow_const_84ff0()).base.IsEmpty()),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        82,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"segment->IsEmpty()".as_ptr(),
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
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SegmentUpdateFalse_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SegmentUpdateFalse_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SegmentUpdateFalse_Test_test_info_() {
    *WorkListTest_SegmentUpdateFalse_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_e79e_0e79e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentUpdateFalse".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    76,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                76,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                76,
            ),
            __Cr_unique_ptr_e79e_0e79e::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WorkListTest_SegmentUpdateFalse_Test>>(TestFactoryImpl::<
                        WorkListTest_SegmentUpdateFalse_Test,
                    >::internal_new_5ee99(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SegmentUpdateFalse_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WorkListTest_SegmentUpdateFalse_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, object: *mut SomeObject, out: *mut *mut SomeObject) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentUpdate_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentUpdate_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SegmentUpdate_Test),
    pub delete: unsafe fn(*mut WorkListTest_SegmentUpdate_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SegmentUpdate_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SegmentUpdate_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SegmentUpdate_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SegmentUpdate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SegmentUpdate_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_SegmentUpdate_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_SegmentUpdate_Test_vtable {
            destroy: WorkListTest_SegmentUpdate_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_SegmentUpdate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_SegmentUpdate_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_SegmentUpdate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut segment = CreateTemporarySegment(kMinSegmentSize);
        let _segment = rt::guard(&raw mut segment);
        let mut objectA = std::ptr::null_mut::<SomeObject>();
        objectA = &raw mut objectA as *mut SomeObject;
        let mut objectB = std::ptr::null_mut::<SomeObject>();
        objectB = &raw mut objectB as *mut SomeObject;
        Worklist_Segment::<*mut SomeObject, 64>::Push(segment.__Cr_op_arrow_const_84ff0(), objectA);
        Worklist_Segment::<*mut SomeObject, 64>::base_Update_Lambda_Lambda_283_1061c(
            segment.__Cr_op_arrow_const_84ff0(),
            WorkListTest_SegmentUpdate_Test_TestBody_Lambda { objectB },
        );
        let mut object = std::ptr::null_mut::<SomeObject>();
        Worklist_Segment::<*mut SomeObject, 64>::Pop(segment.__Cr_op_arrow_const_84ff0(), &raw mut object);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<SomeObject>(
                &raw mut gtest_ar,
                c"object".as_ptr(),
                c"objectB".as_ptr(),
                &raw const object,
                &raw const objectB,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        98,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SegmentUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SegmentUpdate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SegmentUpdate_Test_test_info_() {
    *WorkListTest_SegmentUpdate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_1963);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SegmentUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    85,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                85,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                85,
            ),
            unique_ptr_1963::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_SegmentUpdate_Test>>(TestFactoryImpl::<
                    WorkListTest_SegmentUpdate_Test,
                >::internal_new_50147(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SegmentUpdate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SegmentUpdate_Test_TestBody_Lambda {
    pub objectB: *mut SomeObject,
}

impl WorkListTest_SegmentUpdate_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, object: *mut SomeObject, out: *mut *mut SomeObject) -> bool {
        *out = (*this).objectB;
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_CreateEmpty_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_CreateEmpty_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_CreateEmpty_Test),
    pub delete: unsafe fn(*mut WorkListTest_CreateEmpty_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_CreateEmpty_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_CreateEmpty_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_CreateEmpty_Test),
    pub Setup: unsafe fn(*mut WorkListTest_CreateEmpty_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_CreateEmpty_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_CreateEmpty_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_CreateEmpty_Test_vtable {
            destroy: WorkListTest_CreateEmpty_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_CreateEmpty_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_CreateEmpty_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_CreateEmpty_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local = rt::guard(&raw mut worklist_local);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
                )),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        104,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist)),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        105,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_CreateEmpty_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_CreateEmpty_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_CreateEmpty_Test_test_info_() {
    *WorkListTest_CreateEmpty_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_98ea);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CreateEmpty".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_98ea::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_CreateEmpty_Test>>(TestFactoryImpl::<
                    WorkListTest_CreateEmpty_Test,
                >::internal_new_f7617(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_CreateEmpty_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_LocalPushPop_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_LocalPushPop_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_LocalPushPop_Test),
    pub delete: unsafe fn(*mut WorkListTest_LocalPushPop_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_LocalPushPop_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_LocalPushPop_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_LocalPushPop_Test),
    pub Setup: unsafe fn(*mut WorkListTest_LocalPushPop_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_LocalPushPop_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_LocalPushPop_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_LocalPushPop_Test_vtable {
            destroy: WorkListTest_LocalPushPop_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_LocalPushPop_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_LocalPushPop_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_LocalPushPop_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local = rt::guard(&raw mut worklist_local);
        let mut dummy = rt::room!(SomeObject);
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, &raw mut dummy);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        114,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                    &raw mut worklist_local,
                    &raw mut retrieved,
                )),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        115,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.Pop(&retrieved)".as_ptr(),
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
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<SomeObject>(
                &raw mut gtest_ar,
                c"&dummy".as_ptr(),
                c"retrieved".as_ptr(),
                &&raw mut dummy,
                &raw const retrieved,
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_LocalPushPop_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_LocalPushPop_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_LocalPushPop_Test_test_info_() {
    *WorkListTest_LocalPushPop_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_606c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LocalPushPop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    108,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                108,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                108,
            ),
            unique_ptr_606c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_LocalPushPop_Test>>(TestFactoryImpl::<
                    WorkListTest_LocalPushPop_Test,
                >::internal_new_5829e(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_LocalPushPop_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_LocalPushStaysPrivate_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_LocalPushStaysPrivate_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_LocalPushStaysPrivate_Test),
    pub delete: unsafe fn(*mut WorkListTest_LocalPushStaysPrivate_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_LocalPushStaysPrivate_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_LocalPushStaysPrivate_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_LocalPushStaysPrivate_Test),
    pub Setup: unsafe fn(*mut WorkListTest_LocalPushStaysPrivate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_LocalPushStaysPrivate_Test_VTABLE: rt::Const<(
    rt::VTable<WorkListTest_LocalPushStaysPrivate_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTest_LocalPushStaysPrivate_Test_vtable {
        destroy: WorkListTest_LocalPushStaysPrivate_Test::dtor,
        delete: |p0| unsafe {
            WorkListTest_LocalPushStaysPrivate_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkListTest_LocalPushStaysPrivate_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkListTest_LocalPushStaysPrivate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local1 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local1 = rt::guard(&raw mut worklist_local1);
        let mut worklist_local2 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local2 = rt::guard(&raw mut worklist_local2);
        let mut dummy = rt::room!(SomeObject);
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist)),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        125,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        126,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local1, &raw mut dummy);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        128,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                    &raw mut worklist_local2,
                    &raw mut retrieved,
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_11, Message);
                    rt::temp!(t_14, basic_string<i8>);
                    rt::temp!(t_13, AssertHelper);
                    Message::ctor(t_11.p());
                    let a_12 = t_11.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_13.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        129,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local2.Pop(&retrieved)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_14.live()
                        }),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_mutrtcvoid_T_1434_1dfdb::<SomeObject>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"retrieved".as_ptr(),
                std::ptr::null_mut::<rt::c_void>(),
                retrieved,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        130,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                    &raw mut worklist_local1,
                    &raw mut retrieved,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        131,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local1.Pop(&retrieved)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<SomeObject>(
                &raw mut gtest_ar,
                c"&dummy".as_ptr(),
                c"retrieved".as_ptr(),
                &&raw mut dummy,
                &raw const retrieved,
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_22, Message);
                    rt::temp!(t_24, AssertHelper);
                    Message::ctor(t_22.p());
                    let a_23 = t_22.live() as *const Message;
                    AssertHelper::ctor(
                        t_24.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        132,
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
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_LocalPushStaysPrivate_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_LocalPushStaysPrivate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_LocalPushStaysPrivate_Test_test_info_() {
    *WorkListTest_LocalPushStaysPrivate_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_af80);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"LocalPushStaysPrivate".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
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
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    119,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    119,
                ),
                unique_ptr_af80::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_LocalPushStaysPrivate_Test>>(
                        TestFactoryImpl::<WorkListTest_LocalPushStaysPrivate_Test>::internal_new_2fcc9(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WorkListTest_LocalPushStaysPrivate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_LocalClear_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_LocalClear_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_LocalClear_Test),
    pub delete: unsafe fn(*mut WorkListTest_LocalClear_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_LocalClear_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_LocalClear_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_LocalClear_Test),
    pub Setup: unsafe fn(*mut WorkListTest_LocalClear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_LocalClear_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_LocalClear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_LocalClear_Test_vtable {
            destroy: WorkListTest_LocalClear_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_LocalClear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_LocalClear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_LocalClear_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local = rt::guard(&raw mut worklist_local);
        let mut object = std::ptr::null_mut::<SomeObject>();
        object = &raw mut object as *mut SomeObject;
        // Check push segment:
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
                )),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        142,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
                )),
                expected_result: false,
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        144,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_8.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_8.live()
                        }),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
        Worklist_Local::<*mut SomeObject, 64>::Clear(&raw mut worklist_local);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_9, Message);
                    rt::temp!(t_12, basic_string<i8>);
                    rt::temp!(t_11, AssertHelper);
                    Message::ctor(t_9.p());
                    let a_10 = t_9.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_11.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        146,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_12.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_12.live()
                        }),
                    );
                    AssertHelper::op_assign(t_11.live(), a_10);
                }
            }
        }
        // Check pop segment:
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, object);
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, object);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
                )),
                expected_result: false,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_16, basic_string<i8>);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        150,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_16.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_16.live()
                        }),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
                )),
                expected_result: true,
            };
            let _gtest_are__5 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_17, Message);
                    rt::temp!(t_20, basic_string<i8>);
                    rt::temp!(t_19, AssertHelper);
                    Message::ctor(t_17.p());
                    let a_18 = t_17.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_19.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        152,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_20.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_20.live()
                        }),
                    );
                    AssertHelper::op_assign(t_19.live(), a_18);
                }
            }
        }
        let mut retrieved = std::ptr::null_mut::<SomeObject>();
        Worklist_Local::<*mut SomeObject, 64>::Pop(&raw mut worklist_local, &raw mut retrieved);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
                )),
                expected_result: false,
            };
            let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        155,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_24.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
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
        Worklist_Local::<*mut SomeObject, 64>::Clear(&raw mut worklist_local);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::IsLocalEmpty(
                    &raw const worklist_local,
                )),
                expected_result: true,
            };
            let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_25, Message);
                    rt::temp!(t_28, basic_string<i8>);
                    rt::temp!(t_27, AssertHelper);
                    Message::ctor(t_25.p());
                    let a_26 = t_25.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_27.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        157,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_28.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local.IsLocalEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_28.live()
                        }),
                    );
                    AssertHelper::op_assign(t_27.live(), a_26);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_LocalClear_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_LocalClear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_LocalClear_Test_test_info_() {
    *WorkListTest_LocalClear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_8c2b);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"LocalClear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    136,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                136,
            ),
            unique_ptr_8c2b::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_LocalClear_Test>>(TestFactoryImpl::<
                    WorkListTest_LocalClear_Test,
                >::internal_new_e8bb9(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_LocalClear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_GlobalUpdateNull_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_GlobalUpdateNull_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_GlobalUpdateNull_Test),
    pub delete: unsafe fn(*mut WorkListTest_GlobalUpdateNull_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_GlobalUpdateNull_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_GlobalUpdateNull_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_GlobalUpdateNull_Test),
    pub Setup: unsafe fn(*mut WorkListTest_GlobalUpdateNull_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_GlobalUpdateNull_Test_VTABLE: rt::Const<(
    rt::VTable<WorkListTest_GlobalUpdateNull_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTest_GlobalUpdateNull_Test_vtable {
        destroy: WorkListTest_GlobalUpdateNull_Test::dtor,
        delete: |p0| unsafe {
            WorkListTest_GlobalUpdateNull_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkListTest_GlobalUpdateNull_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkListTest_GlobalUpdateNull_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local = rt::guard(&raw mut worklist_local);
        let mut object = std::ptr::null_mut::<SomeObject>();
        object = &raw mut object as *mut SomeObject;
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, object);
        }
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, object);
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local);
        Worklist::<*mut SomeObject, 64>::base_Update_Lambda_Lambda_153_f0fa5(
            worklist,
            WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda { _empty: 0 },
        );
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist)),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        171,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        172,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_7.live(), a_6);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_GlobalUpdateNull_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_GlobalUpdateNull_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_GlobalUpdateNull_Test_test_info_() {
    *WorkListTest_GlobalUpdateNull_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_dcad);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalUpdateNull".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    160,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                160,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                160,
            ),
            unique_ptr_dcad::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_GlobalUpdateNull_Test>>(TestFactoryImpl::<
                    WorkListTest_GlobalUpdateNull_Test,
                >::internal_new_506bd(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_GlobalUpdateNull_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda {
    pub _empty: u8,
}

impl WorkListTest_GlobalUpdateNull_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, object: *mut SomeObject, out: *mut *mut SomeObject) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_GlobalUpdate_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_GlobalUpdate_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_GlobalUpdate_Test),
    pub delete: unsafe fn(*mut WorkListTest_GlobalUpdate_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_GlobalUpdate_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_GlobalUpdate_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_GlobalUpdate_Test),
    pub Setup: unsafe fn(*mut WorkListTest_GlobalUpdate_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_GlobalUpdate_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_GlobalUpdate_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_GlobalUpdate_Test_vtable {
            destroy: WorkListTest_GlobalUpdate_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_GlobalUpdate_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_GlobalUpdate_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_GlobalUpdate_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local = rt::guard(&raw mut worklist_local);
        let mut objectA: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        objectA = &raw mut objectA as *mut SomeObject;
        let mut objectB: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        objectB = &raw mut objectB as *mut SomeObject;
        let mut objectC: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        objectC = &raw mut objectC as *mut SomeObject;
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, objectA);
        }
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, objectB);
        }
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, objectA);
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local);
        Worklist::<*mut SomeObject, 64>::base_Update_Lambda_Lambda_153_27c15(
            worklist,
            WorkListTest_GlobalUpdate_Test_TestBody_Lambda { objectA, objectC },
        );
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            let mut object = std::ptr::null_mut::<SomeObject>();
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local,
                        &raw mut object,
                    )),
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
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            201,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local.Pop(&object)".as_ptr(),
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
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<SomeObject>(
                    &raw mut gtest_ar,
                    c"object".as_ptr(),
                    c"objectC".as_ptr(),
                    &raw const object,
                    &raw const objectC,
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
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            202,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_7.live(), a_6);
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_GlobalUpdate_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_GlobalUpdate_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_GlobalUpdate_Test_test_info_() {
    *WorkListTest_GlobalUpdate_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0798);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GlobalUpdate".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    175,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                175,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                175,
            ),
            unique_ptr_0798::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_GlobalUpdate_Test>>(TestFactoryImpl::<
                    WorkListTest_GlobalUpdate_Test,
                >::internal_new_6e6f7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_GlobalUpdate_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_GlobalUpdate_Test_TestBody_Lambda {
    pub objectA: *mut SomeObject,
    pub objectC: *mut SomeObject,
}

impl WorkListTest_GlobalUpdate_Test_TestBody_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, object: *mut SomeObject, out: *mut *mut SomeObject) -> bool {
        if object != (*this).objectA {
            *out = (*this).objectC;
            return true;
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_FlushToGlobalPushSegment_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_FlushToGlobalPushSegment_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_FlushToGlobalPushSegment_Test),
    pub delete: unsafe fn(*mut WorkListTest_FlushToGlobalPushSegment_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_FlushToGlobalPushSegment_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_FlushToGlobalPushSegment_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_FlushToGlobalPushSegment_Test),
    pub Setup: unsafe fn(*mut WorkListTest_FlushToGlobalPushSegment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_FlushToGlobalPushSegment_Test_VTABLE: rt::Const<(
    rt::VTable<WorkListTest_FlushToGlobalPushSegment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTest_FlushToGlobalPushSegment_Test_vtable {
        destroy: WorkListTest_FlushToGlobalPushSegment_Test::dtor,
        delete: |p0| unsafe {
            WorkListTest_FlushToGlobalPushSegment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkListTest_FlushToGlobalPushSegment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkListTest_FlushToGlobalPushSegment_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local0 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local0 = rt::guard(&raw mut worklist_local0);
        let mut worklist_local1 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local1 = rt::guard(&raw mut worklist_local1);
        let mut object: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        let mut objectA: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        objectA = &raw mut objectA as *mut SomeObject;
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local0, objectA);
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &1,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                    &raw mut worklist_local1,
                    &raw mut object,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        216,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local1.Pop(&object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_FlushToGlobalPushSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_FlushToGlobalPushSegment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_FlushToGlobalPushSegment_Test_test_info_() {
    *WorkListTest_FlushToGlobalPushSegment_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_304e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"FlushToGlobalPushSegment".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    206,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                206,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                206,
            ),
            unique_ptr_304e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_FlushToGlobalPushSegment_Test>>(
                    TestFactoryImpl::<WorkListTest_FlushToGlobalPushSegment_Test>::internal_new_cf556(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_FlushToGlobalPushSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_FlushToGlobalPopSegment_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_FlushToGlobalPopSegment_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_FlushToGlobalPopSegment_Test),
    pub delete: unsafe fn(*mut WorkListTest_FlushToGlobalPopSegment_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_FlushToGlobalPopSegment_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_FlushToGlobalPopSegment_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_FlushToGlobalPopSegment_Test),
    pub Setup: unsafe fn(*mut WorkListTest_FlushToGlobalPopSegment_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_FlushToGlobalPopSegment_Test_VTABLE: rt::Const<(
    rt::VTable<WorkListTest_FlushToGlobalPopSegment_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTest_FlushToGlobalPopSegment_Test_vtable {
        destroy: WorkListTest_FlushToGlobalPopSegment_Test::dtor,
        delete: |p0| unsafe {
            WorkListTest_FlushToGlobalPopSegment_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkListTest_FlushToGlobalPopSegment_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkListTest_FlushToGlobalPopSegment_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local0 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local0 = rt::guard(&raw mut worklist_local0);
        let mut worklist_local1 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local1 = rt::guard(&raw mut worklist_local1);
        let mut object: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        let mut objectA: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        objectA = &raw mut objectA as *mut SomeObject;
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local0, objectA);
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local0, objectA);
        Worklist_Local::<*mut SomeObject, 64>::Pop(&raw mut worklist_local0, &raw mut object);
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &1,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        230,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                    &raw mut worklist_local1,
                    &raw mut object,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        231,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local1.Pop(&object)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_FlushToGlobalPopSegment_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_FlushToGlobalPopSegment_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_FlushToGlobalPopSegment_Test_test_info_() {
    *WorkListTest_FlushToGlobalPopSegment_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_7c39);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"FlushToGlobalPopSegment".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        219,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    219,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    219,
                ),
                unique_ptr_7c39::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_FlushToGlobalPopSegment_Test>>(
                        TestFactoryImpl::<WorkListTest_FlushToGlobalPopSegment_Test>::internal_new_b8c53(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WorkListTest_FlushToGlobalPopSegment_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_Clear_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_Clear_Test),
    pub delete: unsafe fn(*mut WorkListTest_Clear_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_Clear_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_Clear_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_Clear_Test),
    pub Setup: unsafe fn(*mut WorkListTest_Clear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_Clear_Test_VTABLE: rt::Const<(rt::VTable<WorkListTest_Clear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: WorkListTest_Clear_Test_vtable {
            destroy: WorkListTest_Clear_Test::dtor,
            delete: |p0| unsafe {
                WorkListTest_Clear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
            TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
            TestBody: WorkListTest_Clear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl WorkListTest_Clear_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local = rt::guard(&raw mut worklist_local);
        let mut object = std::ptr::null_mut::<SomeObject>();
        object = &raw mut object as *mut SomeObject;
        Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local, object);
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &1,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        241,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Worklist::<*mut SomeObject, 64>::Clear(worklist);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist)),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        243,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        244,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_Clear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_Clear_Test_test_info_() {
    *WorkListTest_Clear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c528);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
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
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    234,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                234,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                234,
            ),
            unique_ptr_c528::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_Clear_Test>>(TestFactoryImpl::<
                    WorkListTest_Clear_Test,
                >::internal_new_ba130(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_Clear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SingleSegmentSteal_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_SingleSegmentSteal_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_SingleSegmentSteal_Test),
    pub delete: unsafe fn(*mut WorkListTest_SingleSegmentSteal_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_SingleSegmentSteal_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_SingleSegmentSteal_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_SingleSegmentSteal_Test),
    pub Setup: unsafe fn(*mut WorkListTest_SingleSegmentSteal_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_SingleSegmentSteal_Test_VTABLE: rt::Const<(
    rt::VTable<WorkListTest_SingleSegmentSteal_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTest_SingleSegmentSteal_Test_vtable {
        destroy: WorkListTest_SingleSegmentSteal_Test::dtor,
        delete: |p0| unsafe {
            WorkListTest_SingleSegmentSteal_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkListTest_SingleSegmentSteal_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkListTest_SingleSegmentSteal_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local1 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local1 = rt::guard(&raw mut worklist_local1);
        let mut worklist_local2 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local2 = rt::guard(&raw mut worklist_local2);
        let mut dummy = rt::room!(SomeObject);
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local1, &raw mut dummy);
        }
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &1,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        256,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Stealing.
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local2,
                        &raw mut retrieved,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_4, Message);
                        rt::temp!(t_7, basic_string<i8>);
                        rt::temp!(t_6, AssertHelper);
                        Message::ctor(t_4.p());
                        let a_5 = t_4.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_6.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            260,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_7.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local2.Pop(&retrieved)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_7.live()
                            }),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<SomeObject>(
                    &raw mut gtest_ar,
                    c"&dummy".as_ptr(),
                    c"retrieved".as_ptr(),
                    &&raw mut dummy,
                    &raw const retrieved,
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
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            261,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_10.live(), a_9);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local1,
                        &raw mut retrieved,
                    )),
                    expected_result: false,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            262,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local1.Pop(&retrieved)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist)),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        264,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_18.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        265,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_21.live(), a_20);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_SingleSegmentSteal_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_SingleSegmentSteal_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_SingleSegmentSteal_Test_test_info_() {
    *WorkListTest_SingleSegmentSteal_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_2ad5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"SingleSegmentSteal".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    247,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                247,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                247,
            ),
            unique_ptr_2ad5::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<WorkListTest_SingleSegmentSteal_Test>>(TestFactoryImpl::<
                        WorkListTest_SingleSegmentSteal_Test,
                    >::internal_new_b9cf3(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_SingleSegmentSteal_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_MultipleSegmentsStolen_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_MultipleSegmentsStolen_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_MultipleSegmentsStolen_Test),
    pub delete: unsafe fn(*mut WorkListTest_MultipleSegmentsStolen_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_MultipleSegmentsStolen_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_MultipleSegmentsStolen_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_MultipleSegmentsStolen_Test),
    pub Setup: unsafe fn(*mut WorkListTest_MultipleSegmentsStolen_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_MultipleSegmentsStolen_Test_VTABLE: rt::Const<(
    rt::VTable<WorkListTest_MultipleSegmentsStolen_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTest_MultipleSegmentsStolen_Test_vtable {
        destroy: WorkListTest_MultipleSegmentsStolen_Test::dtor,
        delete: |p0| unsafe {
            WorkListTest_MultipleSegmentsStolen_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkListTest_MultipleSegmentsStolen_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkListTest_MultipleSegmentsStolen_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist);
        let _worklist = rt::guard(worklist);
        let mut worklist_local1 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local1 = rt::guard(&raw mut worklist_local1);
        let mut worklist_local2 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local2 = rt::guard(&raw mut worklist_local2);
        let mut worklist_local3 = Worklist_Local::<*mut SomeObject, 64>::new(worklist);
        let _worklist_local3 = rt::guard(&raw mut worklist_local3);
        let mut dummy1 = rt::room!(SomeObject);
        let mut dummy2 = rt::room!(SomeObject);
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local1, &raw mut dummy1);
        }
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local1);
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local1, &raw mut dummy2);
        }
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &2,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        283,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        // Stealing.
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                    &raw mut worklist_local2,
                    &raw mut retrieved,
                )),
                expected_result: true,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_7, basic_string<i8>);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        286,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local2.Pop(&retrieved)".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_7.live()
                        }),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        let expect_bag2 = retrieved;
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                    &raw mut worklist_local3,
                    &raw mut retrieved,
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        288,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_11.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist_local3.Pop(&retrieved)".as_ptr(),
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
        let expect_bag3 = retrieved;
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist.Size()".as_ptr(),
                &0,
                &Worklist::<*mut SomeObject, 64>::Size(worklist),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_14.live(), a_13);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperNE_SomeObject_ptr_SomeObject_ptr(
                &raw mut gtest_ar,
                c"expect_bag2".as_ptr(),
                c"expect_bag3".as_ptr(),
                &raw const expect_bag2,
                &raw const expect_bag3,
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_15, Message);
                    rt::temp!(t_17, AssertHelper);
                    Message::ctor(t_15.p());
                    let a_16 = t_15.live() as *const Message;
                    AssertHelper::ctor(
                        t_17.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        291,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    expect_bag2 == &raw mut dummy1 || expect_bag2 == &raw mut dummy2,
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_21, basic_string<i8>);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        292,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_21.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expect_bag2 == &dummy1 || expect_bag2 == &dummy2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_21.live()
                        }),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    expect_bag3 == &raw mut dummy1 || expect_bag3 == &raw mut dummy2,
                ),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        293,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"expect_bag3 == &dummy1 || expect_bag3 == &dummy2".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        for _ in 1..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local2,
                        &raw mut retrieved,
                    )),
                    expected_result: true,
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
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            295,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_29.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local2.Pop(&retrieved)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_29.live()
                            }),
                        );
                        AssertHelper::op_assign(t_28.live(), a_27);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<SomeObject>(
                    &raw mut gtest_ar,
                    c"expect_bag2".as_ptr(),
                    c"retrieved".as_ptr(),
                    &raw const expect_bag2,
                    &raw const retrieved,
                );
                let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_30, Message);
                        rt::temp!(t_32, AssertHelper);
                        Message::ctor(t_30.p());
                        let a_31 = t_30.live() as *const Message;
                        AssertHelper::ctor(
                            t_32.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            296,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_32.live(), a_31);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local1,
                        &raw mut retrieved,
                    )),
                    expected_result: false,
                };
                let _gtest_are__6 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_33, Message);
                        rt::temp!(t_36, basic_string<i8>);
                        rt::temp!(t_35, AssertHelper);
                        Message::ctor(t_33.p());
                        let a_34 = t_33.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_35.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            297,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_36.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local1.Pop(&retrieved)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_36.live()
                            }),
                        );
                        AssertHelper::op_assign(t_35.live(), a_34);
                    }
                }
            }
        }
        for _ in 1..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local3,
                        &raw mut retrieved,
                    )),
                    expected_result: true,
                };
                let _gtest_are__7 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_37, Message);
                        rt::temp!(t_40, basic_string<i8>);
                        rt::temp!(t_39, AssertHelper);
                        Message::ctor(t_37.p());
                        let a_38 = t_37.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_39.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            300,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_40.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local3.Pop(&retrieved)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_40.live()
                            }),
                        );
                        AssertHelper::op_assign(t_39.live(), a_38);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<SomeObject>(
                    &raw mut gtest_ar,
                    c"expect_bag3".as_ptr(),
                    c"retrieved".as_ptr(),
                    &raw const expect_bag3,
                    &raw const retrieved,
                );
                let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_41, Message);
                        rt::temp!(t_43, AssertHelper);
                        Message::ctor(t_41.p());
                        let a_42 = t_41.live() as *const Message;
                        AssertHelper::ctor(
                            t_43.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            301,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_43.live(), a_42);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local1,
                        &raw mut retrieved,
                    )),
                    expected_result: false,
                };
                let _gtest_are__8 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_44, Message);
                        rt::temp!(t_47, basic_string<i8>);
                        rt::temp!(t_46, AssertHelper);
                        Message::ctor(t_44.p());
                        let a_45 = t_44.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_46.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            302,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_47.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local1.Pop(&retrieved)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_47.live()
                            }),
                        );
                        AssertHelper::op_assign(t_46.live(), a_45);
                    }
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist)),
                expected_result: true,
            };
            let _gtest_are__9 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_48, Message);
                    rt::temp!(t_51, basic_string<i8>);
                    rt::temp!(t_50, AssertHelper);
                    Message::ctor(t_48.p());
                    let a_49 = t_48.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_50.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        304,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_51.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_51.live()
                        }),
                    );
                    AssertHelper::op_assign(t_50.live(), a_49);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_MultipleSegmentsStolen_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_MultipleSegmentsStolen_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_MultipleSegmentsStolen_Test_test_info_() {
    *WorkListTest_MultipleSegmentsStolen_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_f2e5);
            <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"MultipleSegmentsStolen".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        268,
                    );
                    t_2.live()
                },
                GetTestTypeId(),
                SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    268,
                ),
                SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                    268,
                ),
                unique_ptr_f2e5::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_MultipleSegmentsStolen_Test>>(
                        TestFactoryImpl::<WorkListTest_MultipleSegmentsStolen_Test>::internal_new_a4a6b(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl WorkListTest_MultipleSegmentsStolen_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_MergeGlobalPool_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WorkListTest_MergeGlobalPool_Test_vtable {
    pub destroy: unsafe fn(*mut WorkListTest_MergeGlobalPool_Test),
    pub delete: unsafe fn(*mut WorkListTest_MergeGlobalPool_Test),
    pub SetUp: unsafe fn(*mut WorkListTest_MergeGlobalPool_Test),
    pub TearDown: unsafe fn(*mut WorkListTest_MergeGlobalPool_Test),
    pub TestBody: unsafe fn(*mut WorkListTest_MergeGlobalPool_Test),
    pub Setup: unsafe fn(*mut WorkListTest_MergeGlobalPool_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static WorkListTest_MergeGlobalPool_Test_VTABLE: rt::Const<
    (rt::VTable<WorkListTest_MergeGlobalPool_Test_vtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: WorkListTest_MergeGlobalPool_Test_vtable {
        destroy: WorkListTest_MergeGlobalPool_Test::dtor,
        delete: |p0| unsafe {
            WorkListTest_MergeGlobalPool_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: WorkListTest_MergeGlobalPool_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl WorkListTest_MergeGlobalPool_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(worklist1, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist1);
        let _worklist1 = rt::guard(worklist1);
        let mut worklist_local1 = Worklist_Local::<*mut SomeObject, 64>::new(worklist1);
        let _worklist_local1 = rt::guard(&raw mut worklist_local1);
        let mut dummy = rt::room!(SomeObject);
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            Worklist_Local::<*mut SomeObject, 64>::Push(&raw mut worklist_local1, &raw mut dummy);
        }
        // One more push/pop to publish the full segment.
        Worklist_Local::<*mut SomeObject, 64>::Publish(&raw mut worklist_local1);
        // Merging global pool into a new Worklist.
        rt::local!(worklist2, Worklist<*mut SomeObject, 64>);
        Worklist::<*mut SomeObject, 64>::ctor(worklist2);
        let _worklist2 = rt::guard(worklist2);
        let mut worklist_local2 = Worklist_Local::<*mut SomeObject, 64>::new(worklist2);
        let _worklist_local2 = rt::guard(&raw mut worklist_local2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0U".as_ptr(),
                c"worklist2.Size()".as_ptr(),
                &0,
                &Worklist::<*mut SomeObject, 64>::Size(worklist2),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        319,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        Worklist::<*mut SomeObject, 64>::Merge(worklist2, worklist1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1U".as_ptr(),
                c"worklist2.Size()".as_ptr(),
                &1,
                &Worklist::<*mut SomeObject, 64>::Size(worklist2),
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
                        c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                        321,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist2)),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_10, basic_string<i8>);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        322,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_10.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist2.IsEmpty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_10.live()
                        }),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        let mut retrieved: *mut SomeObject = std::ptr::null_mut::<SomeObject>();
        for _ in 0..Worklist::<*mut SomeObject, 64>::base_kMinSegmentSize_e5a2d as usize {
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local2,
                        &raw mut retrieved,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_11, Message);
                        rt::temp!(t_14, basic_string<i8>);
                        rt::temp!(t_13, AssertHelper);
                        Message::ctor(t_11.p());
                        let a_12 = t_11.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_13.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            325,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_14.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local2.Pop(&retrieved)".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_14.live()
                            }),
                        );
                        AssertHelper::op_assign(t_13.live(), a_12);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<SomeObject>(
                    &raw mut gtest_ar,
                    c"&dummy".as_ptr(),
                    c"retrieved".as_ptr(),
                    &&raw mut dummy,
                    &raw const retrieved,
                );
                let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_15, Message);
                        rt::temp!(t_17, AssertHelper);
                        Message::ctor(t_15.p());
                        let a_16 = t_15.live() as *const Message;
                        AssertHelper::ctor(
                            t_17.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            326,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_17.live(), a_16);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(Worklist_Local::<*mut SomeObject, 64>::Pop(
                        &raw mut worklist_local1,
                        &raw mut retrieved,
                    )),
                    expected_result: false,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_18, Message);
                        rt::temp!(t_21, basic_string<i8>);
                        rt::temp!(t_20, AssertHelper);
                        Message::ctor(t_18.p());
                        let a_19 = t_18.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_20.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                                __size_: 51,
                                _of: std::marker::PhantomData,
                            },
                            327,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_21.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"worklist_local1.Pop(&retrieved)".as_ptr(),
                                    c"true".as_ptr(),
                                    c"false".as_ptr(),
                                );
                                t_21.live()
                            }),
                        );
                        AssertHelper::op_assign(t_20.live(), a_19);
                    }
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist1)),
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        329,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_25.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist1.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_25.live()
                        }),
                    );
                    AssertHelper::op_assign(t_24.live(), a_23);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(Worklist::<*mut SomeObject, 64>::IsEmpty(worklist2)),
                expected_result: true,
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
                            __data_: c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"worklist2.IsEmpty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const WorkListTest_MergeGlobalPool_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static WorkListTest_MergeGlobalPool_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_WorkListTest_MergeGlobalPool_Test_test_info_() {
    *WorkListTest_MergeGlobalPool_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5685);
        <basic_string<i8>>::ctor_0(t_1.p(), c"WorkListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MergeGlobalPool".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    307,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                307,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/heap/base/worklist-unittest.cc".as_ptr(),
                307,
            ),
            unique_ptr_5685::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<WorkListTest_MergeGlobalPool_Test>>(TestFactoryImpl::<
                    WorkListTest_MergeGlobalPool_Test,
                >::internal_new_65b13(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl WorkListTest_MergeGlobalPool_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
