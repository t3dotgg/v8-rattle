// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/doubly-threaded-list-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrDoublyThreadedListTestBasicTestTest, UniquePtrDoublyThreadedListTestIteratorTestTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::src::base::doubly_threaded_list::{DoublyThreadedList, DoublyThreadedListTraits};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_doubly_threaded_list_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_false, expect_true,
    expect_true_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest {
    pub base: TestWithPlatform,
}

rt::derives!(DoublyThreadedListTest, base: TestWithPlatform);

impl DoublyThreadedListTest {
    #[inline]
    pub unsafe fn construct(&self) {
        TestWithPlatform::construct(self);
        self.m().vptr = Ptr::new(rt::table!(DOUBLY_THREADED_LIST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { TestWithPlatform::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestVtable {
    pub destroy: unsafe fn(*mut DoublyThreadedListTest),
    pub delete: unsafe fn(*mut DoublyThreadedListTest),
    pub set_up: unsafe fn(*mut DoublyThreadedListTest),
    pub tear_down: unsafe fn(*mut DoublyThreadedListTest),
    pub test_body: unsafe fn(*mut DoublyThreadedListTest),
    pub setup: unsafe fn(*mut DoublyThreadedListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLY_THREADED_LIST_TEST_VTABLE: rt::Const<(rt::VTable<DoublyThreadedListTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: DoublyThreadedListTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestBasicTestTest {
    pub base: DoublyThreadedListTest,
}

rt::derives!(DoublyThreadedListTestBasicTestTest, base: DoublyThreadedListTest);

impl DoublyThreadedListTestBasicTestTest {
    pub unsafe fn test_body(&self) {
        let list = DoublyThreadedList::<
            Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
            DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>,
        >::new();
        let mut e1 = DoublyThreadedListTestBasicTestTestTestBodyElem { val: 1, prev: Ptr::null(), next: Ptr::null() };
        let mut e2 = DoublyThreadedListTestBasicTestTestTestBodyElem { val: 1, prev: Ptr::null(), next: Ptr::null() };
        let mut e3 = DoublyThreadedListTestBasicTestTestTestBodyElem { val: 1, prev: Ptr::null(), next: Ptr::null() };
        let mut e4 = DoublyThreadedListTestBasicTestTestTestBodyElem { val: 1, prev: Ptr::null(), next: Ptr::null() };
        list.push_front::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(e1.p());
        expect_eq!(
            (*Ptr::to(&mut list.begin())).deref(),
            e1.p(),
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            c"**(list.begin())",
            c"e1",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            36
        );
        list.push_front::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(e2.p());
        list.push_front::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(e3.p());
        list.push_front::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(e4.p());
        expect_eq!(
            (*Ptr::to(&mut list.begin())).deref(),
            e4.p(),
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            c"**(list.begin())",
            c"e4",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            41
        );
        expect_eq!(
            e4.next,
            e3.p(),
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            c"*e4.next_",
            c"e3",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            42
        );
        expect_eq!(
            e3.next,
            e2.p(),
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            c"*e3.next_",
            c"e2",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            43
        );
        expect_eq!(
            e2.next,
            e1.p(),
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            c"*e2.next_",
            c"e1",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            44
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(c"e1.next_".p(), c"nullptr".p(), e1.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        45,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, ()>(c"*e1.prev_".p(), c"&e1".p(), e1.prev, Ptr::to(&mut e1.p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        46,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, ()>(c"*e2.prev_".p(), c"&e2".p(), e2.prev, Ptr::to(&mut e2.p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        47,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, ()>(c"*e3.prev_".p(), c"&e3".p(), e3.prev, Ptr::to(&mut e3.p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        48,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, ()>(c"*e4.prev_".p(), c"&e4".p(), e4.prev, Ptr::to(&mut e4.p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        49,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Removing front
        DoublyThreadedList::<
            Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
            DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>,
        >::remove::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(e4.p());
        expect_eq!(
            (*Ptr::to(&mut list.begin())).deref(),
            e3.p(),
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            c"**(list.begin())",
            c"e3",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            53
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, ()>(c"*e3.prev_".p(), c"&e3".p(), e3.prev, Ptr::to(&mut e3.p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        54,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(c"e4.next_".p(), c"nullptr".p(), e4.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        55,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>(c"e4.prev_".p(), c"nullptr".p(), e4.prev.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        56,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Removing middle
        DoublyThreadedList::<
            Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
            DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>,
        >::remove::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(e2.p());
        expect_eq!(
            e3.next,
            e1.p(),
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            c"*e3.next_",
            c"e1",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            60
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>(c"e2.prev_".p(), c"nullptr".p(), e2.prev.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        61,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(c"e2.next_".p(), c"nullptr".p(), e2.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        62,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>, Ptr<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>, ()>(c"e1.prev_".p(), c"&e3.next_".p(), e1.prev.p(), Ptr::to(&mut e3.next.p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        63,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>, ()>(c"*e1.prev_".p(), c"&e1".p(), e1.prev, Ptr::to(&mut e1.p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        64,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        // Removing back
        DoublyThreadedList::<
            Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
            DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>,
        >::remove::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(e1.p());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(c"e3.next_".p(), c"nullptr".p(), e3.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        68,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>(c"e1.prev_".p(), c"nullptr".p(), e1.prev.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        69,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(c"e1.next_".p(), c"nullptr".p(), e1.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        70,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            (*Ptr::to(&mut list.begin())).deref(),
            e3.p(),
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTestBasicTestTestTestBodyElem,
            c"**(list.begin())",
            c"e3",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            71
        );
        // Removing only item
        DoublyThreadedList::<
            Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
            DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>,
        >::remove::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(e3.p());
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>(c"e3.prev_".p(), c"nullptr".p(), e3.prev.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        75,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(c"e3.next_".p(), c"nullptr".p(), e3.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        76,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_true_2!(
            list.empty::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>>(),
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            c"list.empty()",
            77
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoublyThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0), c"BasicTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 14)).0), get_type_id_doubly_threaded_list_test(), SuiteApiResolver::<DoublyThreadedListTest>::get_set_up_case_or_suite(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(), 14), SuiteApiResolver::<DoublyThreadedListTest>::get_tear_down_case_or_suite(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(), 14), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoublyThreadedListTestBasicTestTest>(TestFactoryImpl::<DoublyThreadedListTestBasicTestTest>::new_doubly_threaded_list_test_basic_test_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestBasicTestTestTestBodyElem {
    pub val: i32,
    pub prev: Ptr<Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>>,
    pub next: Ptr<DoublyThreadedListTestBasicTestTestTestBodyElem>,
}

impl DoublyThreadedListTestBasicTestTestTestBodyElem {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.val == other.val && self.prev == other.prev && self.next == other.next
    }

    /// Defining getters required by the default DoublyThreadedListTraits.
    #[inline]
    pub unsafe fn prev(&self) -> Ptr<Ptr<Ptr<Self>>> { self.prev.p() }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next.p() }
}

impl DoublyThreadedListTestBasicTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoublyThreadedListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(DOUBLY_THREADED_LIST_TEST_BASIC_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoublyThreadedListTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestBasicTestTestVtable {
    pub destroy: unsafe fn(*mut DoublyThreadedListTestBasicTestTest),
    pub delete: unsafe fn(*mut DoublyThreadedListTestBasicTestTest),
    pub set_up: unsafe fn(*mut DoublyThreadedListTestBasicTestTest),
    pub tear_down: unsafe fn(*mut DoublyThreadedListTestBasicTestTest),
    pub test_body: unsafe fn(*mut DoublyThreadedListTestBasicTestTest),
    pub setup: unsafe fn(*mut DoublyThreadedListTestBasicTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLY_THREADED_LIST_TEST_BASIC_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<DoublyThreadedListTestBasicTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DoublyThreadedListTestBasicTestTestVtable {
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
pub struct DoublyThreadedListTestIteratorTestTest {
    pub base: DoublyThreadedListTest,
}

rt::derives!(DoublyThreadedListTestIteratorTestTest, base: DoublyThreadedListTest);

impl DoublyThreadedListTestIteratorTestTest {
    pub unsafe fn test_body(&self) {
        let list = DoublyThreadedList::<
            Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>,
            DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>,
        >::new();
        let mut e1 =
            DoublyThreadedListTestIteratorTestTestTestBodyElem { val: 1, prev: Ptr::null(), next: Ptr::null() };
        let mut e2 =
            DoublyThreadedListTestIteratorTestTestTestBodyElem { val: 1, prev: Ptr::null(), next: Ptr::null() };
        let mut e3 =
            DoublyThreadedListTestIteratorTestTestTestBodyElem { val: 1, prev: Ptr::null(), next: Ptr::null() };
        let mut e4 =
            DoublyThreadedListTestIteratorTestTestTestBodyElem { val: 1, prev: Ptr::null(), next: Ptr::null() };
        list.push_front::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(e1.p());
        list.push_front::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(e2.p());
        list.push_front::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(e3.p());
        list.push_front::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(e4.p());
        let mut count: i32 = 0;
        let begin = list.begin();
        let end = list.end();
        while !begin.eq(end) {
            count = count.wrapping_add(1);
            begin.inc::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>();
        }
        expect_eq!(
            count.p(),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"count",
            c"4",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            111
        );
        // Iterating and checking that all items are where they should be
        let mut it = list.begin();
        expect_eq!(
            it.deref(),
            e4.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"**it",
            c"e4",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            115
        );
        it.inc::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>();
        expect_eq!(
            it.deref(),
            e3.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"**it",
            c"e3",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            117
        );
        it.inc::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>();
        expect_eq!(
            it.deref(),
            e2.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"**it",
            c"e2",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            119
        );
        it.inc::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>();
        expect_eq!(
            it.deref(),
            e1.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"**it",
            c"e1",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            121
        );
        it.inc::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>();
        expect_false!(
            !it.eq(list.end()),
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            c"it != list.end()",
            123
        );
        // Removing with the iterator
        it = list.begin();
        expect_eq!(
            it.deref(),
            e4.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"**it",
            c"e4",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            127
        );
        it = list.remove_at::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>, DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(it.p());
        expect_eq!(
            it.deref(),
            e3.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"**it",
            c"e3",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            129
        );
        it.inc::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>();
        expect_eq!(
            it.deref(),
            e2.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"**it",
            c"e2",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            131
        );
        it = list.remove_at::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>, DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(it.p());
        expect_eq!(
            it.deref(),
            e1.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"**it",
            c"e1",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            133
        );
        expect_eq!(
            e3.next,
            e1.p(),
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTestIteratorTestTestTestBodyElem,
            c"*e3.next_",
            c"e1",
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            134
        );
        it = list.remove_at::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>, DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(it.p());
        expect_false!(
            !it.eq(list.end()),
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            c"it != list.end()",
            136
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(c"e3.next_".p(), c"nullptr".p(), e3.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        137,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        it = list.begin();
        it = list.remove_at::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>, DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(it.p());
        expect_true!(
            list.empty::<DoublyThreadedListTraits<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>>(),
            c"../../test/unittests/base/doubly-threaded-list-unittest.cc",
            c"list.empty()",
            141
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(c"e1.next_".p(), c"nullptr".p(), e1.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        142,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(c"e2.next_".p(), c"nullptr".p(), e2.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        143,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(c"e3.next_".p(), c"nullptr".p(), e3.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        144,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(c"e4.next_".p(), c"nullptr".p(), e4.next.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        145,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>(c"e1.prev_".p(), c"nullptr".p(), e1.prev.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        146,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>(c"e2.prev_".p(), c"nullptr".p(), e2.prev.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        147,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>(c"e3.prev_".p(), c"nullptr".p(), e3.prev.p(), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                        148,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>(c"e4.prev_".p(), c"nullptr".p(), e4.prev.p(), Ptr::to(&mut Ptr::null())));
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(),
                    149,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static DOUBLY_THREADED_LIST_TEST_ITERATOR_TEST_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_doubly_threaded_list_test_iterator_test_test_test_info() {
    *DOUBLY_THREADED_LIST_TEST_ITERATOR_TEST_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"DoublyThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0), c"IteratorTest".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 80)).0), get_type_id_doubly_threaded_list_test(), SuiteApiResolver::<DoublyThreadedListTest>::get_set_up_case_or_suite(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(), 80), SuiteApiResolver::<DoublyThreadedListTest>::get_tear_down_case_or_suite(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".p(), 80), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrDoublyThreadedListTestIteratorTestTest>(TestFactoryImpl::<DoublyThreadedListTestIteratorTestTest>::new_doubly_threaded_list_test_iterator_test_test())).0).release().cast())
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestIteratorTestTestTestBodyElem {
    pub val: i32,
    pub prev: Ptr<Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>>,
    pub next: Ptr<DoublyThreadedListTestIteratorTestTestTestBodyElem>,
}

impl DoublyThreadedListTestIteratorTestTestTestBodyElem {
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.val == other.val && self.prev == other.prev && self.next == other.next
    }

    /// Defining getters required by the default DoublyThreadedListTraits.
    #[inline]
    pub unsafe fn prev(&self) -> Ptr<Ptr<Ptr<Self>>> { self.prev.p() }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next.p() }
}

impl DoublyThreadedListTestIteratorTestTest {
    #[inline]
    pub unsafe fn construct(&self) {
        DoublyThreadedListTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(DOUBLY_THREADED_LIST_TEST_ITERATOR_TEST_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { DoublyThreadedListTest::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestIteratorTestTestVtable {
    pub destroy: unsafe fn(*mut DoublyThreadedListTestIteratorTestTest),
    pub delete: unsafe fn(*mut DoublyThreadedListTestIteratorTestTest),
    pub set_up: unsafe fn(*mut DoublyThreadedListTestIteratorTestTest),
    pub tear_down: unsafe fn(*mut DoublyThreadedListTestIteratorTestTest),
    pub test_body: unsafe fn(*mut DoublyThreadedListTestIteratorTestTest),
    pub setup: unsafe fn(*mut DoublyThreadedListTestIteratorTestTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DOUBLY_THREADED_LIST_TEST_ITERATOR_TEST_TEST_VTABLE: rt::Const<(
    rt::VTable<DoublyThreadedListTestIteratorTestTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: DoublyThreadedListTestIteratorTestTestVtable {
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
