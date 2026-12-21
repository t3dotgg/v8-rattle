// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/growing-circular-queue-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrGrowingCircularQueueTestCustomAllocatorTest, UniquePtrGrowingCircularQueueTestEmptyAndEnqueueDequeueTest,
    UniquePtrGrowingCircularQueueTestGrowContiguousAndWrappedTest,
    UniquePtrGrowingCircularQueueTestMoveOnlyElementsAndClearTest,
    UniquePtrGrowingCircularQueueTestWrapAroundWithoutGrowingTest, allocator, default_delete, make_unique, unique_ptr,
};
use crate::lib::string::string;
use crate::src::base::growing_circular_queue::{GrowingCircularQueue, GrowingCircularQueueAllocator, INITIAL_CAPACITY};
use crate::test_::unittests::copies::src::base::growing_circular_queue::INITIAL_CAPACITY_STATIC;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::{
    cmp_helper_ge_usize_u32, cmp_helper_ne_i32_unique_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestEmptyAndEnqueueDequeueTest {
    pub base: Test,
}

rt::derives!(GrowingCircularQueueTestEmptyAndEnqueueDequeueTest, base: Test);

impl GrowingCircularQueueTestEmptyAndEnqueueDequeueTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(GrowingCircularQueueAllocator<i32>, queue = GrowingCircularQueueAllocator::<i32>::new());
        expect_true!(
            queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"queue.empty()",
            15
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut queue.size()),
            u32,
            usize,
            c"0u",
            c"queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            16
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut queue.capacity()),
            u32,
            usize,
            c"0u",
            c"queue.capacity()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            17
        );
        queue.enqueue(10);
        expect_false!(
            queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"queue.empty()",
            20
        );
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut queue.size()),
            u32,
            usize,
            c"1u",
            c"queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            21
        );
        expect_eq!(
            INITIAL_CAPACITY_STATIC.p(),
            Ptr::to(&mut queue.capacity()),
            usize,
            usize,
            c"GrowingCircularQueue<int>::kInitialCapacity",
            c"queue.capacity()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            22
        );
        expect_eq!(
            Ptr::to(&mut 10),
            Ptr::to(&mut queue.dequeue()),
            i32,
            i32,
            c"10",
            c"queue.Dequeue()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            23
        );
        expect_true!(
            queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"queue.empty()",
            24
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut queue.size()),
            u32,
            usize,
            c"0u",
            c"queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            25
        );
        // Capacity is retained after draining.
        expect_eq!(
            INITIAL_CAPACITY_STATIC.p(),
            Ptr::to(&mut queue.capacity()),
            usize,
            usize,
            c"GrowingCircularQueue<int>::kInitialCapacity",
            c"queue.capacity()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            27
        );
        // Enqueuing again reuses the existing buffer without growing.
        queue.enqueue(20);
        queue.enqueue(30);
        expect_eq!(
            Ptr::to(&mut 2),
            Ptr::to(&mut queue.size()),
            u32,
            usize,
            c"2u",
            c"queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            32
        );
        expect_eq!(
            INITIAL_CAPACITY_STATIC.p(),
            Ptr::to(&mut queue.capacity()),
            usize,
            usize,
            c"GrowingCircularQueue<int>::kInitialCapacity",
            c"queue.capacity()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            33
        );
        expect_eq!(
            Ptr::to(&mut 20),
            Ptr::to(&mut queue.dequeue()),
            i32,
            i32,
            c"20",
            c"queue.Dequeue()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            34
        );
        expect_eq!(
            Ptr::to(&mut 30),
            Ptr::to(&mut queue.dequeue()),
            i32,
            i32,
            c"30",
            c"queue.Dequeue()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            35
        );
        expect_true_2!(
            queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"queue.empty()",
            36
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GrowingCircularQueueTest".p(), rt::zeroed!(allocator<i8>))).0), c"EmptyAndEnqueueDequeue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 13)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 13), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 13), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGrowingCircularQueueTestEmptyAndEnqueueDequeueTest>(TestFactoryImpl::<GrowingCircularQueueTestEmptyAndEnqueueDequeueTest>::new_growing_circular_queue_test_empty_and_enqueue_dequeue_test())).0).release().cast())
    };
}

