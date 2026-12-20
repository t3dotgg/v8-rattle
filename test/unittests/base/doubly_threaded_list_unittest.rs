// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/doubly-threaded-list-unittest.cc

use crate::lib::memory::{
    UniquePtrDoublyThreadedListTestBasicTestTest, UniquePtrDoublyThreadedListTestIteratorTestTest, allocator,
    make_unique,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::doubly_threaded_list::{
    DoublyThreadedList, DoublyThreadedListIterator, DoublyThreadedListTraits, Next, Prev,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_doubly_threaded_list_test;
use crate::test_::unittests::test_utils::TestWithPlatform;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Eq, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTest {
    pub base: TestWithPlatform,
}

impl DoublyThreadedListTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        TestWithPlatform::construct(this as *mut TestWithPlatform);
        (*this).base.base.vptr = rt::table!(DOUBLY_THREADED_LIST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TestWithPlatform::destroy(this as *mut TestWithPlatform); }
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
        type_info: std::ptr::null(),
        slots: DoublyThreadedListTestVtable {
            destroy: DoublyThreadedListTest::destroy,
            delete: |p0| unsafe {
                DoublyThreadedListTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: |p0| rt::pure_virtual(),
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestBasicTestTest {
    pub base: DoublyThreadedListTest,
}

impl DoublyThreadedListTestBasicTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut list = DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::new();
        let mut e1 = DoublyThreadedListTestBasicTestTestTestBodyElem {
            val: 1,
            prev: std::ptr::null_mut::<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>(),
            next: std::ptr::null_mut::<DoublyThreadedListTestBasicTestTestTestBodyElem>(),
        };
        let mut e2 = DoublyThreadedListTestBasicTestTestTestBodyElem {
            val: 1,
            prev: std::ptr::null_mut::<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>(),
            next: std::ptr::null_mut::<DoublyThreadedListTestBasicTestTestTestBodyElem>(),
        };
        let mut e3 = DoublyThreadedListTestBasicTestTestTestBodyElem {
            val: 1,
            prev: std::ptr::null_mut::<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>(),
            next: std::ptr::null_mut::<DoublyThreadedListTestBasicTestTestTestBodyElem>(),
        };
        let mut e4 = DoublyThreadedListTestBasicTestTestTestBodyElem {
            val: 1,
            prev: std::ptr::null_mut::<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>(),
            next: std::ptr::null_mut::<DoublyThreadedListTestBasicTestTestTestBodyElem>(),
        };
        DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::push_front::<DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>>(
            &raw mut list,
            &raw mut e1,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**(list.begin())".as_ptr(),
                c"e1".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                >::deref(&mut DoublyThreadedList::<
                    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                >::begin(&raw const list)),
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::push_front::<DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>>(
            &raw mut list,
            &raw mut e2,
        );
        DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::push_front::<DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>>(
            &raw mut list,
            &raw mut e3,
        );
        DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::push_front::<DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>>(
            &raw mut list,
            &raw mut e4,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**(list.begin())".as_ptr(),
                c"e4".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                >::deref(&mut DoublyThreadedList::<
                    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                >::begin(&raw const list)),
                &raw const e4,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"*e4.next_".as_ptr(),
                c"e3".as_ptr(),
                e4.next,
                &raw const e3,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"*e3.next_".as_ptr(),
                c"e2".as_ptr(),
                e3.next,
                &raw const e2,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"*e2.next_".as_ptr(),
                c"e1".as_ptr(),
                e2.next,
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        44,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e1.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        45,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            >(&raw mut gtest_ar, c"*e1.prev_".as_ptr(), c"&e1".as_ptr(), e1.prev, &&raw mut e1);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        46,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            >(&raw mut gtest_ar, c"*e2.prev_".as_ptr(), c"&e2".as_ptr(), e2.prev, &&raw mut e2);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        47,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            >(&raw mut gtest_ar, c"*e3.prev_".as_ptr(), c"&e3".as_ptr(), e3.prev, &&raw mut e3);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        48,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            >(&raw mut gtest_ar, c"*e4.prev_".as_ptr(), c"&e4".as_ptr(), e4.prev, &&raw mut e4);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Removing front
        DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::remove::<DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>>(&raw mut e4);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**(list.begin())".as_ptr(),
                c"e3".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                >::deref(&mut DoublyThreadedList::<
                    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                >::begin(&raw const list)),
                &raw const e3,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        53,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            >(&raw mut gtest_ar, c"*e3.prev_".as_ptr(), c"&e3".as_ptr(), e3.prev, &&raw mut e3);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        54,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e4.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e4.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        55,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e4.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e4.prev,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        56,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Removing middle
        DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::remove::<DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>>(&raw mut e2);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"*e3.next_".as_ptr(),
                c"e1".as_ptr(),
                e3.next,
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        60,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e2.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e2.prev,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        61,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e2.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e2.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        62,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                *mut *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                *mut *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            >(
                &raw mut gtest_ar, c"e1.prev_".as_ptr(), c"&e3.next_".as_ptr(), &raw const e1.prev, &&raw mut e3.next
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        63,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            >(&raw mut gtest_ar, c"*e1.prev_".as_ptr(), c"&e1".as_ptr(), e1.prev, &&raw mut e1);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        64,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Removing back
        DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::remove::<DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>>(&raw mut e1);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e3.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        68,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e1.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.prev,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        69,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e1.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        70,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**(list.begin())".as_ptr(),
                c"e3".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                >::deref(&mut DoublyThreadedList::<
                    *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                >::begin(&raw const list)),
                &raw const e3,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Removing only item
        DoublyThreadedList::<
            *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
        >::remove::<DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>>(&raw mut e3);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e3.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.prev,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        75,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestBasicTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e3.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        76,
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
                    assertion_result: AssertionResult::from_bool(DoublyThreadedList::<
                        *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
                        DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                    >::empty::<
                        DoublyThreadedListTraits<*mut DoublyThreadedListTestBasicTestTestTestBodyElem>,
                    >(&raw const list)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/doubly-threaded-list-unittest.cc"),
                        77,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.empty()".as_ptr(),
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DoublyThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"BasicTest".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 14)).0, get_type_id_doubly_threaded_list_test(), SuiteApiResolver::<DoublyThreadedListTest>::get_set_up_case_or_suite(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(), 14), SuiteApiResolver::<DoublyThreadedListTest>::get_tear_down_case_or_suite(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(), 14), UniquePtrDoublyThreadedListTestBasicTestTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DoublyThreadedListTestBasicTestTest>, UniquePtrDoublyThreadedListTestBasicTestTest>(TestFactoryImpl::<DoublyThreadedListTestBasicTestTest>::new_doubly_threaded_list_test_basic_test_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestBasicTestTestTestBodyElem {
    pub val: i32,
    pub prev: *mut *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
    pub next: *mut DoublyThreadedListTestBasicTestTestTestBodyElem,
}

impl DoublyThreadedListTestBasicTestTestTestBodyElem {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).val == (*other).val && (*this).prev == (*other).prev && (*this).next == (*other).next
    }

    /// Defining getters required by the default DoublyThreadedListTraits.
    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut *mut *mut Self { &raw mut (*this).prev }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }
}

impl DoublyThreadedListTestBasicTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoublyThreadedListTest::construct(this as *mut DoublyThreadedListTest);
        *(this as *mut *const rt::Table) = rt::table!(DOUBLY_THREADED_LIST_TEST_BASIC_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DoublyThreadedListTest::destroy(this as *mut DoublyThreadedListTest); }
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
    type_info: std::ptr::null(),
    slots: DoublyThreadedListTestBasicTestTestVtable {
        destroy: DoublyThreadedListTestBasicTestTest::destroy,
        delete: |p0| unsafe {
            DoublyThreadedListTestBasicTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoublyThreadedListTestBasicTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(DoublyThreadedListTestBasicTestTestTestBodyElem as Eq: eq(this: *const Self, other: *const Self) -> bool = Self::eq);
rt::forward!(DoublyThreadedListTestBasicTestTestTestBodyElem as Prev: prev(this: *mut Self) -> *mut *mut *mut DoublyThreadedListTestBasicTestTestTestBodyElem = Self::prev);
rt::forward!(DoublyThreadedListTestBasicTestTestTestBodyElem as Next: next(this: *mut Self) -> *mut *mut DoublyThreadedListTestBasicTestTestTestBodyElem = Self::next);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestIteratorTestTest {
    pub base: DoublyThreadedListTest,
}

impl DoublyThreadedListTestIteratorTestTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut list = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::new();
        let mut e1 = DoublyThreadedListTestIteratorTestTestTestBodyElem {
            val: 1,
            prev: std::ptr::null_mut::<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>(),
            next: std::ptr::null_mut::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(),
        };
        let mut e2 = DoublyThreadedListTestIteratorTestTestTestBodyElem {
            val: 1,
            prev: std::ptr::null_mut::<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>(),
            next: std::ptr::null_mut::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(),
        };
        let mut e3 = DoublyThreadedListTestIteratorTestTestTestBodyElem {
            val: 1,
            prev: std::ptr::null_mut::<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>(),
            next: std::ptr::null_mut::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(),
        };
        let mut e4 = DoublyThreadedListTestIteratorTestTestTestBodyElem {
            val: 1,
            prev: std::ptr::null_mut::<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>(),
            next: std::ptr::null_mut::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(),
        };
        DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::push_front::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(
            &raw mut list,
            &raw mut e1,
        );
        DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::push_front::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(
            &raw mut list,
            &raw mut e2,
        );
        DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::push_front::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(
            &raw mut list,
            &raw mut e3,
        );
        DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::push_front::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(
            &raw mut list,
            &raw mut e4,
        );
        let mut count: i32 = 0;
        let mut begin = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::begin(&raw const list);
        let end = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::end(&raw const list);
        while !DoublyThreadedListIterator::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::eq(&raw mut begin, end)
        {
            count = count.wrapping_add(1);
            DoublyThreadedListIterator::<
                *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
            >::inc::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(
                &raw mut begin
            );
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<i32, i32>(&raw mut gtest_ar, c"count".as_ptr(), c"4".as_ptr(), &raw const count, &4);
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        // Iterating and checking that all items are where they should be
        let mut it = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::begin(&raw const list);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e4".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                >::deref(&raw mut it),
                &raw const e4,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        115,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DoublyThreadedListIterator::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::inc::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(&raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e3".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                >::deref(&raw mut it),
                &raw const e3,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        117,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DoublyThreadedListIterator::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::inc::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(&raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e2".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                >::deref(&raw mut it),
                &raw const e2,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        119,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DoublyThreadedListIterator::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::inc::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(&raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e1".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                >::deref(&raw mut it),
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        121,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DoublyThreadedListIterator::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::inc::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(&raw mut it);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!DoublyThreadedListIterator::<
                        *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                        DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                    >::eq(
                        &raw mut it,
                        DoublyThreadedList::<
                            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                        >::end(&raw const list)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/doubly-threaded-list-unittest.cc"),
                        123,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"it != list.end()".as_ptr(),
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
        // Removing with the iterator
        it = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::begin(&raw const list);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e4".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                >::deref(&raw mut it),
                &raw const e4,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        127,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        it = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::remove_at::<
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >(&raw mut list, &raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e3".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                >::deref(&raw mut it),
                &raw const e3,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        129,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        DoublyThreadedListIterator::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::inc::<DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>>(&raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e2".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                >::deref(&raw mut it),
                &raw const e2,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        131,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        it = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::remove_at::<
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >(&raw mut list, &raw mut it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"**it".as_ptr(),
                c"e1".as_ptr(),
                DoublyThreadedListIterator::<
                    *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                    DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                >::deref(&raw mut it),
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        133,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_4::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"*e3.next_".as_ptr(),
                c"e1".as_ptr(),
                e3.next,
                &raw const e1,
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        134,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        it = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::remove_at::<
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >(&raw mut list, &raw mut it);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(!DoublyThreadedListIterator::<
                        *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                        DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                    >::eq(
                        &raw mut it,
                        DoublyThreadedList::<
                            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                        >::end(&raw const list)
                    )),
                    expected_result: false
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/doubly-threaded-list-unittest.cc"),
                        136,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"it != list.end()".as_ptr(),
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
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e3.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        137,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        it = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::begin(&raw const list);
        it = DoublyThreadedList::<
            *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >::remove_at::<
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
            DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
        >(&raw mut list, &raw mut it);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(DoublyThreadedList::<
                        *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
                        DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                    >::empty::<
                        DoublyThreadedListTraits<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>,
                    >(&raw const list)),
                    expected_result: true
                }
            );
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t, Message);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/base/doubly-threaded-list-unittest.cc"),
                        141,
                        string::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.empty()".as_ptr(),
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
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e1.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        142,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e2.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e2.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        143,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e3.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        144,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e4.next_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e4.next,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        145,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e1.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e1.prev,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        146,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e2.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e2.prev,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        147,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e3.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e3.prev,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        148,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<*mut DoublyThreadedListTestIteratorTestTestTestBodyElem>(
                &raw mut gtest_ar,
                c"e4.prev_".as_ptr(),
                c"nullptr".as_ptr(),
                &raw const e4.prev,
                &std::ptr::null_mut::<rt::c_void>(),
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
                        c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(),
                        149,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DOUBLY_THREADED_LIST_TEST_ITERATOR_TEST_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_doubly_threaded_list_test_iterator_test_test_test_info() {
    *DOUBLY_THREADED_LIST_TEST_ITERATOR_TEST_TEST_TEST_INFO.start() = {
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"DoublyThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"IteratorTest".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 80)).0, get_type_id_doubly_threaded_list_test(), SuiteApiResolver::<DoublyThreadedListTest>::get_set_up_case_or_suite(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(), 80), SuiteApiResolver::<DoublyThreadedListTest>::get_tear_down_case_or_suite(c"../../test/unittests/base/doubly-threaded-list-unittest.cc".as_ptr(), 80), UniquePtrDoublyThreadedListTestIteratorTestTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<DoublyThreadedListTestIteratorTestTest>, UniquePtrDoublyThreadedListTestIteratorTestTest>(TestFactoryImpl::<DoublyThreadedListTestIteratorTestTest>::new_doubly_threaded_list_test_iterator_test_test())).0) as *mut TestFactoryBase)
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoublyThreadedListTestIteratorTestTestTestBodyElem {
    pub val: i32,
    pub prev: *mut *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
    pub next: *mut DoublyThreadedListTestIteratorTestTestTestBodyElem,
}

impl DoublyThreadedListTestIteratorTestTestTestBodyElem {
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).val == (*other).val && (*this).prev == (*other).prev && (*this).next == (*other).next
    }

    /// Defining getters required by the default DoublyThreadedListTraits.
    #[inline]
    pub unsafe fn prev(this: *mut Self) -> *mut *mut *mut Self { &raw mut (*this).prev }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }
}

impl DoublyThreadedListTestIteratorTestTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DoublyThreadedListTest::construct(this as *mut DoublyThreadedListTest);
        *(this as *mut *const rt::Table) = rt::table!(DOUBLY_THREADED_LIST_TEST_ITERATOR_TEST_TEST_VTABLE);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DoublyThreadedListTest::destroy(this as *mut DoublyThreadedListTest); }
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
    type_info: std::ptr::null(),
    slots: DoublyThreadedListTestIteratorTestTestVtable {
        destroy: DoublyThreadedListTestIteratorTestTest::destroy,
        delete: |p0| unsafe {
            DoublyThreadedListTestIteratorTestTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DoublyThreadedListTestIteratorTestTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

rt::forward!(DoublyThreadedListTestIteratorTestTestTestBodyElem as Eq: eq(this: *const Self, other: *const Self) -> bool = Self::eq);
rt::forward!(DoublyThreadedListTestIteratorTestTestTestBodyElem as Prev: prev(this: *mut Self) -> *mut *mut *mut DoublyThreadedListTestIteratorTestTestTestBodyElem = Self::prev);
rt::forward!(DoublyThreadedListTestIteratorTestTestTestBodyElem as Next: next(this: *mut Self) -> *mut *mut DoublyThreadedListTestIteratorTestTestTestBodyElem = Self::next);
