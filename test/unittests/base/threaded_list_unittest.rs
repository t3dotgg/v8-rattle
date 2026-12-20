// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/threaded-list-unittest.cc

use crate::lib::memory::{
    UniquePtrThreadedListTestAddFrontTest, UniquePtrThreadedListTestAddTest,
    UniquePtrThreadedListTestAppendOutOfScopeTest, UniquePtrThreadedListTestAppendTest,
    UniquePtrThreadedListTestClearTest, UniquePtrThreadedListTestConstIterCompTest,
    UniquePtrThreadedListTestDropHeadTest, UniquePtrThreadedListTestIterCompTest,
    UniquePtrThreadedListTestMoveAssignTest, UniquePtrThreadedListTestMoveCtorTest,
    UniquePtrThreadedListTestPrependTest, UniquePtrThreadedListTestRemoveAtTest, UniquePtrThreadedListTestRemoveTest,
    UniquePtrThreadedListTestRewindTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::ast::ast::{Next, Next_2};
use crate::src::base::logging::{check, check_eq, check_ne, check_null, cmp_eq_impl_i32_usize, cmp_eq_impl_ptr_2, v8_fatal};
use crate::src::base::threaded_list::{
    ThreadedListBase, ThreadedListBaseConstIterator, ThreadedListBaseIterator, ThreadedListBaseThreadedListTestNode,
};
use crate::test_::unittests::copies::lib::iterator::advance;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_threaded_list_base_iterator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_threaded_list_test;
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
    get_bool_assertion_failure_message, make_and_register_test_info,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestNode {
    pub next: *mut ThreadedListTestNode,
    pub other_next: *mut ThreadedListTestNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherTraits {
    pub _empty: u8,
}

impl OtherTraits {
    #[inline]
    pub unsafe fn next(t: *mut ThreadedListTestNode) -> *mut *mut ThreadedListTestNode {
        ThreadedListTestNode::other_next(t)
    }
}

impl ThreadedListTestNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { next: std::ptr::null_mut::<Self>(), other_next: std::ptr::null_mut::<Self>() }
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next }

    #[inline]
    pub unsafe fn other_next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).other_next }
}

impl Next_2 for ThreadedListTestNode {
    #[inline(always)]
    unsafe fn next(this: *mut Self) -> *mut *mut ThreadedListTestNode { ThreadedListTestNode::next(this) }
}

impl Next<ThreadedListTestNode> for OtherTraits {
    #[inline(always)]
    unsafe fn next(t: *mut ThreadedListTestNode) -> *mut *mut ThreadedListTestNode { OtherTraits::next(t) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest {
    pub base: Test,
    pub nodes: [ThreadedListTestNode; ThreadedListTest::INIT_NODES],
    pub list: ThreadedListBase<ThreadedListTestNode, OtherTraits>,
    pub normal_next_list: ThreadedListBaseThreadedListTestNode,
    pub extra_test_list: ThreadedListBase<ThreadedListTestNode, OtherTraits>,
    pub normal_extra_test_list: ThreadedListBaseThreadedListTestNode,
    pub extra_test_node_0: ThreadedListTestNode,
    pub extra_test_node_1: ThreadedListTestNode,
    pub extra_test_node_2: ThreadedListTestNode,
}

impl ThreadedListTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Test::destroy(this as *mut Test); }

    pub const INIT_NODES: usize = 5;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Test::construct(this as *mut Test);
        (*this).base.vptr = &raw const THREADED_LIST_TEST_VTABLE.0.0.slots as *const rt::Table;
        rt::construct_array(
            &raw mut (*this).nodes as *mut ThreadedListTestNode,
            rt::len(&raw const (*this).nodes),
            |e_1| *e_1 = ThreadedListTestNode::new(),
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct(&raw mut (*this).list);
        ThreadedListBaseThreadedListTestNode::construct(&raw mut (*this).normal_next_list);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct(&raw mut (*this).extra_test_list);
        ThreadedListBaseThreadedListTestNode::construct(&raw mut (*this).normal_extra_test_list);
        (*this).extra_test_node_0 = ThreadedListTestNode::new();
        (*this).extra_test_node_1 = ThreadedListTestNode::new();
        (*this).extra_test_node_2 = ThreadedListTestNode::new();
    }

