// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/growing-circular-queue-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_0372, unique_ptr_0a8e, unique_ptr_b3b3, unique_ptr_cfb6, unique_ptr_fb4c,
    unique_ptr_i32,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::growing_circular_queue::{
    base_GrowingCircularQueue_213cd, base_GrowingCircularQueue_a8fd5, kInitialCapacity,
};
use crate::test_::unittests::copies::src::base::growing_circular_queue::GrowingCircularQueue_i32_kInitialCapacity_;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    CmpHelperGE_usize_u32, CmpHelperNE_mutrtcvoid_unique_ptr_i32,
};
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test_vtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test),
    pub delete: unsafe fn(*mut GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test),
    pub SetUp: unsafe fn(*mut GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test),
    pub TearDown: unsafe fn(*mut GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test),
    pub TestBody: unsafe fn(*mut GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test),
    pub Setup:
        unsafe fn(*mut GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test_vtable {
        destroy: GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test::dtor,
        delete: |p0| unsafe {
            GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut queue = base_GrowingCircularQueue_213cd::<i32>::new();
        let _queue = rt::guard(&raw mut queue);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(base_GrowingCircularQueue_213cd::<i32>::empty(
                    &raw const queue,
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
                            __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        15,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_4.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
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
                c"queue.size()".as_ptr(),
                &0,
                &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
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
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        16,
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
                c"0u".as_ptr(),
                c"queue.capacity()".as_ptr(),
                &0,
                &base_GrowingCircularQueue_213cd::<i32>::capacity(&raw const queue),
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
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        base_GrowingCircularQueue_213cd::<i32>::Enqueue(&raw mut queue, 10);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(base_GrowingCircularQueue_213cd::<i32>::empty(
                    &raw const queue,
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
                            __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        20,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_14.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"queue.size()".as_ptr(),
                &1,
                &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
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
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_17.live(), a_16);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"GrowingCircularQueue<int>::kInitialCapacity".as_ptr(),
                c"queue.capacity()".as_ptr(),
                GrowingCircularQueue_i32_kInitialCapacity_.p(),
                &base_GrowingCircularQueue_213cd::<i32>::capacity(&raw const queue),
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_18, Message);
                    rt::temp!(t_20, AssertHelper);
                    Message::ctor(t_18.p());
                    let a_19 = t_18.live() as *const Message;
                    AssertHelper::ctor(
                        t_20.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_20.live(), a_19);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"10".as_ptr(),
                c"queue.Dequeue()".as_ptr(),
                &10,
                &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_21, Message);
                    rt::temp!(t_23, AssertHelper);
                    Message::ctor(t_21.p());
                    let a_22 = t_21.live() as *const Message;
                    AssertHelper::ctor(
                        t_23.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_23.live(), a_22);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(base_GrowingCircularQueue_213cd::<i32>::empty(
                    &raw const queue,
                )),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        24,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_27.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"queue.size()".as_ptr(),
                &0,
                &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_28, Message);
                    rt::temp!(t_30, AssertHelper);
                    Message::ctor(t_28.p());
                    let a_29 = t_28.live() as *const Message;
                    AssertHelper::ctor(
                        t_30.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_30.live(), a_29);
                }
            }
        }
        // Capacity is retained after draining.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"GrowingCircularQueue<int>::kInitialCapacity".as_ptr(),
                c"queue.capacity()".as_ptr(),
                GrowingCircularQueue_i32_kInitialCapacity_.p(),
                &base_GrowingCircularQueue_213cd::<i32>::capacity(&raw const queue),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_31, Message);
                    rt::temp!(t_33, AssertHelper);
                    Message::ctor(t_31.p());
                    let a_32 = t_31.live() as *const Message;
                    AssertHelper::ctor(
                        t_33.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_33.live(), a_32);
                }
            }
        }
        // Enqueuing again reuses the existing buffer without growing.
        base_GrowingCircularQueue_213cd::<i32>::Enqueue(&raw mut queue, 20);
        base_GrowingCircularQueue_213cd::<i32>::Enqueue(&raw mut queue, 30);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"queue.size()".as_ptr(),
                &2,
                &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_34, Message);
                    rt::temp!(t_36, AssertHelper);
                    Message::ctor(t_34.p());
                    let a_35 = t_34.live() as *const Message;
                    AssertHelper::ctor(
                        t_36.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_36.live(), a_35);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_usize_usize(
                &raw mut gtest_ar,
                c"GrowingCircularQueue<int>::kInitialCapacity".as_ptr(),
                c"queue.capacity()".as_ptr(),
                GrowingCircularQueue_i32_kInitialCapacity_.p(),
                &base_GrowingCircularQueue_213cd::<i32>::capacity(&raw const queue),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_37, Message);
                    rt::temp!(t_39, AssertHelper);
                    Message::ctor(t_37.p());
                    let a_38 = t_37.live() as *const Message;
                    AssertHelper::ctor(
                        t_39.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_39.live(), a_38);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"20".as_ptr(),
                c"queue.Dequeue()".as_ptr(),
                &20,
                &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_40, Message);
                    rt::temp!(t_42, AssertHelper);
                    Message::ctor(t_40.p());
                    let a_41 = t_40.live() as *const Message;
                    AssertHelper::ctor(
                        t_42.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_42.live(), a_41);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"30".as_ptr(),
                c"queue.Dequeue()".as_ptr(),
                &30,
                &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_43, Message);
                    rt::temp!(t_45, AssertHelper);
                    Message::ctor(t_43.p());
                    let a_44 = t_43.live() as *const Message;
                    AssertHelper::ctor(
                        t_45.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_45.live(), a_44);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(base_GrowingCircularQueue_213cd::<i32>::empty(
                    &raw const queue,
                )),
                expected_result: true,
            };
            let _gtest_are__4 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_49, basic_string<i8>);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_49.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_49.live()
                        }),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
    }
}

