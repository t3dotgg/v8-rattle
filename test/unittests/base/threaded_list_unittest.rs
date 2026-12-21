// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/threaded-list-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrThreadedListTestAddFrontTest, UniquePtrThreadedListTestAddTest,
    UniquePtrThreadedListTestAppendOutOfScopeTest, UniquePtrThreadedListTestAppendTest,
    UniquePtrThreadedListTestClearTest, UniquePtrThreadedListTestConstIterCompTest,
    UniquePtrThreadedListTestDropHeadTest, UniquePtrThreadedListTestIterCompTest,
    UniquePtrThreadedListTestMoveAssignTest, UniquePtrThreadedListTestMoveCtorTest,
    UniquePtrThreadedListTestPrependTest, UniquePtrThreadedListTestRemoveAtTest, UniquePtrThreadedListTestRemoveTest,
    UniquePtrThreadedListTestRewindTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::logging::{check, check_eq, check_ne, check_null, cmp_eq_impl_i32_usize, v8_fatal};
use crate::src::base::threaded_list::{Next, ThreadedListBase, ThreadedListBaseIterator, ThreadedListTraits};
use crate::test_::unittests::copies::lib::iterator::advance;
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_threaded_list_base_iterator;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_threaded_list_test;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_false,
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
pub struct ThreadedListTestNode {
    pub next: Ptr<ThreadedListTestNode>,
    pub other_next: Ptr<ThreadedListTestNode>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OtherTraits {
    pub _empty: u8,
}

impl OtherTraits {
    #[inline]
    pub unsafe fn next(t: Ptr<ThreadedListTestNode>) -> Ptr<Ptr<ThreadedListTestNode>> { t.other_next() }
}

impl ThreadedListTestNode {
    #[inline]
    pub unsafe fn new() -> Self { Self { next: Ptr::null(), other_next: Ptr::null() } }

    #[inline]
    pub unsafe fn next(&self) -> Ptr<Ptr<Self>> { self.next.p() }

    #[inline]
    pub unsafe fn other_next(&self) -> Ptr<Ptr<Self>> { self.other_next.p() }
}

rt::forward!(OtherTraits as Next<ThreadedListTestNode>: next(t: Ptr<ThreadedListTestNode>) -> Ptr<Ptr<ThreadedListTestNode>> = Self::next);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest {
    pub base: Test,
    pub nodes: [ThreadedListTestNode; ThreadedListTest::INIT_NODES],
    pub list: ThreadedListBase<ThreadedListTestNode, OtherTraits>,
    pub normal_next_list: ThreadedListBase<ThreadedListTestNode, ThreadedListTraits<ThreadedListTestNode>>,
    pub extra_test_list: ThreadedListBase<ThreadedListTestNode, OtherTraits>,
    pub normal_extra_test_list: ThreadedListBase<ThreadedListTestNode, ThreadedListTraits<ThreadedListTestNode>>,
    pub extra_test_node_0: ThreadedListTestNode,
    pub extra_test_node_1: ThreadedListTestNode,
    pub extra_test_node_2: ThreadedListTestNode,
}

rt::derives!(ThreadedListTest, base: Test);

impl ThreadedListTest {
    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }

    pub const INIT_NODES: usize = 5;

    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_VTABLE));
        rt::construct_array(self.nodes.p().cast::<ThreadedListTestNode>(), rt::len(self.nodes.p()), |e_1| {
            *e_1.m() = ThreadedListTestNode::new()
        });
        self.list.construct();
        self.normal_next_list.construct();
        self.extra_test_list.construct();
        self.normal_extra_test_list.construct();
        self.m().extra_test_node_0 = ThreadedListTestNode::new();
        self.m().extra_test_node_1 = ThreadedListTestNode::new();
        self.m().extra_test_node_2 = ThreadedListTestNode::new();
    }

    #[inline]
    pub unsafe fn set_up(&self) {
        for i in 0..Self::INIT_NODES {
            *self.nodes.p().cast::<ThreadedListTestNode>().add(i).m() = ThreadedListTestNode::new();
        }
        for i in 0..Self::INIT_NODES {
            self.list.add(self.nodes.p().cast::<ThreadedListTestNode>().add(i));
            self.normal_next_list.add(self.nodes.p().cast::<ThreadedListTestNode>().add(i));
        }
        // Verify if setup worked
        check!(self.list.verify(), c"list.Verify()");
        let _cmp = cmp_eq_impl_i32_usize(self.list.length_for_test(), Self::INIT_NODES);
        rt::check!(_cmp, v8_fatal, c"list.LengthForTest() == INIT_NODES");
        check!(self.normal_next_list.verify(), c"normal_next_list.Verify()");
        let _cmp = cmp_eq_impl_i32_usize(self.normal_next_list.length_for_test(), Self::INIT_NODES);
        rt::check!(_cmp, v8_fatal, c"normal_next_list.LengthForTest() == INIT_NODES");
        self.m().extra_test_node_0 = ThreadedListTestNode::new();
        self.m().extra_test_node_1 = ThreadedListTestNode::new();
        self.m().extra_test_node_2 = ThreadedListTestNode::new();
        self.extra_test_list.add(self.extra_test_node_0.p());
        self.extra_test_list.add(self.extra_test_node_1.p());
        self.extra_test_list.add(self.extra_test_node_2.p());
        check_eq!(self.extra_test_list.length_for_test(), 3, c"extra_test_list.LengthForTest() == 3");
        check!(self.extra_test_list.verify(), c"extra_test_list.Verify()");
        self.normal_extra_test_list.add(self.extra_test_node_0.p());
        self.normal_extra_test_list.add(self.extra_test_node_1.p());
        self.normal_extra_test_list.add(self.extra_test_node_2.p());
        check_eq!(self.normal_extra_test_list.length_for_test(), 3, c"normal_extra_test_list.LengthForTest() == 3");
        check!(self.normal_extra_test_list.verify(), c"normal_extra_test_list.Verify()");
    }

    #[inline]
    pub unsafe fn tear_down(&self) {
        // Check if the normal list threaded through next is still untouched.
        check!(self.normal_next_list.verify(), c"normal_next_list.Verify()");
        let _cmp = cmp_eq_impl_i32_usize(self.normal_next_list.length_for_test(), Self::INIT_NODES);
        rt::check!(_cmp, v8_fatal, c"normal_next_list.LengthForTest() == INIT_NODES");
        check_eq!(
            self.normal_next_list.at_for_test(0),
            self.nodes[0].p(),
            c"normal_next_list.AtForTest(0) == &nodes[0]"
        );
        check_eq!(
            self.normal_next_list.at_for_test(4),
            self.nodes[4].p(),
            c"normal_next_list.AtForTest(4) == &nodes[4]"
        );
        check!(self.normal_extra_test_list.verify(), c"normal_extra_test_list.Verify()");
        check_eq!(self.normal_extra_test_list.length_for_test(), 3, c"normal_extra_test_list.LengthForTest() == 3");
        check_eq!(
            self.normal_extra_test_list.at_for_test(0),
            self.extra_test_node_0.p(),
            c"normal_extra_test_list.AtForTest(0) == &extra_test_node_0"
        );
        check_eq!(
            self.normal_extra_test_list.at_for_test(2),
            self.extra_test_node_2.p(),
            c"normal_extra_test_list.AtForTest(2) == &extra_test_node_2"
        );
        self.list.clear();
        self.extra_test_list.clear();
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
    type_info: ptr::null(),
    slots: ThreadedListTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { (*p0).set_up() },
        tear_down: |p0| unsafe { (*p0).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAddTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestAddTest, base: ThreadedListTest);

impl ThreadedListTestAddTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.list.length_for_test(), 5, c"list.LengthForTest() == 5");
        let mut new_node = ThreadedListTestNode::new();
        // Add to existing list
        self.list.add(new_node.p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 6, c"list.LengthForTest() == 6");
        check_eq!(self.list.at_for_test(5), new_node.p(), c"list.AtForTest(5) == &new_node");
        self.list.clear();
        check_eq!(self.list.length_for_test(), 0, c"list.LengthForTest() == 0");
        new_node = ThreadedListTestNode::new();
        // Add to empty list
        self.list.add(new_node.p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 1, c"list.LengthForTest() == 1");
        check_eq!(self.list.at_for_test(0), new_node.p(), c"list.AtForTest(0) == &new_node");
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Add".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    101,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                101,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                101,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestAddTest>(TestFactoryImpl::<
                    ThreadedListTestAddTest,
                >::new_threaded_list_test_add_test(
                )))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestAddTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_ADD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestAddTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAddFrontTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestAddFrontTest, base: ThreadedListTest);

impl ThreadedListTestAddFrontTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.list.length_for_test(), 5, c"list.LengthForTest() == 5");
        let mut new_node = ThreadedListTestNode::new();
        // add_front to existing list
        self.list.add_front(new_node.p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 6, c"list.LengthForTest() == 6");
        check_eq!(self.list.first(), new_node.p(), c"list.first() == &new_node");
        self.list.clear();
        check_eq!(self.list.length_for_test(), 0, c"list.LengthForTest() == 0");
        new_node = ThreadedListTestNode::new();
        // add_front to empty list
        self.list.add_front(new_node.p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 1, c"list.LengthForTest() == 1");
        check_eq!(self.list.first(), new_node.p(), c"list.first() == &new_node");
    }
}

pub static THREADED_LIST_TEST_ADD_FRONT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_add_front_test_test_info() {
    *THREADED_LIST_TEST_ADD_FRONT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"AddFront".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    121,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                121,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                121,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestAddFrontTest>(
                    TestFactoryImpl::<ThreadedListTestAddFrontTest>::new_threaded_list_test_add_front_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestAddFrontTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_ADD_FRONT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestAddFrontTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestDropHeadTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestDropHeadTest, base: ThreadedListTest);

impl ThreadedListTestDropHeadTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.extra_test_list.length_for_test(), 3, c"extra_test_list.LengthForTest() == 3");
        check_eq!(
            self.extra_test_list.first(),
            self.extra_test_node_0.p(),
            c"extra_test_list.first() == &extra_test_node_0"
        );
        self.extra_test_list.drop_head();
        self.extra_test_list.verify();
        check_eq!(
            self.extra_test_list.first(),
            self.extra_test_node_1.p(),
            c"extra_test_list.first() == &extra_test_node_1"
        );
        check_eq!(self.extra_test_list.length_for_test(), 2, c"extra_test_list.LengthForTest() == 2");
    }
}

pub static THREADED_LIST_TEST_DROP_HEAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_drop_head_test_test_info() {
    *THREADED_LIST_TEST_DROP_HEAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"DropHead".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    141,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                141,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                141,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestDropHeadTest>(
                    TestFactoryImpl::<ThreadedListTestDropHeadTest>::new_threaded_list_test_drop_head_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestDropHeadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_DROP_HEAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestDropHeadTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAppendTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestAppendTest, base: ThreadedListTest);

impl ThreadedListTestAppendTest {
    pub unsafe fn test_body(&self) {
        let initial_extra_list_end = self.extra_test_list.end_mut();
        check_eq!(self.list.length_for_test(), 5, c"list.LengthForTest() == 5");
        self.list.append(self.extra_test_list.p());
        self.list.verify();
        self.extra_test_list.verify();
        check!(self.extra_test_list.is_empty(), c"extra_test_list.is_empty()");
        check_eq!(self.list.length_for_test(), 8, c"list.LengthForTest() == 8");
        check_eq!(self.list.at_for_test(4), self.nodes[4].p(), c"list.AtForTest(4) == &nodes[4]");
        check_eq!(self.list.at_for_test(5), self.extra_test_node_0.p(), c"list.AtForTest(5) == &extra_test_node_0");
        let _cmp = cmp_eq_impl_threaded_list_base_iterator(self.list.end_mut(), initial_extra_list_end);
        rt::check!(_cmp, v8_fatal, c"list.end() == initial_extra_list_end");
    }
}

pub static THREADED_LIST_TEST_APPEND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_append_test_test_info() {
    *THREADED_LIST_TEST_APPEND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Append".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    150,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                150,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                150,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestAppendTest>(
                    TestFactoryImpl::<ThreadedListTestAppendTest>::new_threaded_list_test_append_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestAppendTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_APPEND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestAppendTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestAppendOutOfScopeTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestAppendOutOfScopeTest, base: ThreadedListTest);

impl ThreadedListTestAppendOutOfScopeTest {
    pub unsafe fn test_body(&self) {
        let mut local_extra_test_node_0 = ThreadedListTestNode::new();
        check_eq!(self.list.length_for_test(), 5, c"list.LengthForTest() == 5");
        {
            rt::local!(scoped_extra_test_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct());
            self.list.append(scoped_extra_test_list);
        }
        self.list.add(local_extra_test_node_0.p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 6, c"list.LengthForTest() == 6");
        check_eq!(self.list.at_for_test(4), self.nodes[4].p(), c"list.AtForTest(4) == &nodes[4]");
        check_eq!(
            self.list.at_for_test(5),
            local_extra_test_node_0.p(),
            c"list.AtForTest(5) == &local_extra_test_node_0"
        );
    }
}

pub static THREADED_LIST_TEST_APPEND_OUT_OF_SCOPE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_append_out_of_scope_test_test_info() {
    *THREADED_LIST_TEST_APPEND_OUT_OF_SCOPE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0), c"AppendOutOfScope".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/base/threaded-list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 163)).0), get_type_id_threaded_list_test(), SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(c"../../test/unittests/base/threaded-list-unittest.cc".p(), 163), SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(c"../../test/unittests/base/threaded-list-unittest.cc".p(), 163), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestAppendOutOfScopeTest>(TestFactoryImpl::<ThreadedListTestAppendOutOfScopeTest>::new_threaded_list_test_append_out_of_scope_test())).0).release().cast())
    };
}

impl ThreadedListTestAppendOutOfScopeTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_APPEND_OUT_OF_SCOPE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadedListTestAppendOutOfScopeTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestPrependTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestPrependTest, base: ThreadedListTest);

impl ThreadedListTestPrependTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.list.length_for_test(), 5, c"list.LengthForTest() == 5");
        self.list.prepend(self.extra_test_list.p());
        self.list.verify();
        self.extra_test_list.verify();
        check!(self.extra_test_list.is_empty(), c"extra_test_list.is_empty()");
        check_eq!(self.list.length_for_test(), 8, c"list.LengthForTest() == 8");
        check_eq!(self.list.first(), self.extra_test_node_0.p(), c"list.first() == &extra_test_node_0");
        check_eq!(self.list.at_for_test(2), self.extra_test_node_2.p(), c"list.AtForTest(2) == &extra_test_node_2");
        check_eq!(self.list.at_for_test(3), self.nodes[0].p(), c"list.AtForTest(3) == &nodes[0]");
    }
}

pub static THREADED_LIST_TEST_PREPEND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_prepend_test_test_info() {
    *THREADED_LIST_TEST_PREPEND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Prepend".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    180,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                180,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                180,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestPrependTest>(
                    TestFactoryImpl::<ThreadedListTestPrependTest>::new_threaded_list_test_prepend_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestPrependTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_PREPEND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestPrependTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestClearTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestClearTest, base: ThreadedListTest);

impl ThreadedListTestClearTest {
    pub unsafe fn test_body(&self) {
        check_ne!(self.list.length_for_test(), 0, c"list.LengthForTest() != 0");
        self.list.clear();
        check_eq!(self.list.length_for_test(), 0, c"list.LengthForTest() == 0");
        check_null!(self.list.first(), c"(list.first()) == nullptr");
    }
}

pub static THREADED_LIST_TEST_CLEAR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_clear_test_test_info() {
    *THREADED_LIST_TEST_CLEAR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Clear".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    192,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                192,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                192,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestClearTest>(
                    TestFactoryImpl::<ThreadedListTestClearTest>::new_threaded_list_test_clear_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestClearTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_CLEAR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestClearTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestMoveAssignTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestMoveAssignTest, base: ThreadedListTest);

impl ThreadedListTestMoveAssignTest {
    pub unsafe fn test_body(&self) {
        rt::local!(m_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct());
        check_eq!(self.extra_test_list.length_for_test(), 3, c"extra_test_list.LengthForTest() == 3");
        m_list.assign_move(self.extra_test_list.p());
        m_list.verify();
        check_eq!(m_list.first(), self.extra_test_node_0.p(), c"m_list.first() == &extra_test_node_0");
        check_eq!(m_list.length_for_test(), 3, c"m_list.LengthForTest() == 3");
        // move assign from empty list
        self.extra_test_list.clear();
        check_eq!(self.extra_test_list.length_for_test(), 0, c"extra_test_list.LengthForTest() == 0");
        m_list.assign_move(self.extra_test_list.p());
        check_eq!(m_list.length_for_test(), 0, c"m_list.LengthForTest() == 0");
        m_list.verify();
        check_null!(m_list.first(), c"(m_list.first()) == nullptr");
    }
}

