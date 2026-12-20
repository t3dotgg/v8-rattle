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
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::heap::list::{List, ListNode, ListNode_2};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_false,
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
    pub unsafe fn list_node_mut(this: *mut Self) -> *mut ListNode<Self> { &raw mut (*this).list_node }

    #[inline]
    pub unsafe fn list_node(this: *const Self) -> *const ListNode<Self> { &raw const (*this).list_node }
}

rt::forward!(TestChunk as ListNode_2: list_node(this: *mut Self) -> *mut ListNode<TestChunk> = Self::list_node_mut);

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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        21,
                        string::to_string_view({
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
        expect_false!(
            List::<TestChunk>::empty(&raw const list),
            c"../../test/unittests/heap/list-unittest.cc",
            c"list.Empty()"
        );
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        27,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        29,
                        string::to_string_view({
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"List".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InsertAtTailAndRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                19,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                19,
            ),
            UniquePtrListInsertAtTailAndRemoveTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ListInsertAtTailAndRemoveTest>,
                    UniquePtrListInsertAtTailAndRemoveTest,
                >(
                    TestFactoryImpl::<ListInsertAtTailAndRemoveTest>::new_list_insert_at_tail_and_remove_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ListInsertAtTailAndRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIST_INSERT_AT_TAIL_AND_REMOVE_TEST_VTABLE);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        35,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        39,
                        string::to_string_view({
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        42,
                        string::to_string_view({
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"List".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"InsertAtHeadAndRemove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                33,
            ))
            .0,
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrListInsertAtHeadAndRemoveTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<ListInsertAtHeadAndRemoveTest>,
                    UniquePtrListInsertAtHeadAndRemoveTest,
                >(
                    TestFactoryImpl::<ListInsertAtHeadAndRemoveTest>::new_list_insert_at_head_and_remove_test(),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl ListInsertAtHeadAndRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIST_INSERT_AT_HEAD_AND_REMOVE_TEST_VTABLE);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        48,
                        string::to_string_view({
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
                    &List::<TestChunk>::back_mut(&raw mut list),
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
                    &List::<TestChunk>::back_mut(&raw mut list),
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        65,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"List".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InsertMultipleAtTailAndRemoveFromTail".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 46)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), 46), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), 46), UniquePtrListInsertMultipleAtTailAndRemoveFromTailTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ListInsertMultipleAtTailAndRemoveFromTailTest>, UniquePtrListInsertMultipleAtTailAndRemoveFromTailTest>(TestFactoryImpl::<ListInsertMultipleAtTailAndRemoveFromTailTest>::new_list_insert_multiple_at_tail_and_remove_from_tail_test())).0) as *mut TestFactoryBase)
    };
}

impl ListInsertMultipleAtTailAndRemoveFromTailTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_TAIL_TEST_VTABLE);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        71,
                        string::to_string_view({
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
                    &List::<TestChunk>::front_mut(&raw mut list),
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
                    &List::<TestChunk>::front_mut(&raw mut list),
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        87,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"List".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InsertMultipleAtHeadAndRemoveFromHead".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 69)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), 69), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), 69), UniquePtrListInsertMultipleAtHeadAndRemoveFromHeadTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ListInsertMultipleAtHeadAndRemoveFromHeadTest>, UniquePtrListInsertMultipleAtHeadAndRemoveFromHeadTest>(TestFactoryImpl::<ListInsertMultipleAtHeadAndRemoveFromHeadTest>::new_list_insert_multiple_at_head_and_remove_from_head_test())).0) as *mut TestFactoryBase)
    };
}

impl ListInsertMultipleAtHeadAndRemoveFromHeadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIST_INSERT_MULTIPLE_AT_HEAD_AND_REMOVE_FROM_HEAD_TEST_VTABLE);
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        93,
                        string::to_string_view({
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
                    &List::<TestChunk>::back_mut(&raw mut list),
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
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, AssertHelper);
                    Message::construct(t.p());
                    let a = t.live() as *const Message;
                    AssertHelper::construct_string_view(
                        t_3.p(),
                        TestPartResultType::NonFatalFailure,
                        string_view::of(c"../../test/unittests/heap/list-unittest.cc"),
                        110,
                        string::to_string_view({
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"List".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"InsertMultipleAtTailAndRemoveFromMiddle".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 91)).0, get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), 91), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".as_ptr(), 91), UniquePtrListInsertMultipleAtTailAndRemoveFromMiddleTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<ListInsertMultipleAtTailAndRemoveFromMiddleTest>, UniquePtrListInsertMultipleAtTailAndRemoveFromMiddleTest>(TestFactoryImpl::<ListInsertMultipleAtTailAndRemoveFromMiddleTest>::new_list_insert_multiple_at_tail_and_remove_from_middle_test())).0) as *mut TestFactoryBase)
    };
}

impl ListInsertMultipleAtTailAndRemoveFromMiddleTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = rt::table!(LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_MIDDLE_TEST_VTABLE);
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