impl GrowingCircularQueueTestEmptyAndEnqueueDequeueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GROWING_CIRCULAR_QUEUE_TEST_EMPTY_AND_ENQUEUE_DEQUEUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: GrowingCircularQueueTestEmptyAndEnqueueDequeueTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestWrapAroundWithoutGrowingTest {
    pub base: Test,
}

rt::derives!(GrowingCircularQueueTestWrapAroundWithoutGrowingTest, base: Test);

impl GrowingCircularQueueTestWrapAroundWithoutGrowingTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(GrowingCircularQueueAllocator<i32>, queue = GrowingCircularQueueAllocator::<i32>::new());
        let cap = INITIAL_CAPACITY;
        // Fill to full capacity and drain repeatedly to exercise wrap-around.
        for round in 0..5i32 {
            for i in 0..cap {
                queue.enqueue((round * 100).wrapping_add(i as i32));
            }
            expect_eq!(
                cap.p(),
                Ptr::to(&mut queue.size()),
                usize,
                usize,
                c"kCap",
                c"queue.size()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                48
            );
            expect_eq!(
                cap.p(),
                Ptr::to(&mut queue.capacity()),
                usize,
                usize,
                c"kCap",
                c"queue.capacity()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                49
            );
            // Dequeue two, enqueue two (wrapping tail around the end of the buffer).
            expect_eq!(
                Ptr::to(&mut (round * 100)),
                Ptr::to(&mut queue.dequeue()),
                i32,
                i32,
                c"round * 100 + 0",
                c"queue.Dequeue()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                52
            );
            expect_eq!(
                Ptr::to(&mut (round * 100 + 1)),
                Ptr::to(&mut queue.dequeue()),
                i32,
                i32,
                c"round * 100 + 1",
                c"queue.Dequeue()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                53
            );
            expect_eq!(
                Ptr::to(&mut (INITIAL_CAPACITY - 2)),
                Ptr::to(&mut queue.size()),
                usize,
                usize,
                c"kCap - 2",
                c"queue.size()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                54
            );
            queue.enqueue(round * 100 + 50);
            queue.enqueue(round * 100 + 51);
            expect_eq!(
                cap.p(),
                Ptr::to(&mut queue.size()),
                usize,
                usize,
                c"kCap",
                c"queue.size()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                58
            );
            expect_eq!(
                cap.p(),
                Ptr::to(&mut queue.capacity()),
                usize,
                usize,
                c"kCap",
                c"queue.capacity()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                59
            );
            for i in 2..cap {
                expect_eq_2!(
                    Ptr::to(&mut (round * 100).wrapping_add(i as i32)),
                    Ptr::to(&mut queue.dequeue()),
                    i32,
                    i32,
                    c"static_cast<int>(round * 100 + i)",
                    c"queue.Dequeue()",
                    c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                    62
                );
            }
            expect_eq!(
                Ptr::to(&mut (round * 100 + 50)),
                Ptr::to(&mut queue.dequeue()),
                i32,
                i32,
                c"round * 100 + 50",
                c"queue.Dequeue()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                64
            );
            expect_eq!(
                Ptr::to(&mut (round * 100 + 51)),
                Ptr::to(&mut queue.dequeue()),
                i32,
                i32,
                c"round * 100 + 51",
                c"queue.Dequeue()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                65
            );
            expect_true!(
                queue.empty(),
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                c"queue.empty()",
                66
            );
            expect_eq_2!(
                cap.p(),
                Ptr::to(&mut queue.capacity()),
                usize,
                usize,
                c"kCap",
                c"queue.capacity()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                67
            );
        }
    }
}

pub static GROWING_CIRCULAR_QUEUE_TEST_WRAP_AROUND_WITHOUT_GROWING_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_growing_circular_queue_test_wrap_around_without_growing_test_test_info() {
    *GROWING_CIRCULAR_QUEUE_TEST_WRAP_AROUND_WITHOUT_GROWING_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GrowingCircularQueueTest".p(), rt::zeroed!(allocator<i8>))).0), c"WrapAroundWithoutGrowing".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 39)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 39), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 39), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGrowingCircularQueueTestWrapAroundWithoutGrowingTest>(TestFactoryImpl::<GrowingCircularQueueTestWrapAroundWithoutGrowingTest>::new_growing_circular_queue_test_wrap_around_without_growing_test())).0).release().cast())
    };
}