pub static THREADED_LIST_TEST_MOVE_ASSIGN_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_move_assign_test_test_info() {
    *THREADED_LIST_TEST_MOVE_ASSIGN_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MoveAssign".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    199,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                199,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                199,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestMoveAssignTest>(
                    TestFactoryImpl::<ThreadedListTestMoveAssignTest>::new_threaded_list_test_move_assign_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestMoveAssignTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_MOVE_ASSIGN_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestMoveAssignTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestMoveCtorTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestMoveCtorTest, base: ThreadedListTest);

impl ThreadedListTestMoveCtorTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.extra_test_list.length_for_test(), 3, c"extra_test_list.LengthForTest() == 3");
        rt::local!(
            m_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct_move(self.extra_test_list.p())
        );
        m_list.verify();
        check_eq!(m_list.length_for_test(), 3, c"m_list.LengthForTest() == 3");
        check_eq!(m_list.first(), self.extra_test_node_0.p(), c"m_list.first() == &extra_test_node_0");
        // move construct from empty list
        self.extra_test_list.clear();
        check_eq!(self.extra_test_list.length_for_test(), 0, c"extra_test_list.LengthForTest() == 0");
        rt::local!(
            m_list2 = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct_move(self.extra_test_list.p())
        );
        check_eq!(m_list2.length_for_test(), 0, c"m_list2.LengthForTest() == 0");
        m_list2.verify();
        check_null!(m_list2.first(), c"(m_list2.first()) == nullptr");
    }
}

pub static THREADED_LIST_TEST_MOVE_CTOR_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_move_ctor_test_test_info() {
    *THREADED_LIST_TEST_MOVE_CTOR_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"MoveCtor".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    218,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                218,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                218,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestMoveCtorTest>(
                    TestFactoryImpl::<ThreadedListTestMoveCtorTest>::new_threaded_list_test_move_ctor_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestMoveCtorTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_MOVE_CTOR_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestMoveCtorTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRemoveTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestRemoveTest, base: ThreadedListTest);

impl ThreadedListTestRemoveTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.list.length_for_test(), 5, c"list.LengthForTest() == 5");
        // Remove first
        check_eq!(self.list.first(), self.nodes[0].p(), c"list.first() == &nodes[0]");
        self.list.remove(self.nodes[0].p());
        self.list.verify();
        check_eq!(self.list.first(), self.nodes[1].p(), c"list.first() == &nodes[1]");
        check_eq!(self.list.length_for_test(), 4, c"list.LengthForTest() == 4");
        // Remove middle
        self.list.remove(self.nodes[2].p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 3, c"list.LengthForTest() == 3");
        check_eq!(self.list.first(), self.nodes[1].p(), c"list.first() == &nodes[1]");
        check_eq!(self.list.at_for_test(1), self.nodes[3].p(), c"list.AtForTest(1) == &nodes[3]");
        // Remove last
        self.list.remove(self.nodes[4].p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 2, c"list.LengthForTest() == 2");
        check_eq!(self.list.first(), self.nodes[1].p(), c"list.first() == &nodes[1]");
        check_eq!(self.list.at_for_test(1), self.nodes[3].p(), c"list.AtForTest(1) == &nodes[3]");
        // Remove rest
        self.list.remove(self.nodes[1].p());
        self.list.remove(self.nodes[3].p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 0, c"list.LengthForTest() == 0");
        // Remove not found
        self.list.remove(self.nodes[4].p());
        self.list.verify();
        check_eq!(self.list.length_for_test(), 0, c"list.LengthForTest() == 0");
    }
}

pub static THREADED_LIST_TEST_REMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_remove_test_test_info() {
    *THREADED_LIST_TEST_REMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Remove".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    238,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                238,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                238,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestRemoveTest>(
                    TestFactoryImpl::<ThreadedListTestRemoveTest>::new_threaded_list_test_remove_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestRemoveTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRewindTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestRewindTest, base: ThreadedListTest);

impl ThreadedListTestRewindTest {
    pub unsafe fn test_body(&self) {
        check_eq!(self.extra_test_list.length_for_test(), 3, c"extra_test_list.LengthForTest() == 3");
        let mut iter = self.extra_test_list.begin_mut();
        while !{
            let a = self.extra_test_list.end_mut();
            iter.eq(a)
        } {
            if *iter.deref() == self.extra_test_node_2.p() {
                self.extra_test_list.rewind(iter);
                break;
            }
            iter.inc();
        }
        check_eq!(self.extra_test_list.length_for_test(), 2, c"extra_test_list.LengthForTest() == 2");
        let mut iter = self.extra_test_list.begin_mut();
        check_eq!(*iter.deref(), self.extra_test_node_0.p(), c"*iter == &extra_test_node_0");
        advance(iter.p(), 1);
        check_eq!(*iter.deref(), self.extra_test_node_1.p(), c"*iter == &extra_test_node_1");
        self.extra_test_list.rewind(self.extra_test_list.begin_mut());
        check_eq!(self.extra_test_list.length_for_test(), 0, c"extra_test_list.LengthForTest() == 0");
    }
}