    #[inline]
    pub unsafe fn set_up(this: *mut Self) {
        for i in 0..Self::INIT_NODES {
            *(&raw mut (*this).nodes as *mut ThreadedListTestNode).add(i) = ThreadedListTestNode::new();
        }
        for i in 0..Self::INIT_NODES {
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add(
                &raw mut (*this).list,
                (&raw mut (*this).nodes as *mut ThreadedListTestNode).add(i),
            );
            ThreadedListBaseThreadedListTestNode::add(
                &raw mut (*this).normal_next_list,
                (&raw mut (*this).nodes as *mut ThreadedListTestNode).add(i),
            );
        }
        // Verify if setup worked
        check!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).list),
            c"list.Verify()"
        );
        let _cmp = cmp_eq_impl_i32_usize(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).list),
            Self::INIT_NODES,
        );
        rt::check!(_cmp, v8_fatal, c"list.LengthForTest() == INIT_NODES");
        check!(
            ThreadedListBaseThreadedListTestNode::verify(&raw const (*this).normal_next_list),
            c"normal_next_list.Verify()"
        );
        let _cmp = cmp_eq_impl_i32_usize(
            ThreadedListBaseThreadedListTestNode::length_for_test(&raw mut (*this).normal_next_list),
            Self::INIT_NODES,
        );
        rt::check!(_cmp, v8_fatal, c"normal_next_list.LengthForTest() == INIT_NODES");
        (*this).extra_test_node_0 = ThreadedListTestNode::new();
        (*this).extra_test_node_1 = ThreadedListTestNode::new();
        (*this).extra_test_node_2 = ThreadedListTestNode::new();
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add(
            &raw mut (*this).extra_test_list,
            &raw mut (*this).extra_test_node_0,
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add(
            &raw mut (*this).extra_test_list,
            &raw mut (*this).extra_test_node_1,
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add(
            &raw mut (*this).extra_test_list,
            &raw mut (*this).extra_test_node_2,
        );
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).extra_test_list),
            3,
            c"extra_test_list.LengthForTest() == 3"
        );
        check!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).extra_test_list),
            c"extra_test_list.Verify()"
        );
        ThreadedListBaseThreadedListTestNode::add(
            &raw mut (*this).normal_extra_test_list,
            &raw mut (*this).extra_test_node_0,
        );
        ThreadedListBaseThreadedListTestNode::add(
            &raw mut (*this).normal_extra_test_list,
            &raw mut (*this).extra_test_node_1,
        );
        ThreadedListBaseThreadedListTestNode::add(
            &raw mut (*this).normal_extra_test_list,
            &raw mut (*this).extra_test_node_2,
        );
        check_eq!(
            ThreadedListBaseThreadedListTestNode::length_for_test(&raw mut (*this).normal_extra_test_list),
            3,
            c"normal_extra_test_list.LengthForTest() == 3"
        );
        check!(
            ThreadedListBaseThreadedListTestNode::verify(&raw const (*this).normal_extra_test_list),
            c"normal_extra_test_list.Verify()"
        );
    }

    #[inline]
    pub unsafe fn tear_down(this: *mut Self) {
        // Check if the normal list threaded through next is still untouched.
        check!(
            ThreadedListBaseThreadedListTestNode::verify(&raw const (*this).normal_next_list),
            c"normal_next_list.Verify()"
        );
        let _cmp = cmp_eq_impl_i32_usize(
            ThreadedListBaseThreadedListTestNode::length_for_test(&raw mut (*this).normal_next_list),
            Self::INIT_NODES,
        );
        rt::check!(_cmp, v8_fatal, c"normal_next_list.LengthForTest() == INIT_NODES");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBaseThreadedListTestNode::at_for_test(&raw mut (*this).normal_next_list, 0),
            &raw mut (*this).nodes[0],
        );
        rt::check!(_cmp, v8_fatal, c"normal_next_list.AtForTest(0) == &nodes[0]");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBaseThreadedListTestNode::at_for_test(&raw mut (*this).normal_next_list, 4),
            &raw mut (*this).nodes[4],
        );
        rt::check!(_cmp, v8_fatal, c"normal_next_list.AtForTest(4) == &nodes[4]");
        check!(
            ThreadedListBaseThreadedListTestNode::verify(&raw const (*this).normal_extra_test_list),
            c"normal_extra_test_list.Verify()"
        );
        check_eq!(
            ThreadedListBaseThreadedListTestNode::length_for_test(&raw mut (*this).normal_extra_test_list),
            3,
            c"normal_extra_test_list.LengthForTest() == 3"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBaseThreadedListTestNode::at_for_test(&raw mut (*this).normal_extra_test_list, 0),
            &raw mut (*this).extra_test_node_0,
        );
        rt::check!(_cmp, v8_fatal, c"normal_extra_test_list.AtForTest(0) == &extra_test_node_0");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBaseThreadedListTestNode::at_for_test(&raw mut (*this).normal_extra_test_list, 2),
            &raw mut (*this).extra_test_node_2,
        );
        rt::check!(_cmp, v8_fatal, c"normal_extra_test_list.AtForTest(2) == &extra_test_node_2");
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::clear(&raw mut (*this).list);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::clear(&raw mut (*this).extra_test_list);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTest),
    pub delete: unsafe fn(*mut ThreadedListTest),
    pub set_up: unsafe fn(*mut ThreadedListTest),
    pub tear_down: unsafe fn(*mut ThreadedListTest),
    pub test_body: unsafe fn(*mut ThreadedListTest),
    pub setup: unsafe fn(*mut ThreadedListTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadedListTestVtable {
        destroy: ThreadedListTest::destroy,
        delete: |p0| unsafe {
            ThreadedListTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: ThreadedListTest::set_up,
        tear_down: ThreadedListTest::tear_down,
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAddTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestAddTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            5,
            c"list.LengthForTest() == 5"
        );
        let mut new_node = ThreadedListTestNode::new();
        // Add to existing list
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add(&raw mut (*this).base.list, &raw mut new_node);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            6,
            c"list.LengthForTest() == 6"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 5),
            &raw mut new_node,
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(5) == &new_node");
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::clear(&raw mut (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            0,
            c"list.LengthForTest() == 0"
        );
        new_node = ThreadedListTestNode::new();
        // Add to empty list
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add(&raw mut (*this).base.list, &raw mut new_node);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            1,
            c"list.LengthForTest() == 1"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 0),
            &raw mut new_node,
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(0) == &new_node");
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestAddTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    101,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                101,
            ),
            UniquePtrThreadedListTestAddTest::release({
                *t_4.p() =
                    make_unique::<TestFactoryImplVtable<ThreadedListTestAddTest>>(TestFactoryImplVtable::<
                        ThreadedListTestAddTest,
                    >::new_threaded_list_test_add_test(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestAddTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_ADD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAddTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestAddTest),
    pub delete: unsafe fn(*mut ThreadedListTestAddTest),
    pub set_up: unsafe fn(*mut ThreadedListTestAddTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestAddTest),
    pub test_body: unsafe fn(*mut ThreadedListTestAddTest),
    pub setup: unsafe fn(*mut ThreadedListTestAddTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_ADD_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestAddTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestAddTestVtable {
            destroy: ThreadedListTestAddTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestAddTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestAddTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAddFrontTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestAddFrontTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            5,
            c"list.LengthForTest() == 5"
        );
        let mut new_node = ThreadedListTestNode::new();
        // add_front to existing list
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add_front(&raw mut (*this).base.list, &raw mut new_node);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            6,
            c"list.LengthForTest() == 6"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
            &raw mut new_node,
        );
        rt::check!(_cmp, v8_fatal, c"list.first() == &new_node");
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::clear(&raw mut (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            0,
            c"list.LengthForTest() == 0"
        );
        new_node = ThreadedListTestNode::new();
        // add_front to empty list
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add_front(&raw mut (*this).base.list, &raw mut new_node);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            1,
            c"list.LengthForTest() == 1"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
            &raw mut new_node,
        );
        rt::check!(_cmp, v8_fatal, c"list.first() == &new_node");
    }
}

pub static THREADED_LIST_TEST_ADD_FRONT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_add_front_test_test_info() {
    *THREADED_LIST_TEST_ADD_FRONT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestAddFrontTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AddFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    121,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                121,
            ),
            UniquePtrThreadedListTestAddFrontTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestAddFrontTest>>(
                    TestFactoryImplVtable::<ThreadedListTestAddFrontTest>::new_threaded_list_test_add_front_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestAddFrontTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_ADD_FRONT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAddFrontTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestAddFrontTest),
    pub delete: unsafe fn(*mut ThreadedListTestAddFrontTest),
    pub set_up: unsafe fn(*mut ThreadedListTestAddFrontTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestAddFrontTest),
    pub test_body: unsafe fn(*mut ThreadedListTestAddFrontTest),
    pub setup: unsafe fn(*mut ThreadedListTestAddFrontTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_ADD_FRONT_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestAddFrontTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestAddFrontTestVtable {
            destroy: ThreadedListTestAddFrontTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestAddFrontTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestAddFrontTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestDropHeadTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestDropHeadTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            3,
            c"extra_test_list.LengthForTest() == 3"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.extra_test_list),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, v8_fatal, c"extra_test_list.first() == &extra_test_node_0");
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::drop_head(&raw mut (*this).base.extra_test_list);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.extra_test_list);
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.extra_test_list),
            &raw mut (*this).base.extra_test_node_1,
        );
        rt::check!(_cmp, v8_fatal, c"extra_test_list.first() == &extra_test_node_1");
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            2,
            c"extra_test_list.LengthForTest() == 2"
        );
    }
}

