// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/base/threaded-list-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_0924_90924, __Cr_unique_ptr_22c7_a713317dbf1322c7, __Cr_unique_ptr_5e8d_95e8d,
    __Cr_unique_ptr_a757_ca757, make_unique_T_712, unique_ptr_26d7, unique_ptr_3450, unique_ptr_3da9, unique_ptr_47ab,
    unique_ptr_5ad5, unique_ptr_7142, unique_ptr_9f6c, unique_ptr_c865, unique_ptr_e10f, unique_ptr_e4d8,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::base::logging::{CmpEQImpl_i32_usize, V8_Fatal, base_CmpEQImpl_T_T_424_52daf, base_CmpEQImpl_T_T_424_a67a9};
use crate::src::base::threaded_list::{
    ThreadedListBase, ThreadedListBase_ConstIterator, ThreadedListBase_Iterator_,
    ThreadedListBase_ThreadedListTestNode_EmptyBase,
};
use crate::src::copies::base::logging::CmpNEImpl_i32_i32;
use crate::test_::unittests::copies::lib::__iterator::advance::advance_Iterator__i32_i32_0;
use crate::test_::unittests::copies::src::base::logging::CmpEQImpl_Iterator__ref_Iterator__ref;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_ThreadedListTest;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, Test_Setup_should_be_spelled_SetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResult;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::{GetBoolAssertionFailureMessage, MakeAndRegisterTestInfo};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestNode {
    pub next_: *mut ThreadedListTestNode,
    pub other_next_: *mut ThreadedListTestNode,
}

impl ThreadedListTestNode {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { next_: std::ptr::null_mut::<Self>(), other_next_: std::ptr::null_mut::<Self>() }
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).next_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTestNode_OtherTraits {
    pub _empty: u8,
}

impl ThreadedListTestNode_OtherTraits {
    #[inline]
    pub unsafe fn next(t: *mut ThreadedListTestNode) -> *mut *mut ThreadedListTestNode {
        ThreadedListTestNode::other_next(t)
    }
}

impl ThreadedListTestNode {
    #[inline]
    pub unsafe fn other_next(this: *mut Self) -> *mut *mut Self { &raw mut (*this).other_next_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest {
    pub base: Test,
    pub nodes: [ThreadedListTestNode; ThreadedListTest::INIT_NODES],
    pub list: ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    pub normal_next_list: ThreadedListBase_ThreadedListTestNode_EmptyBase,
    pub extra_test_list: ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>,
    pub normal_extra_test_list: ThreadedListBase_ThreadedListTestNode_EmptyBase,
    pub extra_test_node_0: ThreadedListTestNode,
    pub extra_test_node_1: ThreadedListTestNode,
    pub extra_test_node_2: ThreadedListTestNode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest),
    pub delete: unsafe fn(*mut ThreadedListTest),
    pub SetUp: unsafe fn(*mut ThreadedListTest),
    pub TearDown: unsafe fn(*mut ThreadedListTest),
    pub TestBody: unsafe fn(*mut ThreadedListTest),
    pub Setup: unsafe fn(*mut ThreadedListTest) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadedListTest_vtable {
        destroy: ThreadedListTest::dtor,
        delete: |p0| unsafe {
            ThreadedListTest::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: ThreadedListTest::SetUp,
        TearDown: ThreadedListTest::TearDown,
        TestBody: |p0| rt::pure_virtual(),
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadedListTest {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Test::dtor(this as *mut Test); }

    pub const INIT_NODES: usize = 5;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        Test::ctor(this as *mut Test);
        (*this).base.vptr = &raw const ThreadedListTest_VTABLE.0.0.slots as *const rt::Table;
        rt::construct_array(
            &raw mut (*this).nodes as *mut ThreadedListTestNode,
            rt::len(&raw const (*this).nodes),
            |e_1| *e_1 = ThreadedListTestNode::new(),
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::ctor(&raw mut (*this).list);
        ThreadedListBase_ThreadedListTestNode_EmptyBase::ctor(&raw mut (*this).normal_next_list);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::ctor(
            &raw mut (*this).extra_test_list,
        );
        ThreadedListBase_ThreadedListTestNode_EmptyBase::ctor(&raw mut (*this).normal_extra_test_list);
        (*this).extra_test_node_0 = ThreadedListTestNode::new();
        (*this).extra_test_node_1 = ThreadedListTestNode::new();
        (*this).extra_test_node_2 = ThreadedListTestNode::new();
    }

    #[inline]
    pub unsafe fn SetUp(this: *mut Self) {
        for i in 0..Self::INIT_NODES {
            *(&raw mut (*this).nodes as *mut ThreadedListTestNode).add(i) = ThreadedListTestNode::new();
        }
        for i in 0..Self::INIT_NODES {
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Add_ThreadedListTestNode_ptr_de0af(&raw mut (*this).list, (&raw mut (*this).nodes as *mut ThreadedListTestNode).add(i));
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_Add_ThreadedListTestNode_ptr_4e01d(
                &raw mut (*this).normal_next_list,
                (&raw mut (*this).nodes as *mut ThreadedListTestNode).add(i),
            );
        }
        // Verify if setup worked
        rt::check!(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
                &raw const (*this).list
            ),
            V8_Fatal,
            c"list.Verify()"
        );
        let _cmp = CmpEQImpl_i32_usize(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).list,
            ),
            Self::INIT_NODES,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == INIT_NODES");
        rt::check!(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_Verify_const_3fe4a(
                &raw const (*this).normal_next_list
            ),
            V8_Fatal,
            c"normal_next_list.Verify()"
        );
        let _cmp = CmpEQImpl_i32_usize(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_LengthForTest_8fa7c(
                &raw mut (*this).normal_next_list,
            ),
            Self::INIT_NODES,
        );
        rt::check!(_cmp, V8_Fatal, c"normal_next_list.LengthForTest() == INIT_NODES");
        (*this).extra_test_node_0 = ThreadedListTestNode::new();
        (*this).extra_test_node_1 = ThreadedListTestNode::new();
        (*this).extra_test_node_2 = ThreadedListTestNode::new();
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Add_ThreadedListTestNode_ptr_de0af(&raw mut (*this).extra_test_list, &raw mut (*this).extra_test_node_0);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Add_ThreadedListTestNode_ptr_de0af(&raw mut (*this).extra_test_list, &raw mut (*this).extra_test_node_1);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Add_ThreadedListTestNode_ptr_de0af(&raw mut (*this).extra_test_list, &raw mut (*this).extra_test_node_2);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).extra_test_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 3");
        rt::check!(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
                &raw const (*this).extra_test_list
            ),
            V8_Fatal,
            c"extra_test_list.Verify()"
        );
        ThreadedListBase_ThreadedListTestNode_EmptyBase::base_Add_ThreadedListTestNode_ptr_4e01d(
            &raw mut (*this).normal_extra_test_list,
            &raw mut (*this).extra_test_node_0,
        );
        ThreadedListBase_ThreadedListTestNode_EmptyBase::base_Add_ThreadedListTestNode_ptr_4e01d(
            &raw mut (*this).normal_extra_test_list,
            &raw mut (*this).extra_test_node_1,
        );
        ThreadedListBase_ThreadedListTestNode_EmptyBase::base_Add_ThreadedListTestNode_ptr_4e01d(
            &raw mut (*this).normal_extra_test_list,
            &raw mut (*this).extra_test_node_2,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_LengthForTest_8fa7c(
                &raw mut (*this).normal_extra_test_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"normal_extra_test_list.LengthForTest() == 3");
        rt::check!(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_Verify_const_3fe4a(
                &raw const (*this).normal_extra_test_list
            ),
            V8_Fatal,
            c"normal_extra_test_list.Verify()"
        );
    }

