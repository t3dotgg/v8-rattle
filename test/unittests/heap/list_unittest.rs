// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/heap/list-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrListInsertAtHeadAndRemoveTest, UniquePtrListInsertAtTailAndRemoveTest,
    UniquePtrListInsertMultipleAtHeadAndRemoveFromHeadTest, UniquePtrListInsertMultipleAtTailAndRemoveFromMiddleTest,
    UniquePtrListInsertMultipleAtTailAndRemoveFromTailTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::heap::list::{List, ListNode};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq, expect_eq_2, expect_false,
    expect_true,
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
pub struct TestChunk {
    pub list_node: ListNode<TestChunk>,
}

impl TestChunk {
    #[inline]
    pub unsafe fn new() -> Self { Self { list_node: ListNode::new() } }

    #[inline]
    pub unsafe fn list_node_mut(&self) -> Ptr<ListNode<Self>> { self.list_node.p() }

    #[inline]
    pub unsafe fn list_node(&self) -> Ptr<ListNode<Self>> { self.list_node.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ListInsertAtTailAndRemoveTest {
    pub base: Test,
}

rt::derives!(ListInsertAtTailAndRemoveTest, base: Test);

impl ListInsertAtTailAndRemoveTest {
    pub unsafe fn test_body(&self) {
        let list = List::<TestChunk>::new();
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 21);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            22
        );
        let mut t1 = TestChunk::new();
        list.push_back(t1.p());
        expect_false!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 25);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"1u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            26
        );
        expect_true!(list.contains(t1.p()), c"../../test/unittests/heap/list-unittest.cc", c"list.Contains(&t1)", 27);
        list.remove(t1.p());
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 29);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            30
        );
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"List".p(), rt::zeroed!(allocator<i8>))).0),
            c"InsertAtTailAndRemove".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    19,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".p(), 19),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".p(),
                19,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrListInsertAtTailAndRemoveTest>(
                    TestFactoryImpl::<ListInsertAtTailAndRemoveTest>::new_list_insert_at_tail_and_remove_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ListInsertAtTailAndRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIST_INSERT_AT_TAIL_AND_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: ListInsertAtTailAndRemoveTestVtable {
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
pub struct ListInsertAtHeadAndRemoveTest {
    pub base: Test,
}

rt::derives!(ListInsertAtHeadAndRemoveTest, base: Test);

impl ListInsertAtHeadAndRemoveTest {
    pub unsafe fn test_body(&self) {
        let list = List::<TestChunk>::new();
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 35);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            36
        );
        let mut t1 = TestChunk::new();
        list.push_front(t1.p());
        expect_false!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 39);
        expect_eq!(
            Ptr::to(&mut 1),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"1u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            40
        );
        list.remove(t1.p());
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 42);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            43
        );
    }
}

pub static LIST_INSERT_AT_HEAD_AND_REMOVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_list_insert_at_head_and_remove_test_test_info() {
    *LIST_INSERT_AT_HEAD_AND_REMOVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"List".p(), rt::zeroed!(allocator<i8>))).0),
            c"InsertAtHeadAndRemove".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/heap/list-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    33,
                ))
                .0,
            ),
            get_test_type_id(),
            SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".p(), 33),
            SuiteApiResolver::<Test>::get_tear_down_case_or_suite(
                c"../../test/unittests/heap/list-unittest.cc".p(),
                33,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrListInsertAtHeadAndRemoveTest>(
                    TestFactoryImpl::<ListInsertAtHeadAndRemoveTest>::new_list_insert_at_head_and_remove_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl ListInsertAtHeadAndRemoveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIST_INSERT_AT_HEAD_AND_REMOVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
        type_info: ptr::null(),
        slots: ListInsertAtHeadAndRemoveTestVtable {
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
pub struct ListInsertMultipleAtTailAndRemoveFromTailTest {
    pub base: Test,
}

rt::derives!(ListInsertMultipleAtTailAndRemoveFromTailTest, base: Test);

impl ListInsertMultipleAtTailAndRemoveFromTailTest {
    pub unsafe fn test_body(&self) {
        let list = List::<TestChunk>::new();
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 48);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            49
        );
        let size: usize = 10;
        rt::local!(chunks, [TestChunk; 10]);
        rt::construct_array(chunks.cast::<TestChunk>(), rt::len(chunks), |e_8| *e_8.m() = TestChunk::new());
        for i in 0..size {
            list.push_back(chunks.cast::<TestChunk>().add(i));
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<TestChunk>, Ptr<TestChunk>, ()>(c"list.back()".p(), c"&chunks[i]".p(), Ptr::to(&mut list.back_mut()), Ptr::to(&mut chunks.cast::<TestChunk>().add(i))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/list-unittest.cc".p(),
                            54,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                Ptr::to(&mut list.size()),
                usize,
                usize,
                c"i + 1",
                c"list.size()",
                c"../../test/unittests/heap/list-unittest.cc",
                55
            );
        }
        expect_eq!(
            size.p(),
            Ptr::to(&mut list.size()),
            usize,
            usize,
            c"kSize",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            57
        );
        let mut i = size - 1;
        while i > 0 {
            {
                list.remove(chunks.cast::<TestChunk>().add(i));
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<TestChunk>, Ptr<TestChunk>, ()>(c"list.back()".p(), c"&chunks[i - 1]".p(), Ptr::to(&mut list.back_mut()), Ptr::to(&mut chunks.cast::<TestChunk>().add(i.wrapping_sub(1)))));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/list-unittest.cc".p(),
                                60,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                expect_eq_2!(
                    i.p(),
                    Ptr::to(&mut list.size()),
                    usize,
                    usize,
                    c"i",
                    c"list.size()",
                    c"../../test/unittests/heap/list-unittest.cc",
                    61
                );
            }
            i = i.wrapping_sub(1);
        }
        list.remove(chunks[0].p());
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 65);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            66
        );
    }
}