impl GrowingCircularQueueTestWrapAroundWithoutGrowingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GROWING_CIRCULAR_QUEUE_TEST_WRAP_AROUND_WITHOUT_GROWING_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: GrowingCircularQueueTestWrapAroundWithoutGrowingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestGrowContiguousAndWrappedTest {
    pub base: Test,
}

rt::derives!(GrowingCircularQueueTestGrowContiguousAndWrappedTest, base: Test);

impl GrowingCircularQueueTestGrowContiguousAndWrappedTest {
    pub unsafe fn test_body(&self) {
        // 1. Grow when head_ is at buffer_.begin() (contiguous).
        {
            rt::scoped!(GrowingCircularQueueAllocator<i32>, queue = GrowingCircularQueueAllocator::<i32>::new());
            for i in 0..20i32 {
                queue.enqueue(i);
                expect_eq_2!(
                    Ptr::to(&mut ((i + 1) as usize)),
                    Ptr::to(&mut queue.size()),
                    usize,
                    usize,
                    c"static_cast<size_t>(i + 1)",
                    c"queue.size()",
                    c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                    77
                );
            }
            {
                rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ge_usize_u32(c"queue.capacity()".p(), c"20u".p(), Ptr::to(&mut queue.capacity()), Ptr::to(&mut 20)));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(),
                            79,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            let mut i: i32 = 0;
            while i < 20 {
                {
                    expect_eq_2!(
                        i.p(),
                        Ptr::to(&mut queue.dequeue()),
                        i32,
                        i32,
                        c"i",
                        c"queue.Dequeue()",
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                        81
                    );
                }
                i = i.wrapping_add(1);
            }
            expect_true_2!(
                queue.empty(),
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                c"queue.empty()",
                83
            );
        }
        // 2. Grow when head_ > tail_ (wrapped around).
        rt::scoped!(GrowingCircularQueueAllocator<i32>, queue = GrowingCircularQueueAllocator::<i32>::new());
        // Enqueue kCap - 1 elements and dequeue them so head advances to index
        // kCap - 1.
        for _ in 0..INITIAL_CAPACITY as i32 - 1 {
            queue.enqueue(-1);
            expect_eq_2!(
                Ptr::to(&mut -1),
                Ptr::to(&mut queue.dequeue()),
                i32,
                i32,
                c"-1",
                c"queue.Dequeue()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                95
            );
        }
        expect_true!(
            queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"queue.empty()",
            97
        );
        // Now enqueue 20 elements; the first growth happens while wrapped around.
        for i in 0..20i32 {
            queue.enqueue(100 + i);
            expect_eq_2!(
                Ptr::to(&mut ((i + 1) as usize)),
                Ptr::to(&mut queue.size()),
                usize,
                usize,
                c"static_cast<size_t>(i + 1)",
                c"queue.size()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                102
            );
        }
        for i in 0..20i32 {
            expect_eq_2!(
                Ptr::to(&mut (100 + i)),
                Ptr::to(&mut queue.dequeue()),
                i32,
                i32,
                c"100 + i",
                c"queue.Dequeue()",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                105
            );
        }
        expect_true_2!(
            queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"queue.empty()",
            107
        );
    }
}

pub static GROWING_CIRCULAR_QUEUE_TEST_GROW_CONTIGUOUS_AND_WRAPPED_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_growing_circular_queue_test_grow_contiguous_and_wrapped_test_test_info() {
    *GROWING_CIRCULAR_QUEUE_TEST_GROW_CONTIGUOUS_AND_WRAPPED_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GrowingCircularQueueTest".p(), rt::zeroed!(allocator<i8>))).0), c"GrowContiguousAndWrapped".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 71)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 71), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 71), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGrowingCircularQueueTestGrowContiguousAndWrappedTest>(TestFactoryImpl::<GrowingCircularQueueTestGrowContiguousAndWrappedTest>::new_growing_circular_queue_test_grow_contiguous_and_wrapped_test())).0).release().cast())
    };
}

