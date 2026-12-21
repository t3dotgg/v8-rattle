// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/utils/locked-queue-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrLockedQueueConstructorEmptyTest, UniquePtrLockedQueueMultipleRecordsTest,
    UniquePtrLockedQueuePeekOnEmptyTest, UniquePtrLockedQueuePeekTest,
    UniquePtrLockedQueueSingleRecordEnqueueDequeueTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::utils::locked_queue::LockedQueue;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false, expect_false_2, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{get_test_type_id, make_and_register_test_info};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueueConstructorEmptyTest {
    pub base: Test,
}

rt::derives!(LockedQueueConstructorEmptyTest, base: Test);

impl LockedQueueConstructorEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = LockedQueue::<i32>::construct());
        expect_true_2!(
            queue.is_empty(),
            c"../../test/unittests/utils/locked-queue-unittest.cc",
            c"queue.IsEmpty()",
            19
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LockedQueue".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstructorEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    17,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                17,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                17,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLockedQueueConstructorEmptyTest>(
                    TestFactoryImpl::<LockedQueueConstructorEmptyTest>::new_locked_queue_constructor_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LockedQueueConstructorEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOCKED_QUEUE_CONSTRUCTOR_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueueConstructorEmptyTestVtable {
    pub destroy: unsafe fn(*mut LockedQueueConstructorEmptyTest),
    pub delete: unsafe fn(*mut LockedQueueConstructorEmptyTest),
    pub set_up: unsafe fn(*mut LockedQueueConstructorEmptyTest),
    pub tear_down: unsafe fn(*mut LockedQueueConstructorEmptyTest),
    pub test_body: unsafe fn(*mut LockedQueueConstructorEmptyTest),
    pub setup: unsafe fn(*mut LockedQueueConstructorEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCKED_QUEUE_CONSTRUCTOR_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<LockedQueueConstructorEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LockedQueueConstructorEmptyTestVtable {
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
pub struct LockedQueueSingleRecordEnqueueDequeueTest {
    pub base: Test,
}

rt::derives!(LockedQueueSingleRecordEnqueueDequeueTest, base: Test);

impl LockedQueueSingleRecordEnqueueDequeueTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = LockedQueue::<i32>::construct());
        expect_true!(queue.is_empty(), c"../../test/unittests/utils/locked-queue-unittest.cc", c"queue.IsEmpty()", 24);
        queue.enqueue_2(1);
        expect_false!(queue.is_empty(), c"../../test/unittests/utils/locked-queue-unittest.cc", c"queue.IsEmpty()", 26);
        let mut a: i32 = -1;
        let success = queue.dequeue_ptr(a.p());
        expect_true!(success, c"../../test/unittests/utils/locked-queue-unittest.cc", c"success", 29);
        expect_eq!(
            a.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"a",
            c"1",
            c"../../test/unittests/utils/locked-queue-unittest.cc",
            30
        );
        expect_true_2!(
            queue.is_empty(),
            c"../../test/unittests/utils/locked-queue-unittest.cc",
            c"queue.IsEmpty()",
            31
        );
    }
}

pub static LOCKED_QUEUE_SINGLE_RECORD_ENQUEUE_DEQUEUE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_locked_queue_single_record_enqueue_dequeue_test_test_info() {
    *LOCKED_QUEUE_SINGLE_RECORD_ENQUEUE_DEQUEUE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LockedQueue".p(), rt::zeroed!(allocator<i8>))).0), c"SingleRecordEnqueueDequeue".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/utils/locked-queue-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 22)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/utils/locked-queue-unittest.cc".p(), 22), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/utils/locked-queue-unittest.cc".p(), 22), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLockedQueueSingleRecordEnqueueDequeueTest>(TestFactoryImpl::<LockedQueueSingleRecordEnqueueDequeueTest>::new_locked_queue_single_record_enqueue_dequeue_test())).0).release().cast())
    };
}