pub static THREADED_LIST_TEST_DROP_HEAD_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_drop_head_test_test_info() {
    *THREADED_LIST_TEST_DROP_HEAD_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestDropHeadTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DropHead".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    141,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                141,
            ),
            UniquePtrThreadedListTestDropHeadTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestDropHeadTest>>(
                    TestFactoryImplVtable::<ThreadedListTestDropHeadTest>::new_threaded_list_test_drop_head_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestDropHeadTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_DROP_HEAD_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestDropHeadTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestDropHeadTest),
    pub delete: unsafe fn(*mut ThreadedListTestDropHeadTest),
    pub set_up: unsafe fn(*mut ThreadedListTestDropHeadTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestDropHeadTest),
    pub test_body: unsafe fn(*mut ThreadedListTestDropHeadTest),
    pub setup: unsafe fn(*mut ThreadedListTestDropHeadTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_DROP_HEAD_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestDropHeadTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestDropHeadTestVtable {
            destroy: ThreadedListTestDropHeadTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestDropHeadTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestDropHeadTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAppendTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestAppendTest {
    pub unsafe fn test_body(this: *mut Self) {
        let initial_extra_list_end =
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::end(&raw mut (*this).base.extra_test_list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            5,
            c"list.LengthForTest() == 5"
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::append(
            &raw mut (*this).base.list,
            &raw mut (*this).base.extra_test_list,
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.extra_test_list);
        check!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::is_empty(&raw const (*this).base.extra_test_list),
            c"extra_test_list.is_empty()"
        );
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            8,
            c"list.LengthForTest() == 8"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 4),
            &raw mut (*this).base.nodes[4],
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(4) == &nodes[4]");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 5),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(5) == &extra_test_node_0");
        let _cmp = cmp_eq_impl_threaded_list_base_iterator(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::end(&raw mut (*this).base.list),
            initial_extra_list_end,
        );
        rt::check!(_cmp, v8_fatal, c"list.end() == initial_extra_list_end");
    }
}