impl GrowingCircularQueueTestGrowContiguousAndWrappedTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GROWING_CIRCULAR_QUEUE_TEST_GROW_CONTIGUOUS_AND_WRAPPED_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: GrowingCircularQueueTestGrowContiguousAndWrappedTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestMoveOnlyElementsAndClearTest {
    pub base: Test,
}

rt::derives!(GrowingCircularQueueTestMoveOnlyElementsAndClearTest, base: Test);

impl GrowingCircularQueueTestMoveOnlyElementsAndClearTest {
    pub unsafe fn test_body(&self) {
        rt::scoped!(
            GrowingCircularQueueAllocator<unique_ptr<i32, default_delete<i32>>>,
            queue = GrowingCircularQueueAllocator::<unique_ptr<i32, default_delete<i32>>>::new()
        );
        for i in 0..10i32 {
            queue.enqueue(make_unique(i));
        }
        expect_eq!(
            Ptr::to(&mut 10),
            Ptr::to(&mut queue.size()),
            u32,
            usize,
            c"10u",
            c"queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            116
        );
        rt::scoped!(
            GrowingCircularQueueAllocator<unique_ptr<i32, default_delete<i32>>>,
            moved_queue = GrowingCircularQueueAllocator::<unique_ptr<i32, default_delete<i32>>>::new_move(queue.p())
        );
        expect_true!(
            queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"queue.empty()",
            119
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut queue.size()),
            u32,
            usize,
            c"0u",
            c"queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            120
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut queue.capacity()),
            u32,
            usize,
            c"0u",
            c"queue.capacity()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            121
        );
        expect_eq!(
            Ptr::to(&mut 10),
            Ptr::to(&mut moved_queue.size()),
            u32,
            usize,
            c"10u",
            c"moved_queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            122
        );
        let mut i: i32 = 0;
        while i < 5 {
            {
                rt::scoped!(unique_ptr<i32, default_delete<i32>>, val = moved_queue.dequeue());
                {
                    rt::object!(AssertionResult, mut gtest_ar = cmp_helper_ne_i32_unique_ptr(c"nullptr".p(), c"val".p(), Ptr::to(&mut Ptr::null()), val.p()));
                    if !gtest_ar.to_bool() {
                        {
                            rt::object!(t = Message::construct());
                            rt::object!(
                                t_2 = AssertHelper::construct(
                                    TestPartResultType::FatalFailure,
                                    c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(),
                                    126,
                                    gtest_ar.failure_message()
                                )
                            );
                            t_2.assign(t);
                        }
                        return;
                    }
                }
                expect_eq_2!(
                    i.p(),
                    val.deref(),
                    i32,
                    i32,
                    c"i",
                    c"*val",
                    c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                    127
                );
            }
            i = i.wrapping_add(1);
        }
        expect_eq!(
            Ptr::to(&mut 5),
            Ptr::to(&mut moved_queue.size()),
            u32,
            usize,
            c"5u",
            c"moved_queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            129
        );
        moved_queue.clear();
        expect_true!(
            moved_queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"moved_queue.empty()",
            132
        );
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut moved_queue.size()),
            u32,
            usize,
            c"0u",
            c"moved_queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            133
        );
        // Reusable after Clear().
        moved_queue.enqueue(make_unique(42));
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut moved_queue.size()),
            u32,
            usize,
            c"1u",
            c"moved_queue.size()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            137
        );
        expect_eq!(
            Ptr::to(&mut 42),
            rt::scoped(moved_queue.dequeue()).0.deref(),
            i32,
            i32,
            c"42",
            c"*moved_queue.Dequeue()",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            138
        );
        expect_true_2!(
            moved_queue.empty(),
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            c"moved_queue.empty()",
            139
        );
    }
}

pub static GROWING_CIRCULAR_QUEUE_TEST_MOVE_ONLY_ELEMENTS_AND_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_growing_circular_queue_test_move_only_elements_and_clear_test_test_info() {
    *GROWING_CIRCULAR_QUEUE_TEST_MOVE_ONLY_ELEMENTS_AND_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GrowingCircularQueueTest".p(), rt::zeroed!(allocator<i8>))).0), c"MoveOnlyElementsAndClear".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 111)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 111), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 111), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGrowingCircularQueueTestMoveOnlyElementsAndClearTest>(TestFactoryImpl::<GrowingCircularQueueTestMoveOnlyElementsAndClearTest>::new_growing_circular_queue_test_move_only_elements_and_clear_test())).0).release().cast())
    };
}