impl LockedQueueSingleRecordEnqueueDequeueTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOCKED_QUEUE_SINGLE_RECORD_ENQUEUE_DEQUEUE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueueSingleRecordEnqueueDequeueTestVtable {
    pub destroy: unsafe fn(*mut LockedQueueSingleRecordEnqueueDequeueTest),
    pub delete: unsafe fn(*mut LockedQueueSingleRecordEnqueueDequeueTest),
    pub set_up: unsafe fn(*mut LockedQueueSingleRecordEnqueueDequeueTest),
    pub tear_down: unsafe fn(*mut LockedQueueSingleRecordEnqueueDequeueTest),
    pub test_body: unsafe fn(*mut LockedQueueSingleRecordEnqueueDequeueTest),
    pub setup: unsafe fn(*mut LockedQueueSingleRecordEnqueueDequeueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCKED_QUEUE_SINGLE_RECORD_ENQUEUE_DEQUEUE_TEST_VTABLE: rt::Const<(
    rt::VTable<LockedQueueSingleRecordEnqueueDequeueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: LockedQueueSingleRecordEnqueueDequeueTestVtable {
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
pub struct LockedQueuePeekTest {
    pub base: Test,
}

rt::derives!(LockedQueuePeekTest, base: Test);

impl LockedQueuePeekTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = LockedQueue::<i32>::construct());
        expect_true!(queue.is_empty(), c"../../test/unittests/utils/locked-queue-unittest.cc", c"queue.IsEmpty()", 36);
        queue.enqueue_2(1);
        expect_false!(queue.is_empty(), c"../../test/unittests/utils/locked-queue-unittest.cc", c"queue.IsEmpty()", 38);
        let mut a: i32 = -1;
        let mut success = queue.peek(a.p());
        expect_true!(success, c"../../test/unittests/utils/locked-queue-unittest.cc", c"success", 41);
        expect_eq!(
            a.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"a",
            c"1",
            c"../../test/unittests/utils/locked-queue-unittest.cc",
            42
        );
        expect_false!(queue.is_empty(), c"../../test/unittests/utils/locked-queue-unittest.cc", c"queue.IsEmpty()", 43);
        success = queue.dequeue_ptr(a.p());
        expect_true!(success, c"../../test/unittests/utils/locked-queue-unittest.cc", c"success", 45);
        expect_eq!(
            a.p(),
            Ptr::to(&mut 1),
            i32,
            i32,
            c"a",
            c"1",
            c"../../test/unittests/utils/locked-queue-unittest.cc",
            46
        );
        expect_true_2!(
            queue.is_empty(),
            c"../../test/unittests/utils/locked-queue-unittest.cc",
            c"queue.IsEmpty()",
            47
        );
    }
}

pub static LOCKED_QUEUE_PEEK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_locked_queue_peek_test_test_info() {
    *LOCKED_QUEUE_PEEK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LockedQueue".p(), rt::zeroed!(allocator<i8>))).0),
            c"Peek".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    34,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                34,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                34,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLockedQueuePeekTest>(
                    TestFactoryImpl::<LockedQueuePeekTest>::new_locked_queue_peek_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LockedQueuePeekTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOCKED_QUEUE_PEEK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueuePeekTestVtable {
    pub destroy: unsafe fn(*mut LockedQueuePeekTest),
    pub delete: unsafe fn(*mut LockedQueuePeekTest),
    pub set_up: unsafe fn(*mut LockedQueuePeekTest),
    pub tear_down: unsafe fn(*mut LockedQueuePeekTest),
    pub test_body: unsafe fn(*mut LockedQueuePeekTest),
    pub setup: unsafe fn(*mut LockedQueuePeekTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCKED_QUEUE_PEEK_TEST_VTABLE: rt::Const<(rt::VTable<LockedQueuePeekTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LockedQueuePeekTestVtable {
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
pub struct LockedQueuePeekOnEmptyTest {
    pub base: Test,
}

rt::derives!(LockedQueuePeekOnEmptyTest, base: Test);

impl LockedQueuePeekOnEmptyTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = LockedQueue::<i32>::construct());
        expect_true!(queue.is_empty(), c"../../test/unittests/utils/locked-queue-unittest.cc", c"queue.IsEmpty()", 52);
        let mut a: i32 = -1;
        let success = queue.peek(a.p());
        expect_false_2!(success, c"../../test/unittests/utils/locked-queue-unittest.cc", c"success", 55);
    }
}

pub static LOCKED_QUEUE_PEEK_ON_EMPTY_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_locked_queue_peek_on_empty_test_test_info() {
    *LOCKED_QUEUE_PEEK_ON_EMPTY_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LockedQueue".p(), rt::zeroed!(allocator<i8>))).0),
            c"PeekOnEmpty".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    50,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                50,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                50,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLockedQueuePeekOnEmptyTest>(
                    TestFactoryImpl::<LockedQueuePeekOnEmptyTest>::new_locked_queue_peek_on_empty_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LockedQueuePeekOnEmptyTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOCKED_QUEUE_PEEK_ON_EMPTY_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueuePeekOnEmptyTestVtable {
    pub destroy: unsafe fn(*mut LockedQueuePeekOnEmptyTest),
    pub delete: unsafe fn(*mut LockedQueuePeekOnEmptyTest),
    pub set_up: unsafe fn(*mut LockedQueuePeekOnEmptyTest),
    pub tear_down: unsafe fn(*mut LockedQueuePeekOnEmptyTest),
    pub test_body: unsafe fn(*mut LockedQueuePeekOnEmptyTest),
    pub setup: unsafe fn(*mut LockedQueuePeekOnEmptyTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCKED_QUEUE_PEEK_ON_EMPTY_TEST_VTABLE: rt::Const<(rt::VTable<LockedQueuePeekOnEmptyTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LockedQueuePeekOnEmptyTestVtable {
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
pub struct LockedQueueMultipleRecordsTest {
    pub base: Test,
}

rt::derives!(LockedQueueMultipleRecordsTest, base: Test);

impl LockedQueueMultipleRecordsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(queue = LockedQueue::<i32>::construct());
        expect_true!(queue.is_empty(), c"../../test/unittests/utils/locked-queue-unittest.cc", c"queue.IsEmpty()", 60);
        queue.enqueue_2(1);
        expect_false!(queue.is_empty(), c"../../test/unittests/utils/locked-queue-unittest.cc", c"queue.IsEmpty()", 62);
        let mut i: i32 = 2;
        while i <= 5 {
            {
                queue.enqueue_2(i);
                expect_false_2!(
                    queue.is_empty(),
                    c"../../test/unittests/utils/locked-queue-unittest.cc",
                    c"queue.IsEmpty()",
                    65
                );
            }
            i += 1;
        }
        let mut rec: i32 = 0;
        let mut i: i32 = 1;
        while i <= 4 {
            {
                expect_false!(
                    queue.is_empty(),
                    c"../../test/unittests/utils/locked-queue-unittest.cc",
                    c"queue.IsEmpty()",
                    69
                );
                queue.dequeue_ptr(rec.p());
                expect_eq_2!(
                    i.p(),
                    rec.p(),
                    i32,
                    i32,
                    c"i",
                    c"rec",
                    c"../../test/unittests/utils/locked-queue-unittest.cc",
                    71
                );
            }
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 6;
        while i <= 12 {
            {
                queue.enqueue_2(i);
                expect_false_2!(
                    queue.is_empty(),
                    c"../../test/unittests/utils/locked-queue-unittest.cc",
                    c"queue.IsEmpty()",
                    75
                );
            }
            i += 1;
        }
        let mut i: i32 = 5;
        while i <= 12 {
            {
                expect_false!(
                    queue.is_empty(),
                    c"../../test/unittests/utils/locked-queue-unittest.cc",
                    c"queue.IsEmpty()",
                    78
                );
                queue.dequeue_ptr(rec.p());
                expect_eq_2!(
                    i.p(),
                    rec.p(),
                    i32,
                    i32,
                    c"i",
                    c"rec",
                    c"../../test/unittests/utils/locked-queue-unittest.cc",
                    80
                );
            }
            i = i.wrapping_add(1);
        }
        expect_true_2!(
            queue.is_empty(),
            c"../../test/unittests/utils/locked-queue-unittest.cc",
            c"queue.IsEmpty()",
            82
        );
    }
}

pub static LOCKED_QUEUE_MULTIPLE_RECORDS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_locked_queue_multiple_records_test_test_info() {
    *LOCKED_QUEUE_MULTIPLE_RECORDS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LockedQueue".p(), rt::zeroed!(allocator<i8>))).0),
            c"MultipleRecords".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    58,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                58,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/utils/locked-queue-unittest.cc".p(),
                58,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLockedQueueMultipleRecordsTest>(
                    TestFactoryImpl::<LockedQueueMultipleRecordsTest>::new_locked_queue_multiple_records_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LockedQueueMultipleRecordsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LOCKED_QUEUE_MULTIPLE_RECORDS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LockedQueueMultipleRecordsTestVtable {
    pub destroy: unsafe fn(*mut LockedQueueMultipleRecordsTest),
    pub delete: unsafe fn(*mut LockedQueueMultipleRecordsTest),
    pub set_up: unsafe fn(*mut LockedQueueMultipleRecordsTest),
    pub tear_down: unsafe fn(*mut LockedQueueMultipleRecordsTest),
    pub test_body: unsafe fn(*mut LockedQueueMultipleRecordsTest),
    pub setup: unsafe fn(*mut LockedQueueMultipleRecordsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOCKED_QUEUE_MULTIPLE_RECORDS_TEST_VTABLE: rt::Const<(rt::VTable<LockedQueueMultipleRecordsTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: LockedQueueMultipleRecordsTestVtable {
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