pub static THREADED_LIST_TEST_APPEND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_append_test_test_info() {
    *THREADED_LIST_TEST_APPEND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestAppendTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Append".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    150,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                150,
            ),
            UniquePtrThreadedListTestAppendTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestAppendTest>>(
                    TestFactoryImplVtable::<ThreadedListTestAppendTest>::new_threaded_list_test_append_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestAppendTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_APPEND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAppendTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestAppendTest),
    pub delete: unsafe fn(*mut ThreadedListTestAppendTest),
    pub set_up: unsafe fn(*mut ThreadedListTestAppendTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestAppendTest),
    pub test_body: unsafe fn(*mut ThreadedListTestAppendTest),
    pub setup: unsafe fn(*mut ThreadedListTestAppendTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_APPEND_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestAppendTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestAppendTestVtable {
            destroy: ThreadedListTestAppendTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestAppendTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestAppendTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAppendOutOfScopeTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestAppendOutOfScopeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut local_extra_test_node_0 = ThreadedListTestNode::new();
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            5,
            c"list.LengthForTest() == 5"
        );
        {
            rt::local!(scoped_extra_test_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct());
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::append(
                &raw mut (*this).base.list,
                scoped_extra_test_list,
            );
        }
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::add(
            &raw mut (*this).base.list,
            &raw mut local_extra_test_node_0,
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            6,
            c"list.LengthForTest() == 6"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 4),
            &raw mut (*this).base.nodes[4],
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(4) == &nodes[4]");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 5),
            &raw mut local_extra_test_node_0,
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(5) == &local_extra_test_node_0");
    }
}

pub static THREADED_LIST_TEST_APPEND_OUT_OF_SCOPE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_append_out_of_scope_test_test_info() {
    *THREADED_LIST_TEST_APPEND_OUT_OF_SCOPE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestAppendOutOfScopeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"AppendOutOfScope".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    163,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                163,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                163,
            ),
            UniquePtrThreadedListTestAppendOutOfScopeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestAppendOutOfScopeTest>>(TestFactoryImplVtable::<ThreadedListTestAppendOutOfScopeTest>::new_threaded_list_test_append_out_of_scope_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestAppendOutOfScopeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr =
            &raw const THREADED_LIST_TEST_APPEND_OUT_OF_SCOPE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAppendOutOfScopeTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestAppendOutOfScopeTest),
    pub delete: unsafe fn(*mut ThreadedListTestAppendOutOfScopeTest),
    pub set_up: unsafe fn(*mut ThreadedListTestAppendOutOfScopeTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestAppendOutOfScopeTest),
    pub test_body: unsafe fn(*mut ThreadedListTestAppendOutOfScopeTest),
    pub setup: unsafe fn(*mut ThreadedListTestAppendOutOfScopeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_APPEND_OUT_OF_SCOPE_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadedListTestAppendOutOfScopeTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadedListTestAppendOutOfScopeTestVtable {
        destroy: ThreadedListTestAppendOutOfScopeTest::destroy,
        delete: |p0| unsafe {
            ThreadedListTestAppendOutOfScopeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
        tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
        test_body: ThreadedListTestAppendOutOfScopeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestPrependTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestPrependTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            5,
            c"list.LengthForTest() == 5"
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::prepend(
            &raw mut (*this).base.list,
            &raw mut (*this).base.extra_test_list,
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.extra_test_list);
        check!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::is_empty(&raw const (*this).base.extra_test_list),
            c"extra_test_list.is_empty()"
        );
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            8,
            c"list.LengthForTest() == 8"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, v8_fatal, c"list.first() == &extra_test_node_0");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 2),
            &raw mut (*this).base.extra_test_node_2,
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(2) == &extra_test_node_2");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 3),
            &raw mut (*this).base.nodes[0],
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(3) == &nodes[0]");
    }
}