    #[inline]
    pub unsafe fn TearDown(this: *mut Self) {
        // Check if the normal list threaded through next is still untouched.
        rt::check!(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_Verify_const_3fe4a(
                &raw const (*this).normal_next_list
            ),
            V8_Fatal,
            c"normal_next_list.Verify()"
        );
        let _cmp = CmpEQImpl_i32_usize(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_LengthForTest_8fa7c(
                &raw mut (*this).normal_next_list,
            ),
            Self::INIT_NODES,
        );
        rt::check!(_cmp, V8_Fatal, c"normal_next_list.LengthForTest() == INIT_NODES");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_AtForTest_i32_9c2db(
                &raw mut (*this).normal_next_list,
                0,
            ),
            &raw mut (*this).nodes[0],
        );
        rt::check!(_cmp, V8_Fatal, c"normal_next_list.AtForTest(0) == &nodes[0]");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_AtForTest_i32_9c2db(
                &raw mut (*this).normal_next_list,
                4,
            ),
            &raw mut (*this).nodes[4],
        );
        rt::check!(_cmp, V8_Fatal, c"normal_next_list.AtForTest(4) == &nodes[4]");
        rt::check!(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_Verify_const_3fe4a(
                &raw const (*this).normal_extra_test_list
            ),
            V8_Fatal,
            c"normal_extra_test_list.Verify()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_LengthForTest_8fa7c(
                &raw mut (*this).normal_extra_test_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"normal_extra_test_list.LengthForTest() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_AtForTest_i32_9c2db(
                &raw mut (*this).normal_extra_test_list,
                0,
            ),
            &raw mut (*this).extra_test_node_0,
        );
        rt::check!(_cmp, V8_Fatal, c"normal_extra_test_list.AtForTest(0) == &extra_test_node_0");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase_ThreadedListTestNode_EmptyBase::base_AtForTest_i32_9c2db(
                &raw mut (*this).normal_extra_test_list,
                2,
            ),
            &raw mut (*this).extra_test_node_2,
        );
        rt::check!(_cmp, V8_Fatal, c"normal_extra_test_list.AtForTest(2) == &extra_test_node_2");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Clear(&raw mut (*this).list);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Clear(
            &raw mut (*this).extra_test_list,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Add_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Add_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_Add_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_Add_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_Add_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_Add_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_Add_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_Add_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_Add_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_Add_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_Add_Test_vtable {
            destroy: ThreadedListTest_Add_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_Add_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_Add_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_Add_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            5,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 5");
        let mut new_node = ThreadedListTestNode::new();
        // Add to existing list
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Add_ThreadedListTestNode_ptr_de0af(&raw mut (*this).base.list, &raw mut new_node);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            6,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 6");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                5,
            ),
            &raw mut new_node,
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(5) == &new_node");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Clear(&raw mut (*this).base.list);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 0");
        new_node = ThreadedListTestNode::new();
        // Add to empty list
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Add_ThreadedListTestNode_ptr_de0af(&raw mut (*this).base.list, &raw mut new_node);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                0,
            ),
            &raw mut new_node,
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(0) == &new_node");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_Add_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_Add_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_Add_Test_test_info_() {
    *ThreadedListTest_Add_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_7142);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Add".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                101,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                101,
            ),
            unique_ptr_7142::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_Add_Test>>(TestFactoryImpl::<
                    ThreadedListTest_Add_Test,
                >::internal_new_d508b(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_Add_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_AddFront_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_AddFront_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_AddFront_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_AddFront_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_AddFront_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_AddFront_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_AddFront_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_AddFront_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_AddFront_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_AddFront_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_AddFront_Test_vtable {
            destroy: ThreadedListTest_AddFront_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_AddFront_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_AddFront_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_AddFront_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            5,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 5");
        let mut new_node = ThreadedListTestNode::new();
        // AddFront to existing list
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::AddFront(
            &raw mut (*this).base.list,
            &raw mut new_node,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            6,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 6");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.list,
            ),
            &raw mut new_node,
        );
        rt::check!(_cmp, V8_Fatal, c"list.first() == &new_node");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Clear(&raw mut (*this).base.list);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 0");
        new_node = ThreadedListTestNode::new();
        // AddFront to empty list
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::AddFront(
            &raw mut (*this).base.list,
            &raw mut new_node,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            1,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 1");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.list,
            ),
            &raw mut new_node,
        );
        rt::check!(_cmp, V8_Fatal, c"list.first() == &new_node");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_AddFront_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_AddFront_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_AddFront_Test_test_info_() {
    *ThreadedListTest_AddFront_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_5ad5);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"AddFront".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                121,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                121,
            ),
            unique_ptr_5ad5::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_AddFront_Test>>(TestFactoryImpl::<
                    ThreadedListTest_AddFront_Test,
                >::internal_new_6df25(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_AddFront_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_DropHead_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_DropHead_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_DropHead_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_DropHead_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_DropHead_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_DropHead_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_DropHead_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_DropHead_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_DropHead_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_DropHead_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_DropHead_Test_vtable {
            destroy: ThreadedListTest_DropHead_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_DropHead_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_DropHead_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_DropHead_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.extra_test_list,
            ),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.first() == &extra_test_node_0");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_DropHead_f4871(
            &raw mut (*this).base.extra_test_list,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.extra_test_list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.extra_test_list,
            ),
            &raw mut (*this).base.extra_test_node_1,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.first() == &extra_test_node_1");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 2");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_DropHead_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_DropHead_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_DropHead_Test_test_info_() {
    *ThreadedListTest_DropHead_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_9f6c);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"DropHead".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                141,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                141,
            ),
            unique_ptr_9f6c::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_DropHead_Test>>(TestFactoryImpl::<
                    ThreadedListTest_DropHead_Test,
                >::internal_new_220bb(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_DropHead_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Append_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Append_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_Append_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_Append_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_Append_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_Append_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_Append_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_Append_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_Append_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_Append_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_Append_Test_vtable {
            destroy: ThreadedListTest_Append_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_Append_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_Append_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_Append_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let initial_extra_list_end = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::end(
            &raw mut (*this).base.extra_test_list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            5,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 5");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Append(
            &raw mut (*this).base.list,
            &raw mut (*this).base.extra_test_list,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.extra_test_list,
        );
        rt::check!(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::is_empty(
                &raw const (*this).base.extra_test_list
            ),
            V8_Fatal,
            c"extra_test_list.is_empty()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            8,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 8");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                4,
            ),
            &raw mut (*this).base.nodes[4],
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(4) == &nodes[4]");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                5,
            ),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(5) == &extra_test_node_0");
        let _cmp = CmpEQImpl_Iterator__ref_Iterator__ref(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::end(&raw mut (*this).base.list),
            initial_extra_list_end,
        );
        rt::check!(_cmp, V8_Fatal, c"list.end() == initial_extra_list_end");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_Append_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_Append_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_Append_Test_test_info_() {
    *ThreadedListTest_Append_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e4d8);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Append".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                150,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                150,
            ),
            unique_ptr_e4d8::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_Append_Test>>(TestFactoryImpl::<
                    ThreadedListTest_Append_Test,
                >::internal_new_4f36c(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_Append_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_AppendOutOfScope_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_AppendOutOfScope_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_AppendOutOfScope_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_AppendOutOfScope_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_AppendOutOfScope_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_AppendOutOfScope_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_AppendOutOfScope_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_AppendOutOfScope_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_AppendOutOfScope_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadedListTest_AppendOutOfScope_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadedListTest_AppendOutOfScope_Test_vtable {
        destroy: ThreadedListTest_AppendOutOfScope_Test::dtor,
        delete: |p0| unsafe {
            ThreadedListTest_AppendOutOfScope_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
        TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
        TestBody: ThreadedListTest_AppendOutOfScope_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadedListTest_AppendOutOfScope_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut local_extra_test_node_0 = ThreadedListTestNode::new();
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            5,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 5");
        {
            rt::local!(scoped_extra_test_list, ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>);
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::ctor(scoped_extra_test_list);
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Append(
                &raw mut (*this).base.list,
                scoped_extra_test_list,
            );
        }
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Add_ThreadedListTestNode_ptr_de0af(&raw mut (*this).base.list, &raw mut local_extra_test_node_0);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            6,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 6");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                4,
            ),
            &raw mut (*this).base.nodes[4],
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(4) == &nodes[4]");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                5,
            ),
            &raw mut local_extra_test_node_0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(5) == &local_extra_test_node_0");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_AppendOutOfScope_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_AppendOutOfScope_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_AppendOutOfScope_Test_test_info_() {
    *ThreadedListTest_AppendOutOfScope_Test_test_info_.start() =
        {
            rt::temp!(t_1, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, __Cr_unique_ptr_a757_ca757);
            <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"AppendOutOfScope".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            <basic_string<i8>>::ctor_0(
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
                GetTypeId_ThreadedListTest(),
                SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                    163,
                ),
                SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                    163,
                ),
                __Cr_unique_ptr_a757_ca757::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_AppendOutOfScope_Test>>(
                        TestFactoryImpl::<ThreadedListTest_AppendOutOfScope_Test>::internal_new_d8303(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl ThreadedListTest_AppendOutOfScope_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Prepend_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Prepend_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_Prepend_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_Prepend_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_Prepend_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_Prepend_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_Prepend_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_Prepend_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_Prepend_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_Prepend_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_Prepend_Test_vtable {
            destroy: ThreadedListTest_Prepend_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_Prepend_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_Prepend_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_Prepend_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            5,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 5");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Prepend(
            &raw mut (*this).base.list,
            &raw mut (*this).base.extra_test_list,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.extra_test_list,
        );
        rt::check!(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::is_empty(
                &raw const (*this).base.extra_test_list
            ),
            V8_Fatal,
            c"extra_test_list.is_empty()"
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            8,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 8");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.list,
            ),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.first() == &extra_test_node_0");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                2,
            ),
            &raw mut (*this).base.extra_test_node_2,
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(2) == &extra_test_node_2");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                3,
            ),
            &raw mut (*this).base.nodes[0],
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(3) == &nodes[0]");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_Prepend_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_Prepend_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_Prepend_Test_test_info_() {
    *ThreadedListTest_Prepend_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_c865);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Prepend".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                180,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                180,
            ),
            unique_ptr_c865::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_Prepend_Test>>(TestFactoryImpl::<
                    ThreadedListTest_Prepend_Test,
                >::internal_new_017c3(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_Prepend_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Clear_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Clear_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_Clear_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_Clear_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_Clear_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_Clear_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_Clear_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_Clear_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_Clear_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_Clear_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_Clear_Test_vtable {
            destroy: ThreadedListTest_Clear_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_Clear_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_Clear_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_Clear_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = CmpNEImpl_i32_i32(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() != 0");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Clear(&raw mut (*this).base.list);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 0");
        rt::check!(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.list
            )
            .is_null(),
            V8_Fatal,
            c"(list.first()) == nullptr"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_Clear_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_Clear_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_Clear_Test_test_info_() {
    *ThreadedListTest_Clear_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_5e8d_95e8d);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Clear".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                192,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                192,
            ),
            __Cr_unique_ptr_5e8d_95e8d::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_Clear_Test>>(TestFactoryImpl::<
                    ThreadedListTest_Clear_Test,
                >::internal_new_da0d7(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_Clear_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_MoveAssign_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_MoveAssign_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_MoveAssign_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_MoveAssign_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_MoveAssign_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_MoveAssign_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_MoveAssign_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_MoveAssign_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_MoveAssign_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_MoveAssign_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_MoveAssign_Test_vtable {
            destroy: ThreadedListTest_MoveAssign_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_MoveAssign_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_MoveAssign_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_MoveAssign_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(m_list, ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::ctor(m_list);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 3");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_assign(
            m_list,
            &raw mut (*this).base.extra_test_list,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(m_list);
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(m_list),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, V8_Fatal, c"m_list.first() == &extra_test_node_0");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                m_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"m_list.LengthForTest() == 3");
        // move assign from empty list
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Clear(
            &raw mut (*this).base.extra_test_list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 0");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_assign(
            m_list,
            &raw mut (*this).base.extra_test_list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                m_list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"m_list.LengthForTest() == 0");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(m_list);
        rt::check!(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(m_list).is_null(),
            V8_Fatal,
            c"(m_list.first()) == nullptr"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_MoveAssign_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_MoveAssign_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_MoveAssign_Test_test_info_() {
    *ThreadedListTest_MoveAssign_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_0924_90924);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveAssign".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                199,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                199,
            ),
            __Cr_unique_ptr_0924_90924::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_MoveAssign_Test>>(TestFactoryImpl::<
                    ThreadedListTest_MoveAssign_Test,
                >::internal_new_4714a(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_MoveAssign_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_MoveCtor_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_MoveCtor_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_MoveCtor_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_MoveCtor_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_MoveCtor_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_MoveCtor_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_MoveCtor_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_MoveCtor_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_MoveCtor_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_MoveCtor_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_MoveCtor_Test_vtable {
            destroy: ThreadedListTest_MoveCtor_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_MoveCtor_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_MoveCtor_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_MoveCtor_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 3");
        rt::local!(m_list, ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::ctor_ThreadedListBase_fd94_ref(
            m_list,
            &raw mut (*this).base.extra_test_list,
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(m_list);
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                m_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"m_list.LengthForTest() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(m_list),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, V8_Fatal, c"m_list.first() == &extra_test_node_0");
        // move construct from empty list
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Clear(
            &raw mut (*this).base.extra_test_list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 0");
        rt::local!(m_list2, ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::ctor_ThreadedListBase_fd94_ref(
            m_list2,
            &raw mut (*this).base.extra_test_list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                m_list2,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"m_list2.LengthForTest() == 0");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(m_list2);
        rt::check!(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(m_list2).is_null(),
            V8_Fatal,
            c"(m_list2.first()) == nullptr"
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_MoveCtor_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_MoveCtor_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_MoveCtor_Test_test_info_() {
    *ThreadedListTest_MoveCtor_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_22c7_a713317dbf1322c7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"MoveCtor".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                218,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                218,
            ),
            __Cr_unique_ptr_22c7_a713317dbf1322c7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_MoveCtor_Test>>(TestFactoryImpl::<
                    ThreadedListTest_MoveCtor_Test,
                >::internal_new_4a4ff(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_MoveCtor_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Remove_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Remove_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_Remove_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_Remove_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_Remove_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_Remove_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_Remove_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_Remove_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_Remove_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_Remove_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_Remove_Test_vtable {
            destroy: ThreadedListTest_Remove_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_Remove_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_Remove_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_Remove_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            5,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 5");
        // Remove first
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.list,
            ),
            &raw mut (*this).base.nodes[0],
        );
        rt::check!(_cmp, V8_Fatal, c"list.first() == &nodes[0]");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Remove_ThreadedListTestNode_ptr(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[0],
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.list,
            ),
            &raw mut (*this).base.nodes[1],
        );
        rt::check!(_cmp, V8_Fatal, c"list.first() == &nodes[1]");
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            4,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 4");
        // Remove middle
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Remove_ThreadedListTestNode_ptr(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[2],
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 3");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.list,
            ),
            &raw mut (*this).base.nodes[1],
        );
        rt::check!(_cmp, V8_Fatal, c"list.first() == &nodes[1]");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                1,
            ),
            &raw mut (*this).base.nodes[3],
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(1) == &nodes[3]");
        // Remove last
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Remove_ThreadedListTestNode_ptr(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[4],
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 2");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                &raw const (*this).base.list,
            ),
            &raw mut (*this).base.nodes[1],
        );
        rt::check!(_cmp, V8_Fatal, c"list.first() == &nodes[1]");
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_AtForTest_i32_ea3a1(
                &raw mut (*this).base.list,
                1,
            ),
            &raw mut (*this).base.nodes[3],
        );
        rt::check!(_cmp, V8_Fatal, c"list.AtForTest(1) == &nodes[3]");
        // Remove rest
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Remove_ThreadedListTestNode_ptr(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[1],
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Remove_ThreadedListTestNode_ptr(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[3],
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 0");
        // Remove not found
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Remove_ThreadedListTestNode_ptr(
            &raw mut (*this).base.list,
            &raw mut (*this).base.nodes[4],
        );
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"list.LengthForTest() == 0");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_Remove_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_Remove_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_Remove_Test_test_info_() {
    *ThreadedListTest_Remove_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_26d7);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Remove".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                238,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                238,
            ),
            unique_ptr_26d7::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_Remove_Test>>(TestFactoryImpl::<
                    ThreadedListTest_Remove_Test,
                >::internal_new_70265(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_Remove_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Rewind_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_Rewind_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_Rewind_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_Rewind_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_Rewind_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_Rewind_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_Rewind_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_Rewind_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_Rewind_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_Rewind_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_Rewind_Test_vtable {
            destroy: ThreadedListTest_Rewind_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_Rewind_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_Rewind_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_Rewind_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            3,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 3");
        let mut iter = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_begin_1acd5(
            &raw mut (*this).base.extra_test_list,
        );
        while !{
            let a_1 = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::end(
                &raw mut (*this).base.extra_test_list,
            );
            iter.op_eq(a_1)
        } {
            if *ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(
                &raw mut iter,
            ) == &raw mut (*this).base.extra_test_node_2
            {
                ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Rewind(
                    &raw mut (*this).base.extra_test_list,
                    iter,
                );
                break;
            }
            ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_1f8bc(
                &raw mut iter,
            );
        }
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            2,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 2");
        let mut iter = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_begin_1acd5(
            &raw mut (*this).base.extra_test_list,
        );
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            *ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(
                &raw mut iter,
            ),
            &raw mut (*this).base.extra_test_node_0,
        );
        rt::check!(_cmp, V8_Fatal, c"*iter == &extra_test_node_0");
        advance_Iterator__i32_i32_0(&raw mut iter, 1);
        let _cmp = base_CmpEQImpl_T_T_424_a67a9::<ThreadedListTestNode>(
            *ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(
                &raw mut iter,
            ),
            &raw mut (*this).base.extra_test_node_1,
        );
        rt::check!(_cmp, V8_Fatal, c"*iter == &extra_test_node_1");
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::Rewind(
            &raw mut (*this).base.extra_test_list,
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_begin_1acd5(
                &raw mut (*this).base.extra_test_list,
            ),
        );
        let _cmp = base_CmpEQImpl_T_T_424_52daf(
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                &raw mut (*this).base.extra_test_list,
            ),
            0,
        );
        rt::check!(_cmp, V8_Fatal, c"extra_test_list.LengthForTest() == 0");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_Rewind_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_Rewind_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_Rewind_Test_test_info_() {
    *ThreadedListTest_Rewind_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_e10f);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Rewind".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                274,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                274,
            ),
            unique_ptr_e10f::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_Rewind_Test>>(TestFactoryImpl::<
                    ThreadedListTest_Rewind_Test,
                >::internal_new_2a0fc(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_Rewind_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_IterComp_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_IterComp_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_IterComp_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_IterComp_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_IterComp_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_IterComp_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_IterComp_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_IterComp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_IterComp_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_IterComp_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_IterComp_Test_vtable {
            destroy: ThreadedListTest_IterComp_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_IterComp_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_IterComp_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_IterComp_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(c_list, ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::ctor_ThreadedListBase_fd94_ref(
            c_list,
            &raw mut (*this).base.extra_test_list,
        );
        let mut found_first = false;
        let mut iter =
            ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_begin_1acd5(c_list);
        while !{
            let a_1 = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::end(c_list);
            iter.op_eq(a_1)
        } {
            // This triggers the operator== on the iterator
            if iter.op_eq(ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_begin_1acd5(
                c_list,
            )) {
                found_first = true;
            }
            ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_1f8bc(
                &raw mut iter,
            );
        }
        rt::check!(found_first, V8_Fatal, c"found_first");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_IterComp_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_IterComp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_IterComp_Test_test_info_() {
    *ThreadedListTest_IterComp_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3da9);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"IterComp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                293,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                293,
            ),
            unique_ptr_3da9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_IterComp_Test>>(TestFactoryImpl::<
                    ThreadedListTest_IterComp_Test,
                >::internal_new_63c03(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_IterComp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_ConstIterComp_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_ConstIterComp_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_ConstIterComp_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_ConstIterComp_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_ConstIterComp_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_ConstIterComp_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_ConstIterComp_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_ConstIterComp_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_ConstIterComp_Test_VTABLE: rt::Const<(
    rt::VTable<ThreadedListTest_ConstIterComp_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ThreadedListTest_ConstIterComp_Test_vtable {
        destroy: ThreadedListTest_ConstIterComp_Test::dtor,
        delete: |p0| unsafe {
            ThreadedListTest_ConstIterComp_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
        TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
        TestBody: ThreadedListTest_ConstIterComp_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl ThreadedListTest_ConstIterComp_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(c_list, ThreadedListBase<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>);
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::ctor_ThreadedListBase_fd94_ref(
            c_list,
            &raw mut (*this).base.extra_test_list,
        );
        let mut found_first = false;
        let mut iter = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::begin_const(c_list);
        while !{
            let a_1 = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::end_const(c_list);
            iter.op_eq(a_1)
        } {
            // This triggers the operator== on the iterator
            if iter
                .op_eq(ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::begin_const(c_list))
            {
                found_first = true;
            }
            ThreadedListBase_ConstIterator::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_3e14b(
                &raw mut iter,
            );
        }
        rt::check!(found_first, V8_Fatal, c"found_first");
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_ConstIterComp_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_ConstIterComp_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_ConstIterComp_Test_test_info_() {
    *ThreadedListTest_ConstIterComp_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3450);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"ConstIterComp".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                306,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                306,
            ),
            unique_ptr_3450::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<ThreadedListTest_ConstIterComp_Test>>(TestFactoryImpl::<
                        ThreadedListTest_ConstIterComp_Test,
                    >::internal_new_23f99(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_ConstIterComp_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_RemoveAt_Test {
    pub base: ThreadedListTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThreadedListTest_RemoveAt_Test_vtable {
    pub destroy: unsafe fn(*mut ThreadedListTest_RemoveAt_Test),
    pub delete: unsafe fn(*mut ThreadedListTest_RemoveAt_Test),
    pub SetUp: unsafe fn(*mut ThreadedListTest_RemoveAt_Test),
    pub TearDown: unsafe fn(*mut ThreadedListTest_RemoveAt_Test),
    pub TestBody: unsafe fn(*mut ThreadedListTest_RemoveAt_Test),
    pub Setup: unsafe fn(*mut ThreadedListTest_RemoveAt_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static ThreadedListTest_RemoveAt_Test_VTABLE: rt::Const<(rt::VTable<ThreadedListTest_RemoveAt_Test_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ThreadedListTest_RemoveAt_Test_vtable {
            destroy: ThreadedListTest_RemoveAt_Test::dtor,
            delete: |p0| unsafe {
                ThreadedListTest_RemoveAt_Test::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            SetUp: |p0| unsafe { ThreadedListTest::SetUp(p0 as *mut ThreadedListTest) },
            TearDown: |p0| unsafe { ThreadedListTest::TearDown(p0 as *mut ThreadedListTest) },
            TestBody: ThreadedListTest_RemoveAt_Test::TestBody,
            Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
        },
    },));

impl ThreadedListTest_RemoveAt_Test {
    pub unsafe fn TestBody(this: *mut Self) {
        let mut it = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_begin_1acd5(
            &raw mut (*this).base.list,
        );
        // Removing first
        let mut to_remove = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
            &raw const (*this).base.list,
        );
        it = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_RemoveAt_Iterator__8b41f(
            &raw mut (*this).base.list,
            it,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"to_remove".as_ptr(),
                c"&nodes[0]".as_ptr(),
                &raw const to_remove,
                &&raw mut (*this).base.nodes[0],
            );
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_1, Message);
                    rt::temp!(t_3, AssertHelper);
                    Message::ctor(t_1.p());
                    let a_2 = t_1.live() as *const Message;
                    AssertHelper::ctor(
                        t_3.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        325,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_3.live(), a_2);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"list.first()".as_ptr(),
                c"&nodes[1]".as_ptr(),
                &ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::first(
                    &raw const (*this).base.list,
                ),
                &&raw mut (*this).base.nodes[1],
            );
            let _gtest_ar_2 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_4, Message);
                    rt::temp!(t_6, AssertHelper);
                    Message::ctor(t_4.p());
                    let a_5 = t_4.live() as *const Message;
                    AssertHelper::ctor(
                        t_6.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        326,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_04098(
                &raw mut gtest_ar,
                c"it".as_ptr(),
                c"list.begin()".as_ptr(),
                &raw const it,
                &ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_begin_1acd5(
                    &raw mut (*this).base.list,
                ),
            );
            let _gtest_ar_3 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_7, Message);
                    rt::temp!(t_9, AssertHelper);
                    Message::ctor(t_7.p());
                    let a_8 = t_7.live() as *const Message;
                    AssertHelper::ctor(
                        t_9.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        327,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_9.live(), a_8);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"&nodes[1]".as_ptr(),
                ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(
                    &raw mut it,
                ),
                &&raw mut (*this).base.nodes[1],
            );
            let _gtest_ar_4 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_10, Message);
                    rt::temp!(t_12, AssertHelper);
                    Message::ctor(t_10.p());
                    let a_11 = t_10.live() as *const Message;
                    AssertHelper::ctor(
                        t_12.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        328,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_12.live(), a_11);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*ThreadedListTestNode::OtherTraits::next(to_remove)".as_ptr(),
                c"nullptr".as_ptr(),
                ThreadedListTestNode_OtherTraits::next(to_remove),
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_5 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_13, Message);
                    rt::temp!(t_15, AssertHelper);
                    Message::ctor(t_13.p());
                    let a_14 = t_13.live() as *const Message;
                    AssertHelper::ctor(
                        t_15.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        329,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_15.live(), a_14);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ThreadedListBase::<
                    ThreadedListTestNode,
                    ThreadedListTestNode_OtherTraits,
                >::Contains(
                    &raw mut (*this).base.list, to_remove
                )),
                expected_result: false,
            };
            let _gtest_are_ = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_16, Message);
                    rt::temp!(t_19, basic_string<i8>);
                    rt::temp!(t_18, AssertHelper);
                    Message::ctor(t_16.p());
                    let a_17 = t_16.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_18.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        330,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_19.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Contains(to_remove)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_19.live()
                        }),
                    );
                    AssertHelper::op_assign(t_18.live(), a_17);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"list.LengthForTest()".as_ptr(),
                c"4".as_ptr(),
                &ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                    &raw mut (*this).base.list,
                ),
                &4,
            );
            let _gtest_ar_6 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_20, Message);
                    rt::temp!(t_22, AssertHelper);
                    Message::ctor(t_20.p());
                    let a_21 = t_20.live() as *const Message;
                    AssertHelper::ctor(
                        t_22.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        331,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_22.live(), a_21);
                }
            }
        }
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        // Removing in the middle
        ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_1f8bc(
            &raw mut it,
        );
        to_remove = *ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(
            &raw mut it,
        );
        it = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_RemoveAt_Iterator__8b41f(
            &raw mut (*this).base.list,
            it,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*it".as_ptr(),
                c"&nodes[3]".as_ptr(),
                ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(
                    &raw mut it,
                ),
                &&raw mut (*this).base.nodes[3],
            );
            let _gtest_ar_7 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_23, Message);
                    rt::temp!(t_25, AssertHelper);
                    Message::ctor(t_23.p());
                    let a_24 = t_23.live() as *const Message;
                    AssertHelper::ctor(
                        t_25.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        338,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_25.live(), a_24);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ThreadedListBase::<
                    ThreadedListTestNode,
                    ThreadedListTestNode_OtherTraits,
                >::Contains(
                    &raw mut (*this).base.list, to_remove
                )),
                expected_result: false,
            };
            let _gtest_are__2 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_26, Message);
                    rt::temp!(t_29, basic_string<i8>);
                    rt::temp!(t_28, AssertHelper);
                    Message::ctor(t_26.p());
                    let a_27 = t_26.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_28.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        339,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_29.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Contains(to_remove)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_29.live()
                        }),
                    );
                    AssertHelper::op_assign(t_28.live(), a_27);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*ThreadedListTestNode::OtherTraits::next(to_remove)".as_ptr(),
                c"nullptr".as_ptr(),
                ThreadedListTestNode_OtherTraits::next(to_remove),
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_8 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_30, Message);
                    rt::temp!(t_32, AssertHelper);
                    Message::ctor(t_30.p());
                    let a_31 = t_30.live() as *const Message;
                    AssertHelper::ctor(
                        t_32.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        340,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_32.live(), a_31);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*ThreadedListTestNode::OtherTraits::next(&nodes[1])".as_ptr(),
                c"&nodes[3]".as_ptr(),
                ThreadedListTestNode_OtherTraits::next(&raw mut (*this).base.nodes[1]),
                &&raw mut (*this).base.nodes[3],
            );
            let _gtest_ar_9 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_33, Message);
                    rt::temp!(t_35, AssertHelper);
                    Message::ctor(t_33.p());
                    let a_34 = t_33.live() as *const Message;
                    AssertHelper::ctor(
                        t_35.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        341,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_35.live(), a_34);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"list.LengthForTest()".as_ptr(),
                c"3".as_ptr(),
                &ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                    &raw mut (*this).base.list,
                ),
                &3,
            );
            let _gtest_ar_10 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_36, Message);
                    rt::temp!(t_38, AssertHelper);
                    Message::ctor(t_36.p());
                    let a_37 = t_36.live() as *const Message;
                    AssertHelper::ctor(
                        t_38.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        342,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_38.live(), a_37);
                }
            }
        }
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
        // Removing last
        ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_op_inc_1f8bc(
            &raw mut it,
        );
        to_remove = *ThreadedListBase_Iterator_::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::op_deref(
            &raw mut it,
        );
        it = ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_RemoveAt_Iterator__8b41f(
            &raw mut (*this).base.list,
            it,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_Iterator__Iterator__i8_ptr_i8_ptr_Iterator__ref_Iterator__ref_1415_04098(
                &raw mut gtest_ar,
                c"it".as_ptr(),
                c"list.end()".as_ptr(),
                &raw const it,
                &ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::end(
                    &raw mut (*this).base.list,
                ),
            );
            let _gtest_ar_11 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_39, Message);
                    rt::temp!(t_41, AssertHelper);
                    Message::ctor(t_39.p());
                    let a_40 = t_39.live() as *const Message;
                    AssertHelper::ctor(
                        t_41.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        349,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_41.live(), a_40);
                }
            }
        }
        {
            let mut gtest_are_ = AssertionResultExpectation {
                assertion_result: AssertionResult::new_bool_0(ThreadedListBase::<
                    ThreadedListTestNode,
                    ThreadedListTestNode_OtherTraits,
                >::Contains(
                    &raw mut (*this).base.list, to_remove
                )),
                expected_result: false,
            };
            let _gtest_are__3 = rt::guard(&raw mut gtest_are_);
            if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                {
                    rt::temp!(t_42, Message);
                    rt::temp!(t_45, basic_string<i8>);
                    rt::temp!(t_44, AssertHelper);
                    Message::ctor(t_42.p());
                    let a_43 = t_42.live() as *const Message;
                    AssertHelper::ctor_string_view(
                        t_44.p(),
                        TestPartResult::kNonFatalFailure,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                            __size_: 51,
                            _of: std::marker::PhantomData,
                        },
                        350,
                        <basic_string<i8>>::to_string_view({
                            GetBoolAssertionFailureMessage(
                                t_45.p(),
                                &raw const gtest_are_.assertion_result,
                                c"list.Contains(to_remove)".as_ptr(),
                                c"true".as_ptr(),
                                c"false".as_ptr(),
                            );
                            t_45.live()
                        }),
                    );
                    AssertHelper::op_assign(t_44.live(), a_43);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::internal_Compare_i8_ptr_i8_ptr_T_mutrtcvoid_ref_1415_9af2b::<ThreadedListTestNode>(
                &raw mut gtest_ar,
                c"*ThreadedListTestNode::OtherTraits::next(&nodes[4])".as_ptr(),
                c"nullptr".as_ptr(),
                ThreadedListTestNode_OtherTraits::next(&raw mut (*this).base.nodes[4]),
                &std::ptr::null_mut::<rt::c_void>(),
            );
            let _gtest_ar_12 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_46, Message);
                    rt::temp!(t_48, AssertHelper);
                    Message::ctor(t_46.p());
                    let a_47 = t_46.live() as *const Message;
                    AssertHelper::ctor(
                        t_48.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        351,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_48.live(), a_47);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::Compare_i32_i32(
                &raw mut gtest_ar,
                c"list.LengthForTest()".as_ptr(),
                c"2".as_ptr(),
                &ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_LengthForTest_9675f(
                    &raw mut (*this).base.list,
                ),
                &2,
            );
            let _gtest_ar_13 = rt::guard(&raw mut gtest_ar);
            if !AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t_49, Message);
                    rt::temp!(t_51, AssertHelper);
                    Message::ctor(t_49.p());
                    let a_50 = t_49.live() as *const Message;
                    AssertHelper::ctor(
                        t_51.p(),
                        TestPartResult::kNonFatalFailure,
                        c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                        352,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_51.live(), a_50);
                }
            }
        }
        ThreadedListBase::<ThreadedListTestNode, ThreadedListTestNode_OtherTraits>::base_Verify_const_83019(
            &raw const (*this).base.list,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        ThreadedListTest::ctor(this as *mut ThreadedListTest);
        (*this).base.base.vptr = &raw const ThreadedListTest_RemoveAt_Test_VTABLE.0.0.slots as *const rt::Table;
    }
}

pub static ThreadedListTest_RemoveAt_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_ThreadedListTest_RemoveAt_Test_test_info_() {
    *ThreadedListTest_RemoveAt_Test_test_info_.start() = {
        rt::temp!(t_1, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_47ab);
        <basic_string<i8>>::ctor_0(t_1.p(), c"ThreadedListTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"RemoveAt".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        <basic_string<i8>>::ctor_0(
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
            GetTypeId_ThreadedListTest(),
            SuiteApiResolver::<ThreadedListTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                319,
            ),
            SuiteApiResolver::<ThreadedListTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/base/threaded-list-unittest.cc".as_ptr(),
                319,
            ),
            unique_ptr_47ab::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<ThreadedListTest_RemoveAt_Test>>(TestFactoryImpl::<
                    ThreadedListTest_RemoveAt_Test,
                >::internal_new_99724(
                ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl ThreadedListTest_RemoveAt_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ThreadedListTest::dtor(this as *mut ThreadedListTest); }
}