pub static LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_TAIL_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_list_insert_multiple_at_tail_and_remove_from_tail_test_test_info() {
    *LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_TAIL_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"List".p(), rt::zeroed!(allocator<i8>))).0), c"InsertMultipleAtTailAndRemoveFromTail".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 46)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".p(), 46), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".p(), 46), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrListInsertMultipleAtTailAndRemoveFromTailTest>(TestFactoryImpl::<ListInsertMultipleAtTailAndRemoveFromTailTest>::new_list_insert_multiple_at_tail_and_remove_from_tail_test())).0).release().cast())
    };
}

impl ListInsertMultipleAtTailAndRemoveFromTailTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_TAIL_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ListInsertMultipleAtTailAndRemoveFromTailTestVtable {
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
pub struct ListInsertMultipleAtHeadAndRemoveFromHeadTest {
    pub base: Test,
}

rt::derives!(ListInsertMultipleAtHeadAndRemoveFromHeadTest, base: Test);

impl ListInsertMultipleAtHeadAndRemoveFromHeadTest {
    pub unsafe fn test_body(&self) {
        let list = List::<TestChunk>::new();
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 71);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            72
        );
        let size: usize = 10;
        rt::local!(chunks, [TestChunk; 10]);
        rt::construct_array(chunks.cast::<TestChunk>(), rt::len(chunks), |e_8| *e_8.m() = TestChunk::new());
        for i in 0..size {
            list.push_front(chunks.cast::<TestChunk>().add(i));
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<TestChunk>, Ptr<TestChunk>, ()>(c"list.front()".p(), c"&chunks[i]".p(), Ptr::to(&mut list.front_mut()), Ptr::to(&mut chunks.cast::<TestChunk>().add(i))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/list-unittest.cc".p(),
                            77,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                Ptr::to(&mut list.size()),
                usize,
                usize,
                c"i + 1",
                c"list.size()",
                c"../../test/unittests/heap/list-unittest.cc",
                78
            );
        }
        expect_eq!(
            size.p(),
            Ptr::to(&mut list.size()),
            usize,
            usize,
            c"kSize",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            80
        );
        let mut i = size - 1;
        while i > 0 {
            {
                list.remove(chunks.cast::<TestChunk>().add(i));
                {
                    rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<TestChunk>, Ptr<TestChunk>, ()>(c"list.front()".p(), c"&chunks[i - 1]".p(), Ptr::to(&mut list.front_mut()), Ptr::to(&mut chunks.cast::<TestChunk>().add(i.wrapping_sub(1)))));
                    if !gtest_ar.to_bool() {
                        rt::object!(t = Message::construct());
                        rt::object!(
                            t_2 = AssertHelper::construct(
                                TestPartResultType::NonFatalFailure,
                                c"../../test/unittests/heap/list-unittest.cc".p(),
                                83,
                                gtest_ar.failure_message()
                            )
                        );
                        t_2.assign(t);
                    }
                }
                expect_eq_2!(
                    i.p(),
                    Ptr::to(&mut list.size()),
                    usize,
                    usize,
                    c"i",
                    c"list.size()",
                    c"../../test/unittests/heap/list-unittest.cc",
                    84
                );
            }
            i = i.wrapping_sub(1);
        }
        list.remove(chunks[0].p());
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 87);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            88
        );
    }
}