pub static GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test_test_info_() {
    *GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_cfb6);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"EmptyAndEnqueueDequeue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                13,
            ),
            unique_ptr_cfb6::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test>>(
                    TestFactoryImpl::<GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test>::internal_new_98bd2(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTest_EmptyAndEnqueueDequeue_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test_vtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test),
    pub delete: unsafe fn(*mut GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test),
    pub SetUp: unsafe fn(*mut GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test),
    pub TearDown: unsafe fn(*mut GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test),
    pub TestBody: unsafe fn(*mut GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test),
    pub Setup: unsafe fn(
        *mut GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test_vtable {
        destroy: GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test::dtor,
        delete: |p0| unsafe {
            GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut queue = base_GrowingCircularQueue_213cd::<i32>::new();
        let _queue = rt::guard(&raw mut queue);
        let kCap = kInitialCapacity;
        // Fill to full capacity and drain repeatedly to exercise wrap-around.
        for round in 0..5i32 {
            for i in 0..kCap {
                base_GrowingCircularQueue_213cd::<i32>::Enqueue(
                    &raw mut queue,
                    round.wrapping_mul(100).wrapping_add(i as i32),
                );
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.size()".as_ptr(),
                    &raw const kCap,
                    &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            48,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.capacity()".as_ptr(),
                    &raw const kCap,
                    &base_GrowingCircularQueue_213cd::<i32>::capacity(&raw const queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            49,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            // Dequeue two, enqueue two (wrapping tail around the end of the buffer).
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"round * 100 + 0".as_ptr(),
                    c"queue.Dequeue()".as_ptr(),
                    &round.wrapping_mul(100),
                    &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_9.live(), a_8);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"round * 100 + 1".as_ptr(),
                    c"queue.Dequeue()".as_ptr(),
                    &round.wrapping_mul(100).wrapping_add(1),
                    &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kCap - 2".as_ptr(),
                    c"queue.size()".as_ptr(),
                    &(kInitialCapacity - 2),
                    &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            54,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_15.live(), a_14);
                    }
                }
            }
            base_GrowingCircularQueue_213cd::<i32>::Enqueue(&raw mut queue, round.wrapping_mul(100).wrapping_add(50));
            base_GrowingCircularQueue_213cd::<i32>::Enqueue(&raw mut queue, round.wrapping_mul(100).wrapping_add(51));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.size()".as_ptr(),
                    &raw const kCap,
                    &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            58,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_18.live(), a_17);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.capacity()".as_ptr(),
                    &raw const kCap,
                    &base_GrowingCircularQueue_213cd::<i32>::capacity(&raw const queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            59,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_21.live(), a_20);
                    }
                }
            }
            for i in 2..kCap {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"static_cast<int>(round * 100 + i)".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &round.wrapping_mul(100).wrapping_add(i as i32),
                        &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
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
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                62,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_24.live(), a_23);
                        }
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"round * 100 + 50".as_ptr(),
                    c"queue.Dequeue()".as_ptr(),
                    &round.wrapping_mul(100).wrapping_add(50),
                    &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            64,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_27.live(), a_26);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_i32_i32(
                    &raw mut gtest_ar,
                    c"round * 100 + 51".as_ptr(),
                    c"queue.Dequeue()".as_ptr(),
                    &round.wrapping_mul(100).wrapping_add(51),
                    &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_30.live(), a_29);
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(base_GrowingCircularQueue_213cd::<i32>::empty(
                        &raw const queue,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                __size_: 60,
                                _of: std::marker::PhantomData,
                            },
                            66,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_34.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"queue.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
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
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.capacity()".as_ptr(),
                    &raw const kCap,
                    &base_GrowingCircularQueue_213cd::<i32>::capacity(&raw const queue),
                );
                let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_35, Message);
                        rt::temp!(t_37, AssertHelper);
                        Message::ctor(t_35.p());
                        let a_36 = t_35.live() as *const Message;
                        AssertHelper::ctor(
                            t_37.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            67,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_37.live(), a_36);
                    }
                }
            }
        }
    }
}