pub static THREADED_LIST_TEST_PREPEND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_prepend_test_test_info() {
    *THREADED_LIST_TEST_PREPEND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestPrependTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Prepend".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    180,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                180,
            ),
            UniquePtrThreadedListTestPrependTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestPrependTest>>(
                    TestFactoryImplVtable::<ThreadedListTestPrependTest>::new_threaded_list_test_prepend_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestPrependTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_PREPEND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestPrependTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestPrependTest),
    pub delete: unsafe fn(*mut ThreadedListTestPrependTest),
    pub set_up: unsafe fn(*mut ThreadedListTestPrependTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestPrependTest),
    pub test_body: unsafe fn(*mut ThreadedListTestPrependTest),
    pub setup: unsafe fn(*mut ThreadedListTestPrependTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_PREPEND_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestPrependTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestPrependTestVtable {
            destroy: ThreadedListTestPrependTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestPrependTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestPrependTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestClearTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestClearTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_ne!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            0,
            c"list.LengthForTest() != 0"
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::clear(&raw mut (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            0,
            c"list.LengthForTest() == 0"
        );
        check_null!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
            c"(list.first()) == nullptr"
        );
    }
}

pub static THREADED_LIST_TEST_CLEAR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_clear_test_test_info() {
    *THREADED_LIST_TEST_CLEAR_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrThreadedListTestClearTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"Clear".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        192,
                    );
                    t_2.live()
                },
                get_type_id_threaded_list_test(),
                SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                    192,
                ),
                SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                    192,
                ),
                UniquePtrThreadedListTestClearTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestClearTest>>(
                        TestFactoryImplVtable::<ThreadedListTestClearTest>::new_threaded_list_test_clear_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ThreadedListTestClearTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_CLEAR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestClearTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestClearTest),
    pub delete: unsafe fn(*mut ThreadedListTestClearTest),
    pub set_up: unsafe fn(*mut ThreadedListTestClearTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestClearTest),
    pub test_body: unsafe fn(*mut ThreadedListTestClearTest),
    pub setup: unsafe fn(*mut ThreadedListTestClearTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_CLEAR_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestClearTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestClearTestVtable {
            destroy: ThreadedListTestClearTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestClearTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestClearTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestMoveAssignTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestMoveAssignTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(m_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct());
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            3,
            c"extra_test_list.LengthForTest() == 3"
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::assign_move(
            m_list,
            &raw mut (*this).base.extra_test_list,
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(m_list);
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(m_list),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, v8_fatal, c"m_list.first() == &extra_test_node_0");
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(m_list),
            3,
            c"m_list.LengthForTest() == 3"
        );
        // move assign from empty list
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::clear(&raw mut (*this).base.extra_test_list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            0,
            c"extra_test_list.LengthForTest() == 0"
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::assign_move(
            m_list,
            &raw mut (*this).base.extra_test_list,
        );
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(m_list),
            0,
            c"m_list.LengthForTest() == 0"
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(m_list);
        check_null!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(m_list),
            c"(m_list.first()) == nullptr"
        );
    }
}

pub static THREADED_LIST_TEST_MOVE_ASSIGN_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_move_assign_test_test_info() {
    *THREADED_LIST_TEST_MOVE_ASSIGN_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestMoveAssignTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveAssign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    199,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                199,
            ),
            UniquePtrThreadedListTestMoveAssignTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestMoveAssignTest>>(
                    TestFactoryImplVtable::<ThreadedListTestMoveAssignTest>::new_threaded_list_test_move_assign_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestMoveAssignTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_MOVE_ASSIGN_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestMoveAssignTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestMoveAssignTest),
    pub delete: unsafe fn(*mut ThreadedListTestMoveAssignTest),
    pub set_up: unsafe fn(*mut ThreadedListTestMoveAssignTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestMoveAssignTest),
    pub test_body: unsafe fn(*mut ThreadedListTestMoveAssignTest),
    pub setup: unsafe fn(*mut ThreadedListTestMoveAssignTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_MOVE_ASSIGN_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestMoveAssignTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestMoveAssignTestVtable {
            destroy: ThreadedListTestMoveAssignTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestMoveAssignTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestMoveAssignTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestMoveCtorTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestMoveCtorTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            3,
            c"extra_test_list.LengthForTest() == 3"
        );
        rt::local!(
            m_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct_move(
                &raw mut (*this).base.extra_test_list
            )
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(m_list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(m_list),
            3,
            c"m_list.LengthForTest() == 3"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(m_list),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, v8_fatal, c"m_list.first() == &extra_test_node_0");
        // move construct from empty list
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::clear(&raw mut (*this).base.extra_test_list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            0,
            c"extra_test_list.LengthForTest() == 0"
        );
        rt::local!(
            m_list2 = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct_move(
                &raw mut (*this).base.extra_test_list
            )
        );
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(m_list2),
            0,
            c"m_list2.LengthForTest() == 0"
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(m_list2);
        check_null!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(m_list2),
            c"(m_list2.first()) == nullptr"
        );
    }
}

