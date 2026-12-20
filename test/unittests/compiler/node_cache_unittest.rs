// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-cache-unittest.cc

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_69a9_069a9, __Cr_unique_ptr_7dff_07dff, make_unique_T_712, unique_ptr_0934, unique_ptr_33ed,
    unique_ptr_3a10, unique_ptr_466e, unique_ptr_6a89,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_cache::NodeCache;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ContainsMatcher_Node_ptr, Contains_Node_ptr,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::CmpHelperLT_i32_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::GetTypeId_GraphTest;
use crate::test_::unittests::test_utils::{TestWithNativeContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, internal_MakePredicateFormatterFromMatcher_T_1737_827cb,
};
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
pub struct NodeCacheTest_Int32Constant_back_to_back_Test {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int32Constant_back_to_back_Test_vtable {
    pub destroy: unsafe fn(*mut NodeCacheTest_Int32Constant_back_to_back_Test),
    pub delete: unsafe fn(*mut NodeCacheTest_Int32Constant_back_to_back_Test),
    pub SetUp: unsafe fn(*mut NodeCacheTest_Int32Constant_back_to_back_Test),
    pub TearDown: unsafe fn(*mut NodeCacheTest_Int32Constant_back_to_back_Test),
    pub TestBody: unsafe fn(*mut NodeCacheTest_Int32Constant_back_to_back_Test),
    pub Setup: unsafe fn(*mut NodeCacheTest_Int32Constant_back_to_back_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeCacheTest_Int32Constant_back_to_back_Test_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTest_Int32Constant_back_to_back_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTest_Int32Constant_back_to_back_Test_vtable {
        destroy: NodeCacheTest_Int32Constant_back_to_back_Test::dtor,
        delete: |p0| unsafe {
            NodeCacheTest_Int32Constant_back_to_back_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeCacheTest_Int32Constant_back_to_back_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeCacheTest_Int32Constant_back_to_back_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NodeCacheTest_Int32Constant_back_to_back_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cache, NodeCache<i32>);
        NodeCache::<i32>::ctor(
            cache,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _cache = rt::guard(cache);
        let mut i: i32 = -2000000000;
        while i < 2000000000 {
            let pos = NodeCache::<i32>::Find(cache, i);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!pos.is_null()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            24,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"pos != nullptr".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            for _ in 0..3i32 {
                let npos = NodeCache::<i32>::Find(cache, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<*mut Node>(
                        &raw mut gtest_ar,
                        c"pos".as_ptr(),
                        c"npos".as_ptr(),
                        &raw const pos,
                        &raw const npos,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                27,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
            }
            i = i.wrapping_add(3315177);
        }
    }
}

pub static NodeCacheTest_Int32Constant_back_to_back_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeCacheTest_Int32Constant_back_to_back_Test_test_info_() {
    *NodeCacheTest_Int32Constant_back_to_back_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_69a9_069a9);
        string::ctor_0(t_1.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32Constant_back_to_back".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    19,
                );
                t_2.live()
            },
            GetTypeId_GraphTest(),
            SuiteApiResolver::<GraphTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<GraphTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                19,
            ),
            __Cr_unique_ptr_69a9_069a9::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeCacheTest_Int32Constant_back_to_back_Test>>(
                    TestFactoryImpl::<NodeCacheTest_Int32Constant_back_to_back_Test>::internal_new_bfca8(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTest_Int32Constant_back_to_back_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int32Constant_five_Test {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int32Constant_five_Test_vtable {
    pub destroy: unsafe fn(*mut NodeCacheTest_Int32Constant_five_Test),
    pub delete: unsafe fn(*mut NodeCacheTest_Int32Constant_five_Test),
    pub SetUp: unsafe fn(*mut NodeCacheTest_Int32Constant_five_Test),
    pub TearDown: unsafe fn(*mut NodeCacheTest_Int32Constant_five_Test),
    pub TestBody: unsafe fn(*mut NodeCacheTest_Int32Constant_five_Test),
    pub Setup: unsafe fn(*mut NodeCacheTest_Int32Constant_five_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeCacheTest_Int32Constant_five_Test_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTest_Int32Constant_five_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTest_Int32Constant_five_Test_vtable {
        destroy: NodeCacheTest_Int32Constant_five_Test::dtor,
        delete: |p0| unsafe {
            NodeCacheTest_Int32Constant_five_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeCacheTest_Int32Constant_five_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeCacheTest_Int32Constant_five_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NodeCacheTest_Int32Constant_five_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cache, NodeCache<i32>);
        NodeCache::<i32>::ctor(
            cache,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _cache = rt::guard(cache);
        let mut constants: [i32; 5] = [i32::MIN, -77, 0, 1, -1];
        rt::local!(nodes, [*mut Node; size_of::<[i8; 5]>()]);
        let mut i: usize = 0;
        while i < rt::len(&raw const constants) {
            let k = *(&raw mut constants as *mut i32).add(i);
            let node = TFGraph::NewNode(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), k),
            );
            let p_1 = (nodes as *mut *mut Node).add(i);
            *p_1 = node;
            *NodeCache::<i32>::Find(cache, k) = *p_1;
            i = i.wrapping_add(1);
        }
        let mut i: usize = 0;
        while i < rt::len(&raw const constants) {
            let k = *(&raw mut constants as *mut i32).add(i);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                    &raw mut gtest_ar,
                    c"nodes[i]".as_ptr(),
                    c"*cache.Find(k)".as_ptr(),
                    (nodes as *mut *mut Node).add(i),
                    NodeCache::<i32>::Find(cache, k),
                );
                let _gtest_ar = rt::guard(&raw mut gtest_ar);
                if !AssertionResult::to_bool(&raw const gtest_ar) {
                    {
                        rt::temp!(t_2, Message);
                        rt::temp!(t_4, AssertHelper);
                        Message::ctor(t_2.p());
                        let a_3 = t_2.live() as *const Message;
                        AssertHelper::ctor(
                            t_4.p(),
                            TestPartResult::kNonFatalFailure,
                            c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::op_assign(t_4.live(), a_3);
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static NodeCacheTest_Int32Constant_five_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeCacheTest_Int32Constant_five_Test_test_info_() {
    *NodeCacheTest_Int32Constant_five_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_33ed);
        string::ctor_0(t_1.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32Constant_five".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    33,
                );
                t_2.live()
            },
            GetTypeId_GraphTest(),
            SuiteApiResolver::<GraphTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<GraphTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                33,
            ),
            unique_ptr_33ed::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<NodeCacheTest_Int32Constant_five_Test>>(TestFactoryImpl::<
                        NodeCacheTest_Int32Constant_five_Test,
                    >::internal_new_d1000(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTest_Int32Constant_five_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int32Constant_hits_Test {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int32Constant_hits_Test_vtable {
    pub destroy: unsafe fn(*mut NodeCacheTest_Int32Constant_hits_Test),
    pub delete: unsafe fn(*mut NodeCacheTest_Int32Constant_hits_Test),
    pub SetUp: unsafe fn(*mut NodeCacheTest_Int32Constant_hits_Test),
    pub TearDown: unsafe fn(*mut NodeCacheTest_Int32Constant_hits_Test),
    pub TestBody: unsafe fn(*mut NodeCacheTest_Int32Constant_hits_Test),
    pub Setup: unsafe fn(*mut NodeCacheTest_Int32Constant_hits_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeCacheTest_Int32Constant_hits_Test_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTest_Int32Constant_hits_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTest_Int32Constant_hits_Test_vtable {
        destroy: NodeCacheTest_Int32Constant_hits_Test::dtor,
        delete: |p0| unsafe {
            NodeCacheTest_Int32Constant_hits_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeCacheTest_Int32Constant_hits_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeCacheTest_Int32Constant_hits_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NodeCacheTest_Int32Constant_hits_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cache, NodeCache<i32>);
        NodeCache::<i32>::ctor(
            cache,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _cache = rt::guard(cache);
        let kSize: i32 = 1500;
        let nodes = Zone::AllocateArray::<*mut Node>(
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kSize as usize,
        );
        for i in 0..kSize {
            let v = i.wrapping_mul(-55);
            *nodes.offset(i as isize) = TFGraph::NewNode(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), v),
            );
            *NodeCache::<i32>::Find(cache, v) = *nodes.offset(i as isize);
        }
        let mut hits: i32 = 0;
        for i in 0..kSize {
            let v = i.wrapping_mul(-55);
            let pos = NodeCache::<i32>::Find(cache, v);
            if !(*pos).is_null() {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                        &raw mut gtest_ar,
                        c"nodes[i]".as_ptr(),
                        c"*pos".as_ptr(),
                        nodes.offset(i as isize),
                        pos,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                67,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                hits = hits.wrapping_add(1);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(&raw mut gtest_ar, c"4".as_ptr(), c"hits".as_ptr(), &4, &raw const hits);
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
                        c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static NodeCacheTest_Int32Constant_hits_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeCacheTest_Int32Constant_hits_Test_test_info_() {
    *NodeCacheTest_Int32Constant_hits_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_3a10);
        string::ctor_0(t_1.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int32Constant_hits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    51,
                );
                t_2.live()
            },
            GetTypeId_GraphTest(),
            SuiteApiResolver::<GraphTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<GraphTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                51,
            ),
            unique_ptr_3a10::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<NodeCacheTest_Int32Constant_hits_Test>>(TestFactoryImpl::<
                        NodeCacheTest_Int32Constant_hits_Test,
                    >::internal_new_e025c(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTest_Int32Constant_hits_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int64Constant_back_to_back_Test {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int64Constant_back_to_back_Test_vtable {
    pub destroy: unsafe fn(*mut NodeCacheTest_Int64Constant_back_to_back_Test),
    pub delete: unsafe fn(*mut NodeCacheTest_Int64Constant_back_to_back_Test),
    pub SetUp: unsafe fn(*mut NodeCacheTest_Int64Constant_back_to_back_Test),
    pub TearDown: unsafe fn(*mut NodeCacheTest_Int64Constant_back_to_back_Test),
    pub TestBody: unsafe fn(*mut NodeCacheTest_Int64Constant_back_to_back_Test),
    pub Setup: unsafe fn(*mut NodeCacheTest_Int64Constant_back_to_back_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeCacheTest_Int64Constant_back_to_back_Test_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTest_Int64Constant_back_to_back_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTest_Int64Constant_back_to_back_Test_vtable {
        destroy: NodeCacheTest_Int64Constant_back_to_back_Test::dtor,
        delete: |p0| unsafe {
            NodeCacheTest_Int64Constant_back_to_back_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeCacheTest_Int64Constant_back_to_back_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeCacheTest_Int64Constant_back_to_back_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NodeCacheTest_Int64Constant_back_to_back_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cache, NodeCache<isize>);
        NodeCache::<isize>::ctor(
            cache,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _cache = rt::guard(cache);
        let mut i: isize = -2000000000;
        while i < 2000000000 {
            let pos = NodeCache::<isize>::Find_isize(cache, i);
            {
                let mut gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::new_bool_0(!pos.is_null()),
                    expected_result: true,
                };
                let _gtest_are_ = rt::guard(&raw mut gtest_are_);
                if !AssertionResultExpectation::to_bool(&raw const gtest_are_) {
                    {
                        rt::temp!(t_1, Message);
                        rt::temp!(t_4, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::ctor(t_1.p());
                        let a_2 = t_1.live() as *const Message;
                        AssertHelper::ctor_string_view(
                            t_3.p(),
                            TestPartResult::kFatalFailure,
                            basic_string_view::<i8, char_traits_i8> {
                                __data_: c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                __size_: 52,
                                _of: std::marker::PhantomData,
                            },
                            80,
                            string::to_string_view({
                                GetBoolAssertionFailureMessage(
                                    t_4.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"pos != nullptr".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_4.live()
                            }),
                        );
                        AssertHelper::op_assign(t_3.live(), a_2);
                    }
                    return;
                }
            }
            for _ in 0..3i32 {
                let npos = NodeCache::<isize>::Find_isize(cache, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<*mut Node>(
                        &raw mut gtest_ar,
                        c"pos".as_ptr(),
                        c"npos".as_ptr(),
                        &raw const pos,
                        &raw const npos,
                    );
                    let _gtest_ar = rt::guard(&raw mut gtest_ar);
                    if !AssertionResult::to_bool(&raw const gtest_ar) {
                        {
                            rt::temp!(t_5, Message);
                            rt::temp!(t_7, AssertHelper);
                            Message::ctor(t_5.p());
                            let a_6 = t_5.live() as *const Message;
                            AssertHelper::ctor(
                                t_7.p(),
                                TestPartResult::kNonFatalFailure,
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                83,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_7.live(), a_6);
                        }
                    }
                }
            }
            i = i.wrapping_add(3315177);
        }
    }
}

pub static NodeCacheTest_Int64Constant_back_to_back_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeCacheTest_Int64Constant_back_to_back_Test_test_info_() {
    *NodeCacheTest_Int64Constant_back_to_back_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, unique_ptr_466e);
        string::ctor_0(t_1.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int64Constant_back_to_back".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    75,
                );
                t_2.live()
            },
            GetTypeId_GraphTest(),
            SuiteApiResolver::<GraphTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<GraphTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                75,
            ),
            unique_ptr_466e::release({
                *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeCacheTest_Int64Constant_back_to_back_Test>>(
                    TestFactoryImpl::<NodeCacheTest_Int64Constant_back_to_back_Test>::internal_new_3e6a9(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTest_Int64Constant_back_to_back_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int64Constant_hits_Test {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_Int64Constant_hits_Test_vtable {
    pub destroy: unsafe fn(*mut NodeCacheTest_Int64Constant_hits_Test),
    pub delete: unsafe fn(*mut NodeCacheTest_Int64Constant_hits_Test),
    pub SetUp: unsafe fn(*mut NodeCacheTest_Int64Constant_hits_Test),
    pub TearDown: unsafe fn(*mut NodeCacheTest_Int64Constant_hits_Test),
    pub TestBody: unsafe fn(*mut NodeCacheTest_Int64Constant_hits_Test),
    pub Setup: unsafe fn(*mut NodeCacheTest_Int64Constant_hits_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeCacheTest_Int64Constant_hits_Test_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTest_Int64Constant_hits_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTest_Int64Constant_hits_Test_vtable {
        destroy: NodeCacheTest_Int64Constant_hits_Test::dtor,
        delete: |p0| unsafe {
            NodeCacheTest_Int64Constant_hits_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeCacheTest_Int64Constant_hits_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeCacheTest_Int64Constant_hits_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NodeCacheTest_Int64Constant_hits_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cache, NodeCache<isize>);
        NodeCache::<isize>::ctor(
            cache,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _cache = rt::guard(cache);
        let kSize: i32 = 1500;
        let nodes = Zone::AllocateArray::<*mut Node>(
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
            kSize as usize,
        );
        for i in 0..kSize {
            let v = (i as isize).wrapping_mul(5003001);
            *nodes.offset(i as isize) = TFGraph::NewNode(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), i),
            );
            *NodeCache::<isize>::Find_isize(cache, v) = *nodes.offset(i as isize);
        }
        let mut hits: i32 = 0;
        for i in 0..kSize {
            let v = (i as isize).wrapping_mul(5003001);
            let pos = NodeCache::<isize>::Find_isize(cache, v);
            if !(*pos).is_null() {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::internal_Compare_i8_ptr_i8_ptr_T_T_1415_b7b87::<Node>(
                        &raw mut gtest_ar,
                        c"nodes[i]".as_ptr(),
                        c"*pos".as_ptr(),
                        nodes.offset(i as isize),
                        pos,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                105,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
                hits = hits.wrapping_add(1);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            CmpHelperLT_i32_i32(&raw mut gtest_ar, c"4".as_ptr(), c"hits".as_ptr(), &4, &raw const hits);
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
                        c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::op_assign(t_6.live(), a_5);
                }
            }
        }
    }
}

pub static NodeCacheTest_Int64Constant_hits_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeCacheTest_Int64Constant_hits_Test_test_info_() {
    *NodeCacheTest_Int64Constant_hits_Test_test_info_.start() = {
        rt::temp!(t_1, string);
        rt::temp!(t_3, string);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, __Cr_unique_ptr_7dff_07dff);
        string::ctor_0(t_1.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        MakeAndRegisterTestInfo(
            t_1.live(),
            c"Int64Constant_hits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::ctor_string(
                    t_2.p(),
                    {
                        string::ctor_0(
                            t_3.p(),
                            c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    89,
                );
                t_2.live()
            },
            GetTypeId_GraphTest(),
            SuiteApiResolver::<GraphTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<GraphTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                89,
            ),
            __Cr_unique_ptr_7dff_07dff::release({
                *t_4.p() =
                    make_unique_T_712::<TestFactoryImpl<NodeCacheTest_Int64Constant_hits_Test>>(TestFactoryImpl::<
                        NodeCacheTest_Int64Constant_hits_Test,
                    >::internal_new_31d09(
                    ));
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTest_Int64Constant_hits_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_GetCachedNodes_int32_Test {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_GetCachedNodes_int32_Test_vtable {
    pub destroy: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int32_Test),
    pub delete: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int32_Test),
    pub SetUp: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int32_Test),
    pub TearDown: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int32_Test),
    pub TestBody: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int32_Test),
    pub Setup: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int32_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeCacheTest_GetCachedNodes_int32_Test_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTest_GetCachedNodes_int32_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTest_GetCachedNodes_int32_Test_vtable {
        destroy: NodeCacheTest_GetCachedNodes_int32_Test::dtor,
        delete: |p0| unsafe {
            NodeCacheTest_GetCachedNodes_int32_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeCacheTest_GetCachedNodes_int32_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeCacheTest_GetCachedNodes_int32_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NodeCacheTest_GetCachedNodes_int32_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cache, NodeCache<i32>);
        NodeCache::<i32>::ctor(
            cache,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _cache = rt::guard(cache);
        let mut constants: [i32; 22] =
            [0, 311, 12, 13, 14, 555, -555, -44, -33, -22, -11, 0, 311, 311, 412, 412, 11, 11, -33, -33, -22, -11];
        let mut i: usize = 0;
        while i < rt::len(&raw const constants) {
            let k = *(&raw mut constants as *mut i32).add(i);
            let pos = NodeCache::<i32>::Find(cache, k);
            if !(*pos).is_null() {
                let mut nodes = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                    this as *mut WithZoneMixin<TestWithNativeContext>,
                ));
                NodeCache::<i32>::GetCachedNodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher_Node_ptr>::call_ZoneVector_Node_ptr(
                        &raw mut gtest_ar,
                        &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ContainsMatcher_Node_ptr>(
                            Contains_Node_ptr(*pos),
                        ),
                        c"nodes".as_ptr(),
                        &raw const nodes,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                124,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            } else {
                let mut nodes = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                    this as *mut WithZoneMixin<TestWithNativeContext>,
                ));
                let n = TFGraph::NewNode(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::Int32Constant(GraphTest::common(this as *mut GraphTest), k),
                );
                *pos = n;
                NodeCache::<i32>::GetCachedNodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher_Node_ptr>::call_ZoneVector_Node_ptr(
                        &raw mut gtest_ar,
                        &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ContainsMatcher_Node_ptr>(
                            Contains_Node_ptr(n),
                        ),
                        c"nodes".as_ptr(),
                        &raw const nodes,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                130,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static NodeCacheTest_GetCachedNodes_int32_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeCacheTest_GetCachedNodes_int32_Test_test_info_() {
    *NodeCacheTest_GetCachedNodes_int32_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_6a89);
            string::ctor_0(t_1.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetCachedNodes_int32".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        113,
                    );
                    t_2.live()
                },
                GetTypeId_GraphTest(),
                SuiteApiResolver::<GraphTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                    113,
                ),
                SuiteApiResolver::<GraphTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                    113,
                ),
                unique_ptr_6a89::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeCacheTest_GetCachedNodes_int32_Test>>(
                        TestFactoryImpl::<NodeCacheTest_GetCachedNodes_int32_Test>::internal_new_ddedf(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeCacheTest_GetCachedNodes_int32_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_GetCachedNodes_int64_Test {
    pub base: GraphTest,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTest_GetCachedNodes_int64_Test_vtable {
    pub destroy: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int64_Test),
    pub delete: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int64_Test),
    pub SetUp: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int64_Test),
    pub TearDown: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int64_Test),
    pub TestBody: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int64_Test),
    pub Setup: unsafe fn(*mut NodeCacheTest_GetCachedNodes_int64_Test) -> *mut Test_Setup_should_be_spelled_SetUp,
}

pub static NodeCacheTest_GetCachedNodes_int64_Test_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTest_GetCachedNodes_int64_Test_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTest_GetCachedNodes_int64_Test_vtable {
        destroy: NodeCacheTest_GetCachedNodes_int64_Test::dtor,
        delete: |p0| unsafe {
            NodeCacheTest_GetCachedNodes_int64_Test::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SetUp: |p0| unsafe { Test::SetUp(p0 as *mut Test) },
        TearDown: |p0| unsafe { Test::TearDown(p0 as *mut Test) },
        TestBody: NodeCacheTest_GetCachedNodes_int64_Test::TestBody,
        Setup: |p0| unsafe { Test::Setup(p0 as *mut Test) },
    },
},));

impl NodeCacheTest_GetCachedNodes_int64_Test {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        GraphTest::ctor(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NodeCacheTest_GetCachedNodes_int64_Test_VTABLE.0.0.slots as *const rt::Table;
    }

    pub unsafe fn TestBody(this: *mut Self) {
        rt::local!(cache, NodeCache<isize>);
        NodeCache::<isize>::ctor(
            cache,
            WithZoneMixin::<TestWithNativeContext>::zone(this as *mut WithZoneMixin<TestWithNativeContext>),
        );
        let _cache = rt::guard(cache);
        let mut constants: [isize; 22] =
            [0, 311, 12, 13, 14, 555, -555, -44, -33, -22, -11, 0, 311, 311, 412, 412, 11, 11, -33, -33, -22, -11];
        let mut i: usize = 0;
        while i < rt::len(&raw const constants) {
            let k = *(&raw mut constants as *mut isize).add(i);
            let pos = NodeCache::<isize>::Find_isize(cache, k);
            if !(*pos).is_null() {
                let mut nodes = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                    this as *mut WithZoneMixin<TestWithNativeContext>,
                ));
                NodeCache::<isize>::GetCachedNodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher_Node_ptr>::call_ZoneVector_Node_ptr(
                        &raw mut gtest_ar,
                        &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ContainsMatcher_Node_ptr>(
                            Contains_Node_ptr(*pos),
                        ),
                        c"nodes".as_ptr(),
                        &raw const nodes,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                147,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_3.live(), a_2);
                        }
                    }
                }
            } else {
                let mut nodes = ZoneVector::<*mut Node>::new(WithZoneMixin::<TestWithNativeContext>::zone(
                    this as *mut WithZoneMixin<TestWithNativeContext>,
                ));
                let n = TFGraph::NewNode(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::Int64Constant(GraphTest::common(this as *mut GraphTest), k),
                );
                *pos = n;
                NodeCache::<isize>::GetCachedNodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher_Node_ptr>::call_ZoneVector_Node_ptr(
                        &raw mut gtest_ar,
                        &internal_MakePredicateFormatterFromMatcher_T_1737_827cb::<ContainsMatcher_Node_ptr>(
                            Contains_Node_ptr(n),
                        ),
                        c"nodes".as_ptr(),
                        &raw const nodes,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                153,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::op_assign(t_6.live(), a_5);
                        }
                    }
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

pub static NodeCacheTest_GetCachedNodes_int64_Test_test_info_: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_NodeCacheTest_GetCachedNodes_int64_Test_test_info_() {
    *NodeCacheTest_GetCachedNodes_int64_Test_test_info_.start() =
        {
            rt::temp!(t_1, string);
            rt::temp!(t_3, string);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, unique_ptr_0934);
            string::ctor_0(t_1.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
            MakeAndRegisterTestInfo(
                t_1.live(),
                c"GetCachedNodes_int64".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::ctor_string(
                        t_2.p(),
                        {
                            string::ctor_0(
                                t_3.p(),
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        136,
                    );
                    t_2.live()
                },
                GetTypeId_GraphTest(),
                SuiteApiResolver::<GraphTest>::internal_GetSetUpCaseOrSuite_i8_ptr_i32_07801(
                    c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                    136,
                ),
                SuiteApiResolver::<GraphTest>::internal_GetTearDownCaseOrSuite_i8_ptr_i32_8719d(
                    c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                    136,
                ),
                unique_ptr_0934::release({
                    *t_4.p() = make_unique_T_712::<TestFactoryImpl<NodeCacheTest_GetCachedNodes_int64_Test>>(
                        TestFactoryImpl::<NodeCacheTest_GetCachedNodes_int64_Test>::internal_new_a9f73(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl NodeCacheTest_GetCachedNodes_int64_Test {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { GraphTest::dtor(this as *mut GraphTest); }
}