pub static GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test_test_info_() {
    *GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0372);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"WrapAroundWithoutGrowing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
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
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                39,
            ),
            unique_ptr_0372::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test>>(
                    TestFactoryImpl::<GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test>::internal_new_2d7fd(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTest_WrapAroundWithoutGrowing_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_GrowContiguousAndWrapped_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_GrowContiguousAndWrapped_Test_vtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTest_GrowContiguousAndWrapped_Test),
    pub delete: unsafe fn(*mut GrowingCircularQueueTest_GrowContiguousAndWrapped_Test),
    pub SetUp: unsafe fn(*mut GrowingCircularQueueTest_GrowContiguousAndWrapped_Test),
    pub TearDown: unsafe fn(*mut GrowingCircularQueueTest_GrowContiguousAndWrapped_Test),
    pub TestBody: unsafe fn(*mut GrowingCircularQueueTest_GrowContiguousAndWrapped_Test),
    pub Setup: unsafe fn(
        *mut GrowingCircularQueueTest_GrowContiguousAndWrapped_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GrowingCircularQueueTest_GrowContiguousAndWrapped_Test_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTest_GrowContiguousAndWrapped_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTest_GrowContiguousAndWrapped_Test_vtable {
        destroy: GrowingCircularQueueTest_GrowContiguousAndWrapped_Test::dtor,
        delete: |p0| unsafe {
            GrowingCircularQueueTest_GrowContiguousAndWrapped_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GrowingCircularQueueTest_GrowContiguousAndWrapped_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GrowingCircularQueueTest_GrowContiguousAndWrapped_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GrowingCircularQueueTest_GrowContiguousAndWrapped_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        // 1. Grow when head_ is at buffer_.begin() (contiguous).
        {
            let mut queue = base_GrowingCircularQueue_213cd::<i32>::new();
            let _queue = rt::guard(&raw mut queue);
            for i in 0..20i32 {
                base_GrowingCircularQueue_213cd::<i32>::Enqueue(&raw mut queue, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(i + 1)".as_ptr(),
                        c"queue.size()".as_ptr(),
                        &(i.wrapping_add(1) as usize),
                        &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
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
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                77,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                CmpHelperGE_usize_u32(
                    &raw mut gtest_ar,
                    c"queue.capacity()".as_ptr(),
                    c"20u".as_ptr(),
                    &base_GrowingCircularQueue_213cd::<i32>::capacity(&raw const queue),
                    &20,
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            79,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            let mut i: i32 = 0;
            while i < 20 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &raw const i,
                        &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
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
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                81,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(base_GrowingCircularQueue_213cd::<i32>::empty(
                        &raw const queue,
                    )),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                __size_: 60,
                                _of: std::marker::PhantomData,
                            },
                            83,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_13.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"queue.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_13.live()
                            }),
                        );
                        AssertHelper::op_assign(t_12.live(), a_11);
                    }
                }
            }
        }
        // 2. Grow when head_ > tail_ (wrapped around).
        {
            let mut queue = base_GrowingCircularQueue_213cd::<i32>::new();
            let _queue_2 = rt::guard(&raw mut queue);
            // Enqueue kCap - 1 elements and dequeue them so head_ advances to index
            // kCap - 1.
            for _ in 0..kInitialCapacity as i32 - 1 {
                base_GrowingCircularQueue_213cd::<i32>::Enqueue(&raw mut queue, -1);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"-1".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &-1,
                        &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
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
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                95,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_16.live(), a_15);
                        }
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(base_GrowingCircularQueue_213cd::<i32>::empty(
                        &raw const queue,
                    )),
                    expected_result: true,
                };
                let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                                __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                __size_: 60,
                                _of: std::marker::PhantomData,
                            },
                            97,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_20.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"queue.empty()".as_ptr(),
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
            // Now enqueue 20 elements; the first growth happens while wrapped around.
            for i in 0..20i32 {
                base_GrowingCircularQueue_213cd::<i32>::Enqueue(&raw mut queue, 100i32.wrapping_add(i));
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_usize_usize(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(i + 1)".as_ptr(),
                        c"queue.size()".as_ptr(),
                        &(i.wrapping_add(1) as usize),
                        &base_GrowingCircularQueue_213cd::<i32>::size(&raw const queue),
                    );
                    let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_21, Message);
                            rt::temp!(t_23, AssertHelper);
                            Message::ctor(t_21.p());
                            let a_22 = t_21.live() as *const Message;
                            AssertHelper::ctor(
                                t_23.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                102,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_23.live(), a_22);
                        }
                    }
                }
            }
            for i in 0..20i32 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"100 + i".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &100i32.wrapping_add(i),
                        &base_GrowingCircularQueue_213cd::<i32>::base_Dequeue_9171a(&raw mut queue),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_24, Message);
                            rt::temp!(t_26, AssertHelper);
                            Message::ctor(t_24.p());
                            let a_25 = t_24.live() as *const Message;
                            AssertHelper::ctor(
                                t_26.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                105,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_26.live(), a_25);
                        }
                    }
                }
            }
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(base_GrowingCircularQueue_213cd::<i32>::empty(
                        &raw const queue,
                    )),
                    expected_result: true,
                };
                let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_27, Message);
                        rt::temp!(t_30, basic_string<i8>);
                        rt::temp!(t_29, AssertHelper);
                        Message::ctor(t_27.p());
                        let a_28 = t_27.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_29.p(),
                            TestPartResult::kNonFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                __size_: 60,
                                _of: std::marker::PhantomData,
                            },
                            107,
                            <basic_string<i8>>::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_30.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"queue.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_30.live()
                            }),
                        );
                        AssertHelper::op_assign(t_29.live(), a_28);
                    }
                }
            }
        }
    }
}