pub static THREADED_LIST_TEST_MOVE_CTOR_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_move_ctor_test_test_info() {
    *THREADED_LIST_TEST_MOVE_CTOR_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestMoveCtorTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"MoveCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    218,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                218,
            ),
            UniquePtrThreadedListTestMoveCtorTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestMoveCtorTest>>(
                    TestFactoryImplVtable::<ThreadedListTestMoveCtorTest>::new_threaded_list_test_move_ctor_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestMoveCtorTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_MOVE_CTOR_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestMoveCtorTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestMoveCtorTest),
    pub delete: unsafe fn(*mut ThreadedListTestMoveCtorTest),
    pub set_up: unsafe fn(*mut ThreadedListTestMoveCtorTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestMoveCtorTest),
    pub test_body: unsafe fn(*mut ThreadedListTestMoveCtorTest),
    pub setup: unsafe fn(*mut ThreadedListTestMoveCtorTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_MOVE_CTOR_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestMoveCtorTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestMoveCtorTestVtable {
            destroy: ThreadedListTestMoveCtorTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestMoveCtorTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestMoveCtorTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRemoveTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestRemoveTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            5,
            c"list.LengthForTest() == 5"
        );
        // Remove first
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
            &raw mut (*this).base.nodes[0],
        );
        rt::check!(_cmp, v8_fatal, c"list.first() == &nodes[0]");
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[0],
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
            &raw mut (*this).base.nodes[1],
        );
        rt::check!(_cmp, v8_fatal, c"list.first() == &nodes[1]");
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            4,
            c"list.LengthForTest() == 4"
        );
        // Remove middle
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[2],
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            3,
            c"list.LengthForTest() == 3"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
            &raw mut (*this).base.nodes[1],
        );
        rt::check!(_cmp, v8_fatal, c"list.first() == &nodes[1]");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 1),
            &raw mut (*this).base.nodes[3],
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(1) == &nodes[3]");
        // Remove last
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[4],
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            2,
            c"list.LengthForTest() == 2"
        );
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
            &raw mut (*this).base.nodes[1],
        );
        rt::check!(_cmp, v8_fatal, c"list.first() == &nodes[1]");
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::at_for_test(&raw mut (*this).base.list, 1),
            &raw mut (*this).base.nodes[3],
        );
        rt::check!(_cmp, v8_fatal, c"list.AtForTest(1) == &nodes[3]");
        // Remove rest
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[1],
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[3],
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            0,
            c"list.LengthForTest() == 0"
        );
        // Remove not found
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[4],
        );
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
            0,
            c"list.LengthForTest() == 0"
        );
    }
}

pub static THREADED_LIST_TEST_REMOVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_remove_test_test_info() {
    *THREADED_LIST_TEST_REMOVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestRemoveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Remove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    238,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                238,
            ),
            UniquePtrThreadedListTestRemoveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestRemoveTest>>(
                    TestFactoryImplVtable::<ThreadedListTestRemoveTest>::new_threaded_list_test_remove_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestRemoveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_REMOVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRemoveTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestRemoveTest),
    pub delete: unsafe fn(*mut ThreadedListTestRemoveTest),
    pub set_up: unsafe fn(*mut ThreadedListTestRemoveTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestRemoveTest),
    pub test_body: unsafe fn(*mut ThreadedListTestRemoveTest),
    pub setup: unsafe fn(*mut ThreadedListTestRemoveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_REMOVE_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestRemoveTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestRemoveTestVtable {
            destroy: ThreadedListTestRemoveTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestRemoveTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestRemoveTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRewindTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestRewindTest {
    pub unsafe fn test_body(this: *mut Self) {
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            3,
            c"extra_test_list.LengthForTest() == 3"
        );
        let mut iter =
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin(&raw mut (*this).base.extra_test_list);
        while !{
            let a = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::end(&raw mut (*this).base.extra_test_list);
            iter.eq(a)
        } {
            if *ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::deref(&raw mut iter)
                == &raw mut (*this).base.extra_test_node_2
            {
                ThreadedListBase::<ThreadedListTestNode, OtherTraits>::rewind(
                    &raw mut (*this).base.extra_test_list,
                    iter,
                );
                break;
            }
            ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::inc(&raw mut iter);
        }
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            2,
            c"extra_test_list.LengthForTest() == 2"
        );
        let mut iter =
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin(&raw mut (*this).base.extra_test_list);
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            *ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::deref(&raw mut iter),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, v8_fatal, c"*iter == &extra_test_node_0");
        advance(&raw mut iter, 1);
        let _cmp = cmp_eq_impl_ptr_2::<ThreadedListTestNode>(
            *ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::deref(&raw mut iter),
            &raw mut (*this).base.extra_test_node_1,
        );
        rt::check!(_cmp, v8_fatal, c"*iter == &extra_test_node_1");
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::rewind(
            &raw mut (*this).base.extra_test_list,
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin(&raw mut (*this).base.extra_test_list),
        );
        check_eq!(
            ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(
                &raw mut (*this).base.extra_test_list
            ),
            0,
            c"extra_test_list.LengthForTest() == 0"
        );
    }
}