pub static LIST_INSERT_MULTIPLE_AT_HEAD_AND_REMOVE_FROM_HEAD_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_list_insert_multiple_at_head_and_remove_from_head_test_test_info() {
    *LIST_INSERT_MULTIPLE_AT_HEAD_AND_REMOVE_FROM_HEAD_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"List".p(), rt::zeroed!(allocator<i8>))).0), c"InsertMultipleAtHeadAndRemoveFromHead".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 69)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".p(), 69), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".p(), 69), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrListInsertMultipleAtHeadAndRemoveFromHeadTest>(TestFactoryImpl::<ListInsertMultipleAtHeadAndRemoveFromHeadTest>::new_list_insert_multiple_at_head_and_remove_from_head_test())).0).release().cast())
    };
}

impl ListInsertMultipleAtHeadAndRemoveFromHeadTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIST_INSERT_MULTIPLE_AT_HEAD_AND_REMOVE_FROM_HEAD_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ListInsertMultipleAtHeadAndRemoveFromHeadTestVtable {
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
pub struct ListInsertMultipleAtTailAndRemoveFromMiddleTest {
    pub base: Test,
}

rt::derives!(ListInsertMultipleAtTailAndRemoveFromMiddleTest, base: Test);

impl ListInsertMultipleAtTailAndRemoveFromMiddleTest {
    pub unsafe fn test_body(&self) {
        let list = List::<TestChunk>::new();
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 93);
        expect_eq!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            94
        );
        let size: usize = 10;
        rt::local!(chunks, [TestChunk; 10]);
        rt::construct_array(chunks.cast::<TestChunk>(), rt::len(chunks), |e_8| *e_8.m() = TestChunk::new());
        for i in 0..size {
            list.push_back(chunks.cast::<TestChunk>().add(i));
            {
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<TestChunk>, Ptr<TestChunk>, ()>(c"list.back()".p(), c"&chunks[i]".p(), Ptr::to(&mut list.back_mut()), Ptr::to(&mut chunks.cast::<TestChunk>().add(i))));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/heap/list-unittest.cc".p(),
                            99,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            expect_eq_2!(
                Ptr::to(&mut (i + 1)),
                Ptr::to(&mut list.size()),
                usize,
                usize,
                c"i + 1",
                c"list.size()",
                c"../../test/unittests/heap/list-unittest.cc",
                100
            );
        }
        expect_eq!(
            size.p(),
            Ptr::to(&mut list.size()),
            usize,
            usize,
            c"kSize",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            102
        );
        let mut i = size / 2 - 1;
        let mut j = size / 2;
        while j < size {
            {
                list.remove(chunks.cast::<TestChunk>().add(i));
                expect_eq!(
                    Ptr::to(&mut i.wrapping_mul(2).wrapping_add(1)),
                    Ptr::to(&mut list.size()),
                    usize,
                    usize,
                    c"i * 2 + 1",
                    c"list.size()",
                    c"../../test/unittests/heap/list-unittest.cc",
                    106
                );
                list.remove(chunks.cast::<TestChunk>().add(j));
                expect_eq_2!(
                    Ptr::to(&mut i.wrapping_mul(2)),
                    Ptr::to(&mut list.size()),
                    usize,
                    usize,
                    c"i * 2",
                    c"list.size()",
                    c"../../test/unittests/heap/list-unittest.cc",
                    108
                );
            }
            i = i.wrapping_sub(1);
            j += 1;
        }
        expect_true!(list.empty(), c"../../test/unittests/heap/list-unittest.cc", c"list.Empty()", 110);
        expect_eq_2!(
            Ptr::to(&mut 0),
            Ptr::to(&mut list.size()),
            u32,
            usize,
            c"0u",
            c"list.size()",
            c"../../test/unittests/heap/list-unittest.cc",
            111
        );
    }
}

pub static LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_MIDDLE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_list_insert_multiple_at_tail_and_remove_from_middle_test_test_info() {
    *LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_MIDDLE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"List".p(), rt::zeroed!(allocator<i8>))).0), c"InsertMultipleAtTailAndRemoveFromMiddle".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/heap/list-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 91)).0), get_test_type_id(), SuiteApiResolver::<Test>::get_set_up_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".p(), 91), SuiteApiResolver::<Test>::get_tear_down_case_or_suite(c"../../test/unittests/heap/list-unittest.cc".p(), 91), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrListInsertMultipleAtTailAndRemoveFromMiddleTest>(TestFactoryImpl::<ListInsertMultipleAtTailAndRemoveFromMiddleTest>::new_list_insert_multiple_at_tail_and_remove_from_middle_test())).0).release().cast())
    };
}

impl ListInsertMultipleAtTailAndRemoveFromMiddleTest {
    #[inline]
    pub unsafe fn construct(&self) {
        Test::construct(self);
        self.m().vptr = Ptr::new(rt::table!(LIST_INSERT_MULTIPLE_AT_TAIL_AND_REMOVE_FROM_MIDDLE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { Test::destroy(self); }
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
    type_info: ptr::null(),
    slots: ListInsertMultipleAtTailAndRemoveFromMiddleTestVtable {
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