impl GrowingCircularQueueTestMoveOnlyElementsAndClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GROWING_CIRCULAR_QUEUE_TEST_MOVE_ONLY_ELEMENTS_AND_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: GrowingCircularQueueTestMoveOnlyElementsAndClearTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountingAllocator {
    pub active_bytes: Ptr<usize>,
}

impl CountingAllocator {
    #[inline]
    pub unsafe fn new(active_bytes: Ptr<usize>) -> Self { Self { active_bytes } }

    #[inline]
    pub unsafe fn allocate(&self, n: usize) -> Ptr<i32> {
        *self.active_bytes.m() = (*self.active_bytes).wrapping_add(n.wrapping_mul(size_of::<i32>()));
        Ptr::to(&mut rt::zeroed!(allocator<i32>)).allocate(n)
    }

    #[inline]
    pub unsafe fn deallocate(&self, p: Ptr<i32>, n: usize) {
        *self.active_bytes.m() = (*self.active_bytes).wrapping_sub(n.wrapping_mul(size_of::<i32>()));
        Ptr::to(&mut rt::zeroed!(allocator<i32>)).deallocate(p, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GrowingCircularQueueTestCustomAllocatorTest {
    pub base: Test,
}

rt::derives!(GrowingCircularQueueTestCustomAllocatorTest, base: Test);

impl GrowingCircularQueueTestCustomAllocatorTest {
    pub unsafe fn test_body(&self) {
        let mut active_bytes: usize = 0;
        {
            rt::scoped!(GrowingCircularQueue<i32, CountingAllocator>, queue = GrowingCircularQueue::<i32, CountingAllocator>::new(CountingAllocator::new(active_bytes.p())));
            expect_eq!(
                Ptr::to(&mut 0),
                active_bytes.p(),
                u32,
                usize,
                c"0u",
                c"active_bytes",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                173
            );
            for i in 0..10i32 {
                queue.enqueue(i);
            }
            expect_eq!(
                Ptr::to(&mut queue.capacity().wrapping_mul(size_of::<i32>())),
                active_bytes.p(),
                usize,
                usize,
                c"queue.capacity() * sizeof(int)",
                c"active_bytes",
                c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                178
            );
            let mut i: i32 = 0;
            while i < 10 {
                {
                    expect_eq_2!(
                        i.p(),
                        Ptr::to(&mut queue.dequeue()),
                        i32,
                        i32,
                        c"i",
                        c"queue.Dequeue()",
                        c"../../test/unittests/base/growing-circular-queue-unittest.cc",
                        181
                    );
                }
                i = i.wrapping_add(1);
            }
        }
        expect_eq_2!(
            Ptr::to(&mut 0),
            active_bytes.p(),
            u32,
            usize,
            c"0u",
            c"active_bytes",
            c"../../test/unittests/base/growing-circular-queue-unittest.cc",
            184
        );
    }
}

pub static GROWING_CIRCULAR_QUEUE_TEST_CUSTOM_ALLOCATOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_growing_circular_queue_test_custom_allocator_test_test_info() {
    *GROWING_CIRCULAR_QUEUE_TEST_CUSTOM_ALLOCATOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"GrowingCircularQueueTest".p(), rt::zeroed!(allocator<i8>))).0), c"CustomAllocator".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 168)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 168), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/base/growing-circular-queue-unittest.cc".p(), 168), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrGrowingCircularQueueTestCustomAllocatorTest>(TestFactoryImpl::<GrowingCircularQueueTestCustomAllocatorTest>::new_growing_circular_queue_test_custom_allocator_test())).0).release().cast())
    };
}

impl GrowingCircularQueueTestCustomAllocatorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(GROWING_CIRCULAR_QUEUE_TEST_CUSTOM_ALLOCATOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: GrowingCircularQueueTestCustomAllocatorTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));