pub static THREADED_LIST_TEST_REWIND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_rewind_test_test_info() {
    *THREADED_LIST_TEST_REWIND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestRewindTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Rewind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    274,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                274,
            ),
            UniquePtrThreadedListTestRewindTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestRewindTest>>(
                    TestFactoryImplVtable::<ThreadedListTestRewindTest>::new_threaded_list_test_rewind_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestRewindTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_REWIND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRewindTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestRewindTest),
    pub delete: unsafe fn(*mut ThreadedListTestRewindTest),
    pub set_up: unsafe fn(*mut ThreadedListTestRewindTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestRewindTest),
    pub test_body: unsafe fn(*mut ThreadedListTestRewindTest),
    pub setup: unsafe fn(*mut ThreadedListTestRewindTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_REWIND_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestRewindTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestRewindTestVtable {
            destroy: ThreadedListTestRewindTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestRewindTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestRewindTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestIterCompTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestIterCompTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            c_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct_move(
                &raw mut (*this).base.extra_test_list
            )
        );
        let mut found_first = false;
        let mut iter = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin(c_list);
        while !{
            let a = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::end(c_list);
            iter.eq(a)
        } {
            // This triggers the operator== on the iterator
            if iter.eq(ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin(c_list)) {
                found_first = true;
            }
            ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::inc(&raw mut iter);
        }
        check!(found_first, c"found_first");
    }
}

pub static THREADED_LIST_TEST_ITER_COMP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_iter_comp_test_test_info() {
    *THREADED_LIST_TEST_ITER_COMP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestIterCompTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"IterComp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    293,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                293,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                293,
            ),
            UniquePtrThreadedListTestIterCompTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestIterCompTest>>(
                    TestFactoryImplVtable::<ThreadedListTestIterCompTest>::new_threaded_list_test_iter_comp_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestIterCompTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_ITER_COMP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestIterCompTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestIterCompTest),
    pub delete: unsafe fn(*mut ThreadedListTestIterCompTest),
    pub set_up: unsafe fn(*mut ThreadedListTestIterCompTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestIterCompTest),
    pub test_body: unsafe fn(*mut ThreadedListTestIterCompTest),
    pub setup: unsafe fn(*mut ThreadedListTestIterCompTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_ITER_COMP_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestIterCompTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestIterCompTestVtable {
            destroy: ThreadedListTestIterCompTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestIterCompTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestIterCompTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestConstIterCompTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestConstIterCompTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::local!(
            c_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct_move(
                &raw mut (*this).base.extra_test_list
            )
        );
        let mut found_first = false;
        let mut iter = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin_const(c_list);
        while !{
            let a = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::end_const(c_list);
            iter.eq(a)
        } {
            // This triggers the operator== on the iterator
            if iter.eq(ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin_const(c_list)) {
                found_first = true;
            }
            ThreadedListBaseConstIterator::<ThreadedListTestNode, OtherTraits>::inc(&raw mut iter);
        }
        check!(found_first, c"found_first");
    }
}