pub static GrowingCircularQueueTest_GrowContiguousAndWrapped_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GrowingCircularQueueTest_GrowContiguousAndWrapped_Test_test_info_() {
    *GrowingCircularQueueTest_GrowContiguousAndWrapped_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_fb4c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"GrowContiguousAndWrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                71,
            ),
            unique_ptr_fb4c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GrowingCircularQueueTest_GrowContiguousAndWrapped_Test>>(
                    TestFactoryImpl::<GrowingCircularQueueTest_GrowContiguousAndWrapped_Test>::internal_new_030d1(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTest_GrowContiguousAndWrapped_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test_vtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test),
    pub delete: unsafe fn(*mut GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test),
    pub SetUp: unsafe fn(*mut GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test),
    pub TearDown: unsafe fn(*mut GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test),
    pub TestBody: unsafe fn(*mut GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test),
    pub Setup: unsafe fn(
        *mut GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test,
    ) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test_vtable {
        destroy: GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test::dtor,
        delete: |p0| unsafe {
            GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut queue = base_GrowingCircularQueue_213cd::<unique_ptr_i32>::new();
        let _queue = rt::guard(&raw mut queue);
        for i in 0..10i32 {
            base_GrowingCircularQueue_213cd::<unique_ptr_i32>::Enqueue_unique_ptr_i32(
                &raw mut queue,
                make_unique_T_712::<i32>(i),
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"10u".as_ptr(),
                c"queue.size()".as_ptr(),
                &10,
                &base_GrowingCircularQueue_213cd::<unique_ptr_i32>::size(&raw const queue),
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
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        let mut moved_queue =
            base_GrowingCircularQueue_213cd::<unique_ptr_i32>::new_GrowingCircularQueue_unique_ptr_i32_ref(
                &raw mut queue,
            );
        let _moved_queue = rt::guard(&raw mut moved_queue);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    base_GrowingCircularQueue_213cd::<unique_ptr_i32>::empty(&raw const queue),
                ),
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
                            __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_7.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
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
                c"0u".as_ptr(),
                c"queue.size()".as_ptr(),
                &0,
                &base_GrowingCircularQueue_213cd::<unique_ptr_i32>::size(&raw const queue),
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
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_10.live(), a_9);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"queue.capacity()".as_ptr(),
                &0,
                &base_GrowingCircularQueue_213cd::<unique_ptr_i32>::capacity(&raw const queue),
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
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_13.live(), a_12);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"10u".as_ptr(),
                c"moved_queue.size()".as_ptr(),
                &10,
                &base_GrowingCircularQueue_213cd::<unique_ptr_i32>::size(&raw const moved_queue),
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
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_16.live(), a_15);
                }
            }
        }
        let mut i: i32 = 0;
        while i < 5 {
            {
                let mut val =
                    base_GrowingCircularQueue_213cd::<unique_ptr_i32>::base_Dequeue_5139a(&raw mut moved_queue);
                let _val = rt::guard(&raw mut val);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    CmpHelperNE_mutrtcvoid_unique_ptr_i32(
                        &raw mut gtest_ar,
                        c"nullptr".as_ptr(),
                        c"val".as_ptr(),
                        &std::ptr::null_mut::<rt::c_void>(),
                        &raw const val,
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
                                TestPartResult::kFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                126,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_19.live(), a_18);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"*val".as_ptr(),
                        &raw const i,
                        val.op_deref(),
                    );
                    let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_20, Message);
                            rt::temp!(t_22, AssertHelper);
                            Message::ctor(t_20.p());
                            let a_21 = t_20.live() as *const Message;
                            AssertHelper::ctor(
                                t_22.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                127,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_22.live(), a_21);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"moved_queue.size()".as_ptr(),
                &5,
                &base_GrowingCircularQueue_213cd::<unique_ptr_i32>::size(&raw const moved_queue),
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        base_GrowingCircularQueue_213cd::<unique_ptr_i32>::Clear(&raw mut moved_queue);
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    base_GrowingCircularQueue_213cd::<unique_ptr_i32>::empty(&raw const moved_queue),
                ),
                expected_result: true,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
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
                            __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"moved_queue.empty()".as_ptr(),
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
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"moved_queue.size()".as_ptr(),
                &0,
                &base_GrowingCircularQueue_213cd::<unique_ptr_i32>::size(&raw const moved_queue),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        // Reusable after Clear().
        base_GrowingCircularQueue_213cd::<unique_ptr_i32>::Enqueue_unique_ptr_i32(
            &raw mut moved_queue,
            make_unique_T_712::<i32>(42),
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"moved_queue.size()".as_ptr(),
                &1,
                &base_GrowingCircularQueue_213cd::<unique_ptr_i32>::size(&raw const moved_queue),
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"*moved_queue.Dequeue()".as_ptr(),
                &42,
                rt::scoped(base_GrowingCircularQueue_213cd::<unique_ptr_i32>::base_Dequeue_5139a(&raw mut moved_queue))
                    .0
                    .op_deref(),
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(
                    base_GrowingCircularQueue_213cd::<unique_ptr_i32>::empty(&raw const moved_queue),
                ),
                expected_result: true,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_42, basic_string<i8>);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size_: 60,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_42.p(),
                                &raw const gtest_are_.assertion_result,
                                c"moved_queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_42.live()
                        }),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
    }
}

