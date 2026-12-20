// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/list-unittest.cc

use crate::lib::memory::{
    UniquePtrListInsertAtHeadAndRemoveTest, UniquePtrListInsertAtTailAndRemoveTest,
    UniquePtrListInsertMultipleAtHeadAndRemoveFromHeadTest, UniquePtrListInsertMultipleAtTailAndRemoveFromMiddleTest,
    UniquePtrListInsertMultipleAtTailAndRemoveFromTailTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::heap::mutable_page;
use crate::src::heap::list::{List, ListNode};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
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
pub struct TestChunk {
    pub list_node: ListNode<TestChunk>,
}

impl TestChunk {
    #[inline]
    pub unsafe fn new() -> Self { Self { list_node: ListNode::<Self>::new() } }

    #[inline]
    pub unsafe fn list_node(this: *mut Self) -> *mut ListNode<Self> { &raw mut (*this).list_node }

    #[inline]
    pub unsafe fn list_node_const(this: *const Self) -> *const ListNode<Self> { &raw const (*this).list_node }
}

impl mutable_page::ListNode for TestChunk {
    #[inline(always)]
    unsafe fn list_node(this: *mut Self) -> *mut ListNode<TestChunk> { TestChunk::list_node(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertAtTailAndRemoveTest {
    pub base: Test,
}

impl ListInsertAtTailAndRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut list = List::<TestChunk>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        21,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        22,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut t1 = TestChunk::new();
        List::<TestChunk>::push_back(&raw mut list, &raw mut t1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        25,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &1,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        26,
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
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::contains(
                        &raw const list,
                        &raw const t1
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        27,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Contains(&t1)".as_ptr(),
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
        List::<TestChunk>::remove(&raw mut list, &raw mut t1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        29,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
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
        rt::temp!(t_4, UniquePtrListInsertAtTailAndRemoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"List".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertAtTailAndRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                19,
            ),
            UniquePtrListInsertAtTailAndRemoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ListInsertAtTailAndRemoveTest>>(
                    TestFactoryImplVtable::<ListInsertAtTailAndRemoveTest>::new_list_insert_at_tail_and_remove_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ListInsertAtTailAndRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LIST_INSERT_AT_TAIL_AND_REMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertAtTailAndRemoveTestVtable {
    pub destroy: unsafe fn(*mut ListInsertAtTailAndRemoveTest),
    pub delete: unsafe fn(*mut ListInsertAtTailAndRemoveTest),
    pub set_up: unsafe fn(*mut ListInsertAtTailAndRemoveTest),
    pub tear_down: unsafe fn(*mut ListInsertAtTailAndRemoveTest),
    pub test_body: unsafe fn(*mut ListInsertAtTailAndRemoveTest),
    pub setup: unsafe fn(*mut ListInsertAtTailAndRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIST_INSERT_AT_TAIL_AND_REMOVE_TEST_VTABLE: rt::Const<(rt::VTable<ListInsertAtTailAndRemoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ListInsertAtTailAndRemoveTestVtable {
            destroy: ListInsertAtTailAndRemoveTest::destroy,
            delete: |p0| unsafe {
                ListInsertAtTailAndRemoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ListInsertAtTailAndRemoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertAtHeadAndRemoveTest {
    pub base: Test,
}

impl ListInsertAtHeadAndRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut list = List::<TestChunk>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        35,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        36,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut t1 = TestChunk::new();
        List::<TestChunk>::push_front(&raw mut list, &raw mut t1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        39,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &1,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        40,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        List::<TestChunk>::remove(&raw mut list, &raw mut t1);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        42,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        43,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LIST_INSERT_AT_HEAD_AND_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_list_insert_at_head_and_remove_test_test_info() {
    *LIST_INSERT_AT_HEAD_AND_REMOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrListInsertAtHeadAndRemoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"List".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertAtHeadAndRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrListInsertAtHeadAndRemoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ListInsertAtHeadAndRemoveTest>>(
                    TestFactoryImplVtable::<ListInsertAtHeadAndRemoveTest>::new_list_insert_at_head_and_remove_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ListInsertAtHeadAndRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const LIST_INSERT_AT_HEAD_AND_REMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertAtHeadAndRemoveTestVtable {
    pub destroy: unsafe fn(*mut ListInsertAtHeadAndRemoveTest),
    pub delete: unsafe fn(*mut ListInsertAtHeadAndRemoveTest),
    pub set_up: unsafe fn(*mut ListInsertAtHeadAndRemoveTest),
    pub tear_down: unsafe fn(*mut ListInsertAtHeadAndRemoveTest),
    pub test_body: unsafe fn(*mut ListInsertAtHeadAndRemoveTest),
    pub setup: unsafe fn(*mut ListInsertAtHeadAndRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIST_INSERT_AT_HEAD_AND_REMOVE_TEST_VTABLE: rt::Const<(rt::VTable<ListInsertAtHeadAndRemoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ListInsertAtHeadAndRemoveTestVtable {
            destroy: ListInsertAtHeadAndRemoveTest::destroy,
            delete: |p0| unsafe {
                ListInsertAtHeadAndRemoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: ListInsertAtHeadAndRemoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertMultipleAtTailAndRemoveFromTailTest {
    pub base: Test,
}

impl ListInsertMultipleAtTailAndRemoveFromTailTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut list = List::<TestChunk>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        48,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        49,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let size: usize = 10;
        rt::local!(chunks, [TestChunk; 10]);
        rt::construct_array(chunks as *mut TestChunk, rt::len(chunks), |e_8| *e_8 = TestChunk::new());
        for i in 0..size {
            List::<TestChunk>::push_back(&raw mut list, (chunks as *mut TestChunk).add(i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut TestChunk, *mut TestChunk>(
                    &raw mut gtest_ar,
                    c"list.back()".as_ptr(),
                    c"&chunks[i]".as_ptr(),
                    &List::<TestChunk>::back(&raw mut list),
                    &(chunks as *mut TestChunk).add(i),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            54,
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
                    c"i + 1".as_ptr(),
                    c"list.size()".as_ptr(),
                    &(i + 1),
                    &List::<TestChunk>::size(&raw const list),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            55,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"list.size()".as_ptr(),
                &raw const size,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        57,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i = size - 1;
        while i > 0 {
            List::<TestChunk>::remove(&raw mut list, (chunks as *mut TestChunk).add(i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut TestChunk, *mut TestChunk>(
                    &raw mut gtest_ar,
                    c"list.back()".as_ptr(),
                    c"&chunks[i - 1]".as_ptr(),
                    &List::<TestChunk>::back(&raw mut list),
                    &(chunks as *mut TestChunk).add(i.wrapping_sub(1)),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            60,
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
                    c"i".as_ptr(),
                    c"list.size()".as_ptr(),
                    &raw const i,
                    &List::<TestChunk>::size(&raw const list),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            61,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_sub(1);
        }
        List::<TestChunk>::remove(&raw mut list, &raw mut (*chunks)[0]);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        65,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        66,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_TAIL_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_list_insert_multiple_at_tail_and_remove_from_tail_test_test_info() {
    *LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_TAIL_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrListInsertMultipleAtTailAndRemoveFromTailTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"List".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertMultipleAtTailAndRemoveFromTail".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrListInsertMultipleAtTailAndRemoveFromTailTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ListInsertMultipleAtTailAndRemoveFromTailTest>>(TestFactoryImplVtable::<ListInsertMultipleAtTailAndRemoveFromTailTest>::new_list_insert_multiple_at_tail_and_remove_from_tail_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ListInsertMultipleAtTailAndRemoveFromTailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_TAIL_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertMultipleAtTailAndRemoveFromTailTestVtable {
    pub destroy: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromTailTest),
    pub delete: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromTailTest),
    pub set_up: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromTailTest),
    pub tear_down: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromTailTest),
    pub test_body: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromTailTest),
    pub setup: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromTailTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_TAIL_TEST_VTABLE: rt::Const<(
    rt::VTable<ListInsertMultipleAtTailAndRemoveFromTailTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ListInsertMultipleAtTailAndRemoveFromTailTestVtable {
        destroy: ListInsertMultipleAtTailAndRemoveFromTailTest::destroy,
        delete: |p0| unsafe {
            ListInsertMultipleAtTailAndRemoveFromTailTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ListInsertMultipleAtTailAndRemoveFromTailTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertMultipleAtHeadAndRemoveFromHeadTest {
    pub base: Test,
}

impl ListInsertMultipleAtHeadAndRemoveFromHeadTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut list = List::<TestChunk>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        71,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        72,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let size: usize = 10;
        rt::local!(chunks, [TestChunk; 10]);
        rt::construct_array(chunks as *mut TestChunk, rt::len(chunks), |e_8| *e_8 = TestChunk::new());
        for i in 0..size {
            List::<TestChunk>::push_front(&raw mut list, (chunks as *mut TestChunk).add(i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut TestChunk, *mut TestChunk>(
                    &raw mut gtest_ar,
                    c"list.front()".as_ptr(),
                    c"&chunks[i]".as_ptr(),
                    &List::<TestChunk>::front(&raw mut list),
                    &(chunks as *mut TestChunk).add(i),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            77,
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
                    c"i + 1".as_ptr(),
                    c"list.size()".as_ptr(),
                    &(i + 1),
                    &List::<TestChunk>::size(&raw const list),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            78,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"list.size()".as_ptr(),
                &raw const size,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i = size - 1;
        while i > 0 {
            List::<TestChunk>::remove(&raw mut list, (chunks as *mut TestChunk).add(i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut TestChunk, *mut TestChunk>(
                    &raw mut gtest_ar,
                    c"list.front()".as_ptr(),
                    c"&chunks[i - 1]".as_ptr(),
                    &List::<TestChunk>::front(&raw mut list),
                    &(chunks as *mut TestChunk).add(i.wrapping_sub(1)),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            83,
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
                    c"i".as_ptr(),
                    c"list.size()".as_ptr(),
                    &raw const i,
                    &List::<TestChunk>::size(&raw const list),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            84,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_sub(1);
        }
        List::<TestChunk>::remove(&raw mut list, &raw mut (*chunks)[0]);
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        87,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        88,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LIST_INSERT_MULTIPLE_AT_HEAD_AND_REMOVE_FROM_HEAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_list_insert_multiple_at_head_and_remove_from_head_test_test_info() {
    *LIST_INSERT_MULTIPLE_AT_HEAD_AND_REMOVE_FROM_HEAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrListInsertMultipleAtHeadAndRemoveFromHeadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"List".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertMultipleAtHeadAndRemoveFromHead".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    69,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                69,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                69,
            ),
            UniquePtrListInsertMultipleAtHeadAndRemoveFromHeadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ListInsertMultipleAtHeadAndRemoveFromHeadTest>>(TestFactoryImplVtable::<ListInsertMultipleAtHeadAndRemoveFromHeadTest>::new_list_insert_multiple_at_head_and_remove_from_head_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ListInsertMultipleAtHeadAndRemoveFromHeadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LIST_INSERT_MULTIPLE_AT_HEAD_AND_REMOVE_FROM_HEAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertMultipleAtHeadAndRemoveFromHeadTestVtable {
    pub destroy: unsafe fn(*mut ListInsertMultipleAtHeadAndRemoveFromHeadTest),
    pub delete: unsafe fn(*mut ListInsertMultipleAtHeadAndRemoveFromHeadTest),
    pub set_up: unsafe fn(*mut ListInsertMultipleAtHeadAndRemoveFromHeadTest),
    pub tear_down: unsafe fn(*mut ListInsertMultipleAtHeadAndRemoveFromHeadTest),
    pub test_body: unsafe fn(*mut ListInsertMultipleAtHeadAndRemoveFromHeadTest),
    pub setup: unsafe fn(*mut ListInsertMultipleAtHeadAndRemoveFromHeadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIST_INSERT_MULTIPLE_AT_HEAD_AND_REMOVE_FROM_HEAD_TEST_VTABLE: rt::Const<(
    rt::VTable<ListInsertMultipleAtHeadAndRemoveFromHeadTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ListInsertMultipleAtHeadAndRemoveFromHeadTestVtable {
        destroy: ListInsertMultipleAtHeadAndRemoveFromHeadTest::destroy,
        delete: |p0| unsafe {
            ListInsertMultipleAtHeadAndRemoveFromHeadTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ListInsertMultipleAtHeadAndRemoveFromHeadTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertMultipleAtTailAndRemoveFromMiddleTest {
    pub base: Test,
}

impl ListInsertMultipleAtTailAndRemoveFromMiddleTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut list = List::<TestChunk>::new();
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        93,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        94,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let size: usize = 10;
        rt::local!(chunks, [TestChunk; 10]);
        rt::construct_array(chunks as *mut TestChunk, rt::len(chunks), |e_8| *e_8 = TestChunk::new());
        for i in 0..size {
            List::<TestChunk>::push_back(&raw mut list, (chunks as *mut TestChunk).add(i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut TestChunk, *mut TestChunk>(
                    &raw mut gtest_ar,
                    c"list.back()".as_ptr(),
                    c"&chunks[i]".as_ptr(),
                    &List::<TestChunk>::back(&raw mut list),
                    &(chunks as *mut TestChunk).add(i),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            99,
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
                    c"i + 1".as_ptr(),
                    c"list.size()".as_ptr(),
                    &(i + 1),
                    &List::<TestChunk>::size(&raw const list),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            100,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<usize, usize>(
                &raw mut gtest_ar,
                c"kSize".as_ptr(),
                c"list.size()".as_ptr(),
                &raw const size,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut i = size / 2 - 1;
        let mut j = size / 2;
        while j < size {
            List::<TestChunk>::remove(&raw mut list, (chunks as *mut TestChunk).add(i));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"i * 2 + 1".as_ptr(),
                    c"list.size()".as_ptr(),
                    &i.wrapping_mul(2).wrapping_add(1),
                    &List::<TestChunk>::size(&raw const list),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            106,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            List::<TestChunk>::remove(&raw mut list, (chunks as *mut TestChunk).add(j));
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<usize, usize>(
                    &raw mut gtest_ar,
                    c"i * 2".as_ptr(),
                    c"list.size()".as_ptr(),
                    &i.wrapping_mul(2),
                    &List::<TestChunk>::size(&raw const list),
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
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            108,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i = i.wrapping_sub(1);
            j += 1;
        }
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(List::<TestChunk>::empty(&raw const list)),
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
                            __data: c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            __size: 42,
                            _of: std::marker::PhantomData,
                        },
                        110,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Empty()".as_ptr(),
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
                c"list.size()".as_ptr(),
                &0,
                &List::<TestChunk>::size(&raw const list),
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
                        c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                        111,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_MIDDLE_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_list_insert_multiple_at_tail_and_remove_from_middle_test_test_info() {
    *LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_MIDDLE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrListInsertMultipleAtTailAndRemoveFromMiddleTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"List".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"InsertMultipleAtTailAndRemoveFromMiddle".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrListInsertMultipleAtTailAndRemoveFromMiddleTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ListInsertMultipleAtTailAndRemoveFromMiddleTest>>(TestFactoryImplVtable::<ListInsertMultipleAtTailAndRemoveFromMiddleTest>::new_list_insert_multiple_at_tail_and_remove_from_middle_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ListInsertMultipleAtTailAndRemoveFromMiddleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr =
            &raw const LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_MIDDLE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertMultipleAtTailAndRemoveFromMiddleTestVtable {
    pub destroy: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromMiddleTest),
    pub delete: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromMiddleTest),
    pub set_up: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromMiddleTest),
    pub tear_down: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromMiddleTest),
    pub test_body: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromMiddleTest),
    pub setup: unsafe fn(*mut ListInsertMultipleAtTailAndRemoveFromMiddleTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_MIDDLE_TEST_VTABLE: rt::Const<(
    rt::VTable<ListInsertMultipleAtTailAndRemoveFromMiddleTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ListInsertMultipleAtTailAndRemoveFromMiddleTestVtable {
        destroy: ListInsertMultipleAtTailAndRemoveFromMiddleTest::destroy,
        delete: |p0| unsafe {
            ListInsertMultipleAtTailAndRemoveFromMiddleTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: ListInsertMultipleAtTailAndRemoveFromMiddleTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