pub static THREADED_LIST_TEST_CONST_ITER_COMP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_const_iter_comp_test_test_info() {
    *THREADED_LIST_TEST_CONST_ITER_COMP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestConstIterCompTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"ConstIterComp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    306,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                306,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                306,
            ),
            UniquePtrThreadedListTestConstIterCompTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestConstIterCompTest>>(TestFactoryImplVtable::<ThreadedListTestConstIterCompTest>::new_threaded_list_test_const_iter_comp_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestConstIterCompTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr =
            &raw const THREADED_LIST_TEST_CONST_ITER_COMP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestConstIterCompTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestConstIterCompTest),
    pub delete: unsafe fn(*mut ThreadedListTestConstIterCompTest),
    pub set_up: unsafe fn(*mut ThreadedListTestConstIterCompTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestConstIterCompTest),
    pub test_body: unsafe fn(*mut ThreadedListTestConstIterCompTest),
    pub setup: unsafe fn(*mut ThreadedListTestConstIterCompTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_CONST_ITER_COMP_TEST_VTABLE: rt::Const<(
    rt::VTable<ThreadedListTestConstIterCompTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadedListTestConstIterCompTestVtable {
        destroy: ThreadedListTestConstIterCompTest::destroy,
        delete: |p0| unsafe {
            ThreadedListTestConstIterCompTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
        tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
        test_body: ThreadedListTestConstIterCompTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRemoveAtTest {
    pub base: ThreadedListTest,
}

impl ThreadedListTestRemoveAtTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut it = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin(&raw mut (*this).base.list);
        // Removing first
        let mut to_remove = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list);
        it = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove_at(&raw mut (*this).base.list, it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut ThreadedListTestNode, *mut ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"to_remove".as_ptr(),
                c"&nodes[0]".as_ptr(),
                &raw const to_remove,
                &&raw mut (*this).base.nodes[0],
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut ThreadedListTestNode, *mut ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"list.first()".as_ptr(),
                c"&nodes[1]".as_ptr(),
                &ThreadedListBase::<ThreadedListTestNode, OtherTraits>::first(&raw const (*this).base.list),
                &&raw mut (*this).base.nodes[1],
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
                ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
            >(
                &raw mut gtest_ar,
                c"it".as_ptr(),
                c"list.begin()".as_ptr(),
                &raw const it,
                &ThreadedListBase::<ThreadedListTestNode, OtherTraits>::begin(&raw mut (*this).base.list),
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut ThreadedListTestNode, *mut ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"&nodes[1]".as_ptr(),
                ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::deref(&raw mut it),
                &&raw mut (*this).base.nodes[1],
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_ptr_mutrtcvoid::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*ThreadedListTestNode::OtherTraits::next(to_remove)".as_ptr(),
                c"nullptr".as_ptr(),
                OtherTraits::next(to_remove),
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        329,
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
                    assertion_result: AssertionResult::from_bool(
                        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::contains(
                            &raw mut (*this).base.list,
                            to_remove
                        )
                    ),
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
                            __data: c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Contains(to_remove)".as_ptr(),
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
            EqHelper::compare::<i32, i32>(
                &raw mut gtest_ar,
                c"list.LengthForTest()".as_ptr(),
                c"4".as_ptr(),
                &ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
                &4,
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        // Removing in the middle
        ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::inc(&raw mut it);
        to_remove = *ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::deref(&raw mut it);
        it = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove_at(&raw mut (*this).base.list, it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut ThreadedListTestNode, *mut ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"&nodes[3]".as_ptr(),
                ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::deref(&raw mut it),
                &&raw mut (*this).base.nodes[3],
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        338,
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
                    assertion_result: AssertionResult::from_bool(
                        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::contains(
                            &raw mut (*this).base.list,
                            to_remove
                        )
                    ),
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
                            __data: c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        339,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Contains(to_remove)".as_ptr(),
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
            EqHelper::compare_ptr_mutrtcvoid::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*ThreadedListTestNode::OtherTraits::next(to_remove)".as_ptr(),
                c"nullptr".as_ptr(),
                OtherTraits::next(to_remove),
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        340,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut ThreadedListTestNode, *mut ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*ThreadedListTestNode::OtherTraits::next(&nodes[1])".as_ptr(),
                c"&nodes[3]".as_ptr(),
                OtherTraits::next(&raw mut (*this).base.nodes[1]),
                &&raw mut (*this).base.nodes[3],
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        341,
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
                c"list.LengthForTest()".as_ptr(),
                c"3".as_ptr(),
                &ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
                &3,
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
        // Removing last
        ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::inc(&raw mut it);
        to_remove = *ThreadedListBaseIterator::<ThreadedListTestNode, OtherTraits>::deref(&raw mut it);
        it = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::remove_at(&raw mut (*this).base.list, it);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<
                ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
                ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>,
            >(
                &raw mut gtest_ar,
                c"it".as_ptr(),
                c"list.end()".as_ptr(),
                &raw const it,
                &ThreadedListBase::<ThreadedListTestNode, OtherTraits>::end(&raw mut (*this).base.list),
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        349,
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
                    assertion_result: AssertionResult::from_bool(
                        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::contains(
                            &raw mut (*this).base.list,
                            to_remove
                        )
                    ),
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
                            __data: c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            __size: 51,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Contains(to_remove)".as_ptr(),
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
            EqHelper::compare_ptr_mutrtcvoid::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*ThreadedListTestNode::OtherTraits::next(&nodes[4])".as_ptr(),
                c"nullptr".as_ptr(),
                OtherTraits::next(&raw mut (*this).base.nodes[4]),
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        351,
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
                c"list.LengthForTest()".as_ptr(),
                c"2".as_ptr(),
                &ThreadedListBase::<ThreadedListTestNode, OtherTraits>::length_for_test(&raw mut (*this).base.list),
                &2,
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
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        ThreadedListBase::<ThreadedListTestNode, OtherTraits>::verify(&raw const (*this).base.list);
    }
}

pub static THREADED_LIST_TEST_REMOVE_AT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_remove_at_test_test_info() {
    *THREADED_LIST_TEST_REMOVE_AT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrThreadedListTestRemoveAtTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"RemoveAt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    319,
                );
                t_2.live()
            },
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                319,
            ),
            UniquePtrThreadedListTestRemoveAtTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<ThreadedListTestRemoveAtTest>>(
                    TestFactoryImplVtable::<ThreadedListTestRemoveAtTest>::new_threaded_list_test_remove_at_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTestRemoveAtTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        ThreadedListTest::construct(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const THREADED_LIST_TEST_REMOVE_AT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ThreadedListTest::destroy(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRemoveAtTestVtable {
    pub destroy: unsafe fn(*mut ThreadedListTestRemoveAtTest),
    pub delete: unsafe fn(*mut ThreadedListTestRemoveAtTest),
    pub set_up: unsafe fn(*mut ThreadedListTestRemoveAtTest),
    pub tear_down: unsafe fn(*mut ThreadedListTestRemoveAtTest),
    pub test_body: unsafe fn(*mut ThreadedListTestRemoveAtTest),
    pub setup: unsafe fn(*mut ThreadedListTestRemoveAtTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static THREADED_LIST_TEST_REMOVE_AT_TEST_VTABLE: rt::Const<(rt::VTable<ThreadedListTestRemoveAtTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTestRemoveAtTestVtable {
            destroy: ThreadedListTestRemoveAtTest::destroy,
            delete: |p0| unsafe {
                ThreadedListTestRemoveAtTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { ThreadedListTest::set_up(p0 as *mut ThreadedListTest) },
            tear_down: |p0| unsafe { ThreadedListTest::tear_down(p0 as *mut ThreadedListTest) },
            test_body: ThreadedListTestRemoveAtTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
