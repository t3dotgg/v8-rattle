// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/growing-circular-queue-unittest.cc

use crate::lib::memory::{
    UniquePtrGrowingCircularQueueTestCustomAllocatorTest, UniquePtrGrowingCircularQueueTestEmptyAndEnqueueDequeueTest,
    UniquePtrGrowingCircularQueueTestGrowContiguousAndWrappedTest,
    UniquePtrGrowingCircularQueueTestMoveOnlyElementsAndClearTest,
    UniquePtrGrowingCircularQueueTestWrapAroundWithoutGrowingTest, UniquePtrI32, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::growing_circular_queue::{GrowingCircularQueue, GrowingCircularQueueAllocator, INITIAL_CAPACITY};
use crate::src::common::code_memory_access::{Allocate, Deallocate};
use crate::test_::unittests::copies::src::base::growing_circular_queue::INITIAL_CAPACITY_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_u32, cmp_helper_ne_i32_unique_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, get_test_type_id, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestEmptyAndEnqueueDequeueTest {
    pub base: Test,
}

impl GrowingCircularQueueTestEmptyAndEnqueueDequeueTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(GrowingCircularQueueAllocator<i32>, queue = GrowingCircularQueueAllocator::<i32>::new());
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<i32>::empty(
                        &raw const queue
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        15,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"queue.size()".as_ptr(),
                &0,
                &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        16,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"queue.capacity()".as_ptr(),
                &0,
                &GrowingCircularQueueAllocator::<i32>::capacity(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        17,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, 10);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<i32>::empty(
                        &raw const queue
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        20,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"queue.size()".as_ptr(),
                &1,
                &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        21,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"GrowingCircularQueue<int>::kInitialCapacity".as_ptr(),
                c"queue.capacity()".as_ptr(),
                INITIAL_CAPACITY_STATIC.p(),
                &GrowingCircularQueueAllocator::<i32>::capacity(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"10".as_ptr(),
                c"queue.Dequeue()".as_ptr(),
                &10,
                &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        23,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<i32>::empty(
                        &raw const queue
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        24,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"queue.size()".as_ptr(),
                &0,
                &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        25,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Capacity is retained after draining.
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"GrowingCircularQueue<int>::kInitialCapacity".as_ptr(),
                c"queue.capacity()".as_ptr(),
                INITIAL_CAPACITY_STATIC.p(),
                &GrowingCircularQueueAllocator::<i32>::capacity(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        27,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Enqueuing again reuses the existing buffer without growing.
        GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, 20);
        GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, 30);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"2u".as_ptr(),
                c"queue.size()".as_ptr(),
                &2,
                &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        32,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"GrowingCircularQueue<int>::kInitialCapacity".as_ptr(),
                c"queue.capacity()".as_ptr(),
                INITIAL_CAPACITY_STATIC.p(),
                &GrowingCircularQueueAllocator::<i32>::capacity(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        33,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"20".as_ptr(),
                c"queue.Dequeue()".as_ptr(),
                &20,
                &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        34,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"30".as_ptr(),
                c"queue.Dequeue()".as_ptr(),
                &30,
                &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        35,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<i32>::empty(
                        &raw const queue
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        36,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGrowingCircularQueueTestEmptyAndEnqueueDequeueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"EmptyAndEnqueueDequeue".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                13,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                13,
            ),
            UniquePtrGrowingCircularQueueTestEmptyAndEnqueueDequeueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GrowingCircularQueueTestEmptyAndEnqueueDequeueTest>>(TestFactoryImplVtable::<GrowingCircularQueueTestEmptyAndEnqueueDequeueTest>::new_growing_circular_queue_test_empty_and_enqueue_dequeue_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTestEmptyAndEnqueueDequeueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GROWING_CIRCULAR_QUEUE_TEST_EMPTY_AND_ENQUEUE_DEQUEUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestEmptyAndEnqueueDequeueTestVtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTestEmptyAndEnqueueDequeueTest),
    pub delete: unsafe fn(*mut GrowingCircularQueueTestEmptyAndEnqueueDequeueTest),
    pub set_up: unsafe fn(*mut GrowingCircularQueueTestEmptyAndEnqueueDequeueTest),
    pub tear_down: unsafe fn(*mut GrowingCircularQueueTestEmptyAndEnqueueDequeueTest),
    pub test_body: unsafe fn(*mut GrowingCircularQueueTestEmptyAndEnqueueDequeueTest),
    pub setup: unsafe fn(*mut GrowingCircularQueueTestEmptyAndEnqueueDequeueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GROWING_CIRCULAR_QUEUE_TEST_EMPTY_AND_ENQUEUE_DEQUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTestEmptyAndEnqueueDequeueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTestEmptyAndEnqueueDequeueTestVtable {
        destroy: GrowingCircularQueueTestEmptyAndEnqueueDequeueTest::destroy,
        delete: |p0| unsafe {
            GrowingCircularQueueTestEmptyAndEnqueueDequeueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GrowingCircularQueueTestEmptyAndEnqueueDequeueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestWrapAroundWithoutGrowingTest {
    pub base: Test,
}

impl GrowingCircularQueueTestWrapAroundWithoutGrowingTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(GrowingCircularQueueAllocator<i32>, queue = GrowingCircularQueueAllocator::<i32>::new());
        let cap = INITIAL_CAPACITY;
        // Fill to full capacity and drain repeatedly to exercise wrap-around.
        for round in 0..5i32 {
            for i in 0..cap {
                GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, (round * 100).wrapping_add(i as i32));
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.size()".as_ptr(),
                    &raw const cap,
                    &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            48,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.capacity()".as_ptr(),
                    &raw const cap,
                    &GrowingCircularQueueAllocator::<i32>::capacity(&raw const queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            49,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            // Dequeue two, enqueue two (wrapping tail around the end of the buffer).
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"round * 100 + 0".as_ptr(),
                    c"queue.Dequeue()".as_ptr(),
                    &(round * 100),
                    &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            52,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"round * 100 + 1".as_ptr(),
                    c"queue.Dequeue()".as_ptr(),
                    &(round * 100 + 1),
                    &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            53,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kCap - 2".as_ptr(),
                    c"queue.size()".as_ptr(),
                    &(INITIAL_CAPACITY - 2),
                    &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            54,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, round * 100 + 50);
            GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, round * 100 + 51);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.size()".as_ptr(),
                    &raw const cap,
                    &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            58,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.capacity()".as_ptr(),
                    &raw const cap,
                    &GrowingCircularQueueAllocator::<i32>::capacity(&raw const queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            59,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            for i in 2..cap {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"static_cast<int>(round * 100 + i)".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &(round * 100).wrapping_add(i as i32),
                        &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                62,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"round * 100 + 50".as_ptr(),
                    c"queue.Dequeue()".as_ptr(),
                    &(round * 100 + 50),
                    &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            64,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<i32, i32>(
                    &raw mut gtest_ar,
                    c"round * 100 + 51".as_ptr(),
                    c"queue.Dequeue()".as_ptr(),
                    &(round * 100 + 51),
                    &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            65,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<i32>::empty(
                            &raw const queue
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                __size: 60,
                                _of: std::marker::PhantomData,
                            },
                            66,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"queue.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"kCap".as_ptr(),
                    c"queue.capacity()".as_ptr(),
                    &raw const cap,
                    &GrowingCircularQueueAllocator::<i32>::capacity(&raw const queue),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            67,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static GROWING_CIRCULAR_QUEUE_TEST_WRAP_AROUND_WITHOUT_GROWING_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_growing_circular_queue_test_wrap_around_without_growing_test_test_info() {
    *GROWING_CIRCULAR_QUEUE_TEST_WRAP_AROUND_WITHOUT_GROWING_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGrowingCircularQueueTestWrapAroundWithoutGrowingTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"WrapAroundWithoutGrowing".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                39,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                39,
            ),
            UniquePtrGrowingCircularQueueTestWrapAroundWithoutGrowingTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GrowingCircularQueueTestWrapAroundWithoutGrowingTest>>(TestFactoryImplVtable::<GrowingCircularQueueTestWrapAroundWithoutGrowingTest>::new_growing_circular_queue_test_wrap_around_without_growing_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTestWrapAroundWithoutGrowingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GROWING_CIRCULAR_QUEUE_TEST_WRAP_AROUND_WITHOUT_GROWING_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestWrapAroundWithoutGrowingTestVtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTestWrapAroundWithoutGrowingTest),
    pub delete: unsafe fn(*mut GrowingCircularQueueTestWrapAroundWithoutGrowingTest),
    pub set_up: unsafe fn(*mut GrowingCircularQueueTestWrapAroundWithoutGrowingTest),
    pub tear_down: unsafe fn(*mut GrowingCircularQueueTestWrapAroundWithoutGrowingTest),
    pub test_body: unsafe fn(*mut GrowingCircularQueueTestWrapAroundWithoutGrowingTest),
    pub setup:
        unsafe fn(*mut GrowingCircularQueueTestWrapAroundWithoutGrowingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GROWING_CIRCULAR_QUEUE_TEST_WRAP_AROUND_WITHOUT_GROWING_TEST_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTestWrapAroundWithoutGrowingTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTestWrapAroundWithoutGrowingTestVtable {
        destroy: GrowingCircularQueueTestWrapAroundWithoutGrowingTest::destroy,
        delete: |p0| unsafe {
            GrowingCircularQueueTestWrapAroundWithoutGrowingTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GrowingCircularQueueTestWrapAroundWithoutGrowingTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestGrowContiguousAndWrappedTest {
    pub base: Test,
}

impl GrowingCircularQueueTestGrowContiguousAndWrappedTest {
    pub unsafe fn test_body(this: *mut Self) {
        // 1. Grow when head_ is at buffer_.begin() (contiguous).
        {
            rt::scoped!(GrowingCircularQueueAllocator<i32>, queue = GrowingCircularQueueAllocator::<i32>::new());
            for i in 0..20i32 {
                GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(i + 1)".as_ptr(),
                        c"queue.size()".as_ptr(),
                        &((i + 1) as usize),
                        &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                77,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                cmp_helper_ge_usize_u32(
                    &raw mut gtest_ar,
                    c"queue.capacity()".as_ptr(),
                    c"20u".as_ptr(),
                    &GrowingCircularQueueAllocator::<i32>::capacity(&raw const queue),
                    &20,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            79,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let mut i: i32 = 0;
            while i < 20 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &raw const i,
                        &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                81,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<i32>::empty(
                            &raw const queue
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                __size: 60,
                                _of: std::marker::PhantomData,
                            },
                            83,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"queue.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
        // 2. Grow when head_ > tail_ (wrapped around).
        {
            rt::scoped!(GrowingCircularQueueAllocator<i32>, queue = GrowingCircularQueueAllocator::<i32>::new());
            // Enqueue kCap - 1 elements and dequeue them so head advances to index
            // kCap - 1.
            for _ in 0..INITIAL_CAPACITY as i32 - 1 {
                GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, -1);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"-1".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &-1,
                        &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                95,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<i32>::empty(
                            &raw const queue
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                __size: 60,
                                _of: std::marker::PhantomData,
                            },
                            97,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"queue.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
            // Now enqueue 20 elements; the first growth happens while wrapped around.
            for i in 0..20i32 {
                GrowingCircularQueueAllocator::<i32>::enqueue(&raw mut queue, 100 + i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<usize, usize>(
                        &raw mut gtest_ar,
                        c"static_cast<size_t>(i + 1)".as_ptr(),
                        c"queue.size()".as_ptr(),
                        &((i + 1) as usize),
                        &GrowingCircularQueueAllocator::<i32>::size(&raw const queue),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                102,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            for i in 0..20i32 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"100 + i".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &(100 + i),
                        &GrowingCircularQueueAllocator::<i32>::dequeue(&raw mut queue),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                105,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<i32>::empty(
                            &raw const queue
                        )),
                        expected_result: true
                    }
                );
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, basic_string<i8>);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::NonFatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                __size: 60,
                                _of: std::marker::PhantomData,
                            },
                            107,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"queue.empty()".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                }
            }
        }
    }
}

pub static GROWING_CIRCULAR_QUEUE_TEST_GROW_CONTIGUOUS_AND_WRAPPED_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_growing_circular_queue_test_grow_contiguous_and_wrapped_test_test_info() {
    *GROWING_CIRCULAR_QUEUE_TEST_GROW_CONTIGUOUS_AND_WRAPPED_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGrowingCircularQueueTestGrowContiguousAndWrappedTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GrowContiguousAndWrapped".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrGrowingCircularQueueTestGrowContiguousAndWrappedTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GrowingCircularQueueTestGrowContiguousAndWrappedTest>>(TestFactoryImplVtable::<GrowingCircularQueueTestGrowContiguousAndWrappedTest>::new_growing_circular_queue_test_grow_contiguous_and_wrapped_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTestGrowContiguousAndWrappedTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GROWING_CIRCULAR_QUEUE_TEST_GROW_CONTIGUOUS_AND_WRAPPED_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestGrowContiguousAndWrappedTestVtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTestGrowContiguousAndWrappedTest),
    pub delete: unsafe fn(*mut GrowingCircularQueueTestGrowContiguousAndWrappedTest),
    pub set_up: unsafe fn(*mut GrowingCircularQueueTestGrowContiguousAndWrappedTest),
    pub tear_down: unsafe fn(*mut GrowingCircularQueueTestGrowContiguousAndWrappedTest),
    pub test_body: unsafe fn(*mut GrowingCircularQueueTestGrowContiguousAndWrappedTest),
    pub setup:
        unsafe fn(*mut GrowingCircularQueueTestGrowContiguousAndWrappedTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GROWING_CIRCULAR_QUEUE_TEST_GROW_CONTIGUOUS_AND_WRAPPED_TEST_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTestGrowContiguousAndWrappedTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTestGrowContiguousAndWrappedTestVtable {
        destroy: GrowingCircularQueueTestGrowContiguousAndWrappedTest::destroy,
        delete: |p0| unsafe {
            GrowingCircularQueueTestGrowContiguousAndWrappedTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GrowingCircularQueueTestGrowContiguousAndWrappedTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestMoveOnlyElementsAndClearTest {
    pub base: Test,
}

impl GrowingCircularQueueTestMoveOnlyElementsAndClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::scoped!(
            GrowingCircularQueueAllocator<UniquePtrI32>,
            queue = GrowingCircularQueueAllocator::<UniquePtrI32>::new()
        );
        for i in 0..10i32 {
            GrowingCircularQueueAllocator::<UniquePtrI32>::enqueue(&raw mut queue, make_unique::<i32>(i));
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"10u".as_ptr(),
                c"queue.size()".as_ptr(),
                &10,
                &GrowingCircularQueueAllocator::<UniquePtrI32>::size(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        116,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        rt::scoped!(
            GrowingCircularQueueAllocator<UniquePtrI32>,
            moved_queue = GrowingCircularQueueAllocator::<UniquePtrI32>::new_move(&raw mut queue)
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<UniquePtrI32>::empty(
                        &raw const queue
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        119,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"queue.size()".as_ptr(),
                &0,
                &GrowingCircularQueueAllocator::<UniquePtrI32>::size(&raw const queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        120,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        expect_eq_4!(
            &0,
            &GrowingCircularQueueAllocator::<UniquePtrI32>::capacity(&raw const queue),
            c"queue.capacity()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc"
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"10u".as_ptr(),
                c"moved_queue.size()".as_ptr(),
                &10,
                &GrowingCircularQueueAllocator::<UniquePtrI32>::size(&raw const moved_queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        122,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i: i32 = 0;
        while i < 5 {
            {
                rt::scoped!(
                    UniquePtrI32,
                    val = GrowingCircularQueueAllocator::<UniquePtrI32>::dequeue(&raw mut moved_queue)
                );
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    cmp_helper_ne_i32_unique_ptr(
                        &raw mut gtest_ar,
                        c"nullptr".as_ptr(),
                        c"val".as_ptr(),
                        &std::ptr::null_mut::<rt::c_void>(),
                        &raw const val,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::FatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                126,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                        return;
                    }
                }
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"*val".as_ptr(),
                        &raw const i,
                        val.deref(),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                127,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"5u".as_ptr(),
                c"moved_queue.size()".as_ptr(),
                &5,
                &GrowingCircularQueueAllocator::<UniquePtrI32>::size(&raw const moved_queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        GrowingCircularQueueAllocator::<UniquePtrI32>::clear(&raw mut moved_queue);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<UniquePtrI32>::empty(
                        &raw const moved_queue
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        132,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"moved_queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"moved_queue.size()".as_ptr(),
                &0,
                &GrowingCircularQueueAllocator::<UniquePtrI32>::size(&raw const moved_queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Reusable after Clear().
        GrowingCircularQueueAllocator::<UniquePtrI32>::enqueue(&raw mut moved_queue, make_unique::<i32>(42));
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"moved_queue.size()".as_ptr(),
                &1,
                &GrowingCircularQueueAllocator::<UniquePtrI32>::size(&raw const moved_queue),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"42".as_ptr(),
                c"*moved_queue.Dequeue()".as_ptr(),
                &42,
                rt::scoped(GrowingCircularQueueAllocator::<UniquePtrI32>::dequeue(&raw mut moved_queue)).0.deref(),
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        138,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(GrowingCircularQueueAllocator::<UniquePtrI32>::empty(
                        &raw const moved_queue
                    )),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            __size: 60,
                            _of: std::marker::PhantomData,
                        },
                        139,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"moved_queue.empty()".as_ptr(),
                                c"false".as_ptr(),
                                c"true".as_ptr(),
                            );
                            t_2.live()
                        }),
                    );
                    AssertHelper::assign(t_3.live(), a);
                }
            }
        }
    }
}

pub static GROWING_CIRCULAR_QUEUE_TEST_MOVE_ONLY_ELEMENTS_AND_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_growing_circular_queue_test_move_only_elements_and_clear_test_test_info() {
    *GROWING_CIRCULAR_QUEUE_TEST_MOVE_ONLY_ELEMENTS_AND_CLEAR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGrowingCircularQueueTestMoveOnlyElementsAndClearTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveOnlyElementsAndClear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrGrowingCircularQueueTestMoveOnlyElementsAndClearTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GrowingCircularQueueTestMoveOnlyElementsAndClearTest>>(TestFactoryImplVtable::<GrowingCircularQueueTestMoveOnlyElementsAndClearTest>::new_growing_circular_queue_test_move_only_elements_and_clear_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTestMoveOnlyElementsAndClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const GROWING_CIRCULAR_QUEUE_TEST_MOVE_ONLY_ELEMENTS_AND_CLEAR_TEST_VTABLE.0.0.slots
            as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestMoveOnlyElementsAndClearTestVtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTestMoveOnlyElementsAndClearTest),
    pub delete: unsafe fn(*mut GrowingCircularQueueTestMoveOnlyElementsAndClearTest),
    pub set_up: unsafe fn(*mut GrowingCircularQueueTestMoveOnlyElementsAndClearTest),
    pub tear_down: unsafe fn(*mut GrowingCircularQueueTestMoveOnlyElementsAndClearTest),
    pub test_body: unsafe fn(*mut GrowingCircularQueueTestMoveOnlyElementsAndClearTest),
    pub setup:
        unsafe fn(*mut GrowingCircularQueueTestMoveOnlyElementsAndClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GROWING_CIRCULAR_QUEUE_TEST_MOVE_ONLY_ELEMENTS_AND_CLEAR_TEST_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTestMoveOnlyElementsAndClearTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTestMoveOnlyElementsAndClearTestVtable {
        destroy: GrowingCircularQueueTestMoveOnlyElementsAndClearTest::destroy,
        delete: |p0| unsafe {
            GrowingCircularQueueTestMoveOnlyElementsAndClearTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GrowingCircularQueueTestMoveOnlyElementsAndClearTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountingAllocator {
    pub active_bytes: *mut usize,
}

impl CountingAllocator {
    #[inline]
    pub unsafe fn new(active_bytes: *mut usize) -> Self { Self { active_bytes } }

    #[inline]
    pub unsafe fn allocate(this: *mut Self, n: usize) -> *mut i32 {
        *(*this).active_bytes = (*(*this).active_bytes).wrapping_add(n.wrapping_mul(size_of::<i32>()));
        allocator::<i32>::allocate(&mut rt::zeroed!(allocator<i32>), n)
    }

    #[inline]
    pub unsafe fn deallocate(this: *mut Self, p: *mut i32, n: usize) {
        *(*this).active_bytes = (*(*this).active_bytes).wrapping_sub(n.wrapping_mul(size_of::<i32>()));
        allocator::<i32>::deallocate(&mut rt::zeroed!(allocator<i32>), p, n);
    }
}

impl Allocate<i32> for CountingAllocator {
    #[inline(always)]
    unsafe fn allocate(this: *mut Self, n: usize) -> *mut i32 { CountingAllocator::allocate(this, n) }
}

impl Deallocate<i32> for CountingAllocator {
    #[inline(always)]
    unsafe fn deallocate(this: *mut Self, p: *mut i32, n: usize) { CountingAllocator::deallocate(this, p, n) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestCustomAllocatorTest {
    pub base: Test,
}

impl GrowingCircularQueueTestCustomAllocatorTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut active_bytes: usize = 0;
        {
            rt::scoped!(GrowingCircularQueue<i32, CountingAllocator>, queue = GrowingCircularQueue::<i32, CountingAllocator>::new(CountingAllocator::new(&raw mut active_bytes)));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<u32, usize>(
                    &raw mut gtest_ar,
                    c"0u".as_ptr(),
                    c"active_bytes".as_ptr(),
                    &0,
                    &raw const active_bytes,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            173,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            for i in 0..10i32 {
                GrowingCircularQueue::<i32, CountingAllocator>::enqueue(&raw mut queue, i);
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"queue.capacity() * sizeof(int)".as_ptr(),
                    c"active_bytes".as_ptr(),
                    &GrowingCircularQueue::<i32, CountingAllocator>::capacity(&raw const queue)
                        .wrapping_mul(size_of::<i32>()),
                    &raw const active_bytes,
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t, Message);
                        rt::temp!(t_2, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct(
                            t_2.p(),
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                            178,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            let mut i: i32 = 0;
            while i < 10 {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<i32, i32>(
                        &raw mut gtest_ar,
                        c"i".as_ptr(),
                        c"queue.Dequeue()".as_ptr(),
                        &raw const i,
                        &GrowingCircularQueue::<i32, CountingAllocator>::dequeue(&raw mut queue),
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t, Message);
                            rt::temp!(t_2, AssertHelper);
                            Message::construct(t.p());
                            let a = t.live() as *const Message;
                            AssertHelper::construct(
                                t_2.p(),
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                                181,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                i = i.wrapping_add(1);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<u32, usize>(
                &raw mut gtest_ar,
                c"0u".as_ptr(),
                c"active_bytes".as_ptr(),
                &0,
                &raw const active_bytes,
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct(
                        t_2.p(),
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                        184,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static GROWING_CIRCULAR_QUEUE_TEST_CUSTOM_ALLOCATOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_growing_circular_queue_test_custom_allocator_test_test_info() {
    *GROWING_CIRCULAR_QUEUE_TEST_CUSTOM_ALLOCATOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrGrowingCircularQueueTestCustomAllocatorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"GrowingCircularQueueTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"CustomAllocator".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                168,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/growing-circular-queue-unittest.cc".as_ptr(),
                168,
            ),
            UniquePtrGrowingCircularQueueTestCustomAllocatorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<GrowingCircularQueueTestCustomAllocatorTest>>(TestFactoryImplVtable::<GrowingCircularQueueTestCustomAllocatorTest>::new_growing_circular_queue_test_custom_allocator_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl GrowingCircularQueueTestCustomAllocatorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const GROWING_CIRCULAR_QUEUE_TEST_CUSTOM_ALLOCATOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestCustomAllocatorTestVtable {
    pub destroy: unsafe fn(*mut GrowingCircularQueueTestCustomAllocatorTest),
    pub delete: unsafe fn(*mut GrowingCircularQueueTestCustomAllocatorTest),
    pub set_up: unsafe fn(*mut GrowingCircularQueueTestCustomAllocatorTest),
    pub tear_down: unsafe fn(*mut GrowingCircularQueueTestCustomAllocatorTest),
    pub test_body: unsafe fn(*mut GrowingCircularQueueTestCustomAllocatorTest),
    pub setup: unsafe fn(*mut GrowingCircularQueueTestCustomAllocatorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static GROWING_CIRCULAR_QUEUE_TEST_CUSTOM_ALLOCATOR_TEST_VTABLE: rt::Const<(
    rt::VTable<GrowingCircularQueueTestCustomAllocatorTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: GrowingCircularQueueTestCustomAllocatorTestVtable {
        destroy: GrowingCircularQueueTestCustomAllocatorTest::destroy,
        delete: |p0| unsafe {
            GrowingCircularQueueTestCustomAllocatorTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: GrowingCircularQueueTestCustomAllocatorTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