pub static GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test_test_info_: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test_test_info_() {
    *GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_b3b3);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveOnlyElementsAndClear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                111,
            ),
            unique_ptr_b3b3::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test>>(
                    TestFactoryImpl::<GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test>::internal_new_8103c(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTest_MoveOnlyElementsAndClear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountingAllocator_i32 {
    pub active_bytes_: *mut usize,
}

impl CountingAllocator_i32 {
    #[inline]
    pub unsafe fn new(active_bytes: *mut usize) -> Self { Self { active_bytes_: active_bytes } }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut i32 {
        *(*this).active_bytes_ = (*(*this).active_bytes_).wrapping_add(n.wrapping_mul(size_of::<i32>()));
        allocator::<i32>::__Cr_allocate_usize_4c8a3(&mut rt::zeroed!(allocator<i32>), n)
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut i32, n: usize) {
        *(*this).active_bytes_ = (*(*this).active_bytes_).wrapping_sub(n.wrapping_mul(size_of::<i32>()));
        allocator::<i32>::__Cr_deallocate_T_usize_9d1a1(&mut rt::zeroed!(allocator<i32>), p, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_CustomAllocator_Test {
    pub base: Test,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTest_CustomAllocator_Test_vtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTest_CustomAllocator_Test),
    pub delete: unsafe fn(*mut GrowingCircularQueueTest_CustomAllocator_Test),
    pub SetUp: unsafe fn(*mut GrowingCircularQueueTest_CustomAllocator_Test),
    pub TearDown: unsafe fn(*mut GrowingCircularQueueTest_CustomAllocator_Test),
    pub TestBody: unsafe fn(*mut GrowingCircularQueueTest_CustomAllocator_Test),
    pub Setup: unsafe fn(*mut GrowingCircularQueueTest_CustomAllocator_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static GrowingCircularQueueTest_CustomAllocator_Test_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTest_CustomAllocator_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTest_CustomAllocator_Test_vtable {
        destroy: GrowingCircularQueueTest_CustomAllocator_Test::dtor,
        delete: |p0| unsafe {
            GrowingCircularQueueTest_CustomAllocator_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: GrowingCircularQueueTest_CustomAllocator_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl GrowingCircularQueueTest_CustomAllocator_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr =
            &raw const GrowingCircularQueueTest_CustomAllocator_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        let mut active_bytes: usize = 0;
        {
            let mut queue = base_GrowingCircularQueue_a8fd5::<i32, CountingAllocator_i32>::new(
                CountingAllocator_i32::new(&raw mut active_bytes),
            );
            let _queue = rt::guard(&raw mut queue);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_u32_usize(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"active_bytes".as_ptr(),
                    &0,
                    &raw const active_bytes,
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            173,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                }
            }
            for i in 0..10i32 {
                base_GrowingCircularQueue_a8fd5::<i32, CountingAllocator_i32>::Enqueue(&raw mut queue, i);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::Compare_usize_usize(
                    &raw mut gtest_ar,
                    c"queue.capacity() * sizeof(int)".as_ptr(),
                    c"active_bytes".as_ptr(),
                    &base_GrowingCircularQueue_a8fd5::<i32, CountingAllocator_i32>::capacity(&raw const queue)
                        .wrapping_mul(size_of::<i32>()),
                    &raw const active_bytes,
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
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_6.live(), a_5);
                    }
                }
            }
            let mut i: i32 = 0;
            while i < 10 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::Compare_i32_i32(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &raw const i,
                        &base_GrowingCircularQueue_a8fd5::<i32, CountingAllocator_i32>::Dequeue(&raw mut queue),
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
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                181,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_9.live(), a_8);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_u32_usize(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"active_bytes".as_ptr(),
                &0,
                &raw const active_bytes,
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
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
    }
}

pub static GrowingCircularQueueTest_CustomAllocator_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_GrowingCircularQueueTest_CustomAllocator_Test_test_info_() {
    *GrowingCircularQueueTest_CustomAllocator_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_0a8e);
        <basic_string<i8>>::ctor_0(t_1.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"CustomAllocator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    168,
                );
                t_2.live()
            },
            GetTestTypeId(),
            SuiteApiResolver::<Test>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<Test>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                168,
            ),
            unique_ptr_0a8e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<GrowingCircularQueueTest_CustomAllocator_Test>>(
                    TestFactoryImpl::<GrowingCircularQueueTest_CustomAllocator_Test>::internal_new_b44ec(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTest_CustomAllocator_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }
}