pub static THREADED_LIST_TEST_REWIND_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_rewind_test_test_info() {
    *THREADED_LIST_TEST_REWIND_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Rewind".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    274,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                274,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                274,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestRewindTest>(
                    TestFactoryImpl::<ThreadedListTestRewindTest>::new_threaded_list_test_rewind_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestRewindTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_REWIND_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestRewindTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestIterCompTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestIterCompTest, base: ThreadedListTest);

impl ThreadedListTestIterCompTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            c_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct_move(self.extra_test_list.p())
        );
        let mut found_first = false;
        let iter = c_list.begin_mut();
        while !{
            let a = c_list.end_mut();
            iter.eq(a)
        } {
            // This triggers the operator== on the iterator
            if iter.eq(c_list.begin_mut()) {
                found_first = true;
            }
            iter.inc();
        }
        check!(found_first, c"found_first");
    }
}

pub static THREADED_LIST_TEST_ITER_COMP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_iter_comp_test_test_info() {
    *THREADED_LIST_TEST_ITER_COMP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"IterComp".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    293,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                293,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                293,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestIterCompTest>(
                    TestFactoryImpl::<ThreadedListTestIterCompTest>::new_threaded_list_test_iter_comp_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestIterCompTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_ITER_COMP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestIterCompTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestConstIterCompTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestConstIterCompTest, base: ThreadedListTest);

impl ThreadedListTestConstIterCompTest {
    pub unsafe fn test_body(&self) {
        rt::local!(
            c_list = ThreadedListBase::<ThreadedListTestNode, OtherTraits>::construct_move(self.extra_test_list.p())
        );
        let mut found_first = false;
        let iter = c_list.begin();
        while !{
            let a = c_list.end();
            iter.eq(a)
        } {
            // This triggers the operator== on the iterator
            if iter.eq(c_list.begin()) {
                found_first = true;
            }
            iter.inc();
        }
        check!(found_first, c"found_first");
    }
}

pub static THREADED_LIST_TEST_CONST_ITER_COMP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_const_iter_comp_test_test_info() {
    *THREADED_LIST_TEST_CONST_ITER_COMP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"ConstIterComp".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    306,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                306,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                306,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestConstIterCompTest>(
                    TestFactoryImpl::<ThreadedListTestConstIterCompTest>::new_threaded_list_test_const_iter_comp_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestConstIterCompTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_CONST_ITER_COMP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: ThreadedListTestConstIterCompTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
        test_body: |p0| unsafe { (*p0).test_body() },
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestRemoveAtTest {
    pub base: ThreadedListTest,
}

rt::derives!(ThreadedListTestRemoveAtTest, base: ThreadedListTest);

impl ThreadedListTestRemoveAtTest {
    pub unsafe fn test_body(&self) {
        let mut it = self.list.begin_mut();
        // Removing first
        let mut to_remove = self.list.first();
        it = self.list.remove_at(it);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<ThreadedListTestNode>, Ptr<ThreadedListTestNode>, ()>(c"to_remove".p(), c"&nodes[0]".p(), to_remove.p(), Ptr::to(&mut self.nodes[0].p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                        325,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<ThreadedListTestNode>, Ptr<ThreadedListTestNode>, ()>(c"list.first()".p(), c"&nodes[1]".p(), Ptr::to(&mut self.list.first()), Ptr::to(&mut self.nodes[1].p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                        326,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(it.p(), Ptr::to(&mut self.list.begin_mut()), ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>, ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>, c"it", c"list.begin()", c"../../test/unittests/base/threaded-list-unittest.cc", 327);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<ThreadedListTestNode>, Ptr<ThreadedListTestNode>, ()>(c"*it".p(), c"&nodes[1]".p(), it.deref(), Ptr::to(&mut self.nodes[1].p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                        328,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<ThreadedListTestNode>(c"*ThreadedListTestNode::OtherTraits::next(to_remove)".p(), c"nullptr".p(), OtherTraits::next(to_remove), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                        329,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            self.list.contains(to_remove),
            c"../../test/unittests/base/threaded-list-unittest.cc",
            c"list.Contains(to_remove)",
            330
        );
        expect_eq!(
            Ptr::to(&mut self.list.length_for_test()),
            Ptr::to(&mut 4),
            i32,
            i32,
            c"list.LengthForTest()",
            c"4",
            c"../../test/unittests/base/threaded-list-unittest.cc",
            331
        );
        self.list.verify();
        // Removing in the middle
        it.inc();
        to_remove = *it.deref();
        it = self.list.remove_at(it);
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<ThreadedListTestNode>, Ptr<ThreadedListTestNode>, ()>(c"*it".p(), c"&nodes[3]".p(), it.deref(), Ptr::to(&mut self.nodes[3].p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                        338,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_false!(
            self.list.contains(to_remove),
            c"../../test/unittests/base/threaded-list-unittest.cc",
            c"list.Contains(to_remove)",
            339
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<ThreadedListTestNode>(c"*ThreadedListTestNode::OtherTraits::next(to_remove)".p(), c"nullptr".p(), OtherTraits::next(to_remove), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                        340,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<ThreadedListTestNode>, Ptr<ThreadedListTestNode>, ()>(c"*ThreadedListTestNode::OtherTraits::next(&nodes[1])".p(), c"&nodes[3]".p(), OtherTraits::next(self.nodes[1].p()), Ptr::to(&mut self.nodes[3].p())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                        341,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut self.list.length_for_test()),
            Ptr::to(&mut 3),
            i32,
            i32,
            c"list.LengthForTest()",
            c"3",
            c"../../test/unittests/base/threaded-list-unittest.cc",
            342
        );
        self.list.verify();
        // Removing last
        it.inc();
        to_remove = *it.deref();
        it = self.list.remove_at(it);
        expect_eq!(it.p(), Ptr::to(&mut self.list.end_mut()), ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>, ThreadedListBaseIterator<ThreadedListTestNode, OtherTraits>, c"it", c"list.end()", c"../../test/unittests/base/threaded-list-unittest.cc", 349);
        expect_false!(
            self.list.contains(to_remove),
            c"../../test/unittests/base/threaded-list-unittest.cc",
            c"list.Contains(to_remove)",
            350
        );
        {
            rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare_ptr_ptrrtcvoid::<ThreadedListTestNode>(c"*ThreadedListTestNode::OtherTraits::next(&nodes[4])".p(), c"nullptr".p(), OtherTraits::next(self.nodes[4].p()), Ptr::to(&mut Ptr::null())));
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                        351,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        expect_eq!(
            Ptr::to(&mut self.list.length_for_test()),
            Ptr::to(&mut 2),
            i32,
            i32,
            c"list.LengthForTest()",
            c"2",
            c"../../test/unittests/base/threaded-list-unittest.cc",
            352
        );
        self.list.verify();
    }
}

pub static THREADED_LIST_TEST_REMOVE_AT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_threaded_list_test_remove_at_test_test_info() {
    *THREADED_LIST_TEST_REMOVE_AT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"ThreadedListTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"RemoveAt".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    319,
                ))
                .0,
            ),
            get_type_id_threaded_list_test(),
            SuiteApiResolver::<ThreadedListTest>::get_set_up_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                319,
            ),
            SuiteApiResolver::<ThreadedListTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/base/threaded-list-unittest.cc".p(),
                319,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrThreadedListTestRemoveAtTest>(
                    TestFactoryImpl::<ThreadedListTestRemoveAtTest>::new_threaded_list_test_remove_at_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ThreadedListTestRemoveAtTest {
    #[inline]
    pub unsafe fn construct(&self) {
        ThreadedListTest::construct(self);
        self.m().vptr = Ptr::new(rt::table!(THREADED_LIST_TEST_REMOVE_AT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { ThreadedListTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: ThreadedListTestRemoveAtTestVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            set_up: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).set_up() },
            tear_down: |p0| unsafe { Ptr::new(p0 as *mut ThreadedListTest).tear_down() },
            test_body: |p0| unsafe { (*p0).test_body() },
            setup: |p0| unsafe {
                let p_ = Ptr::new(p0 as *mut Test).setup();
                p_.raw()
            },
        },
    },));
