// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-cache-unittest.cc

use crate::lib::memory::{
    UniquePtrNodeCacheTestGetCachedNodesInt32Test, UniquePtrNodeCacheTestGetCachedNodesInt64Test,
    UniquePtrNodeCacheTestInt32ConstantBackToBackTest, UniquePtrNodeCacheTestInt32ConstantFiveTest,
    UniquePtrNodeCacheTestInt32ConstantHitsTest, UniquePtrNodeCacheTestInt64ConstantBackToBackTest,
    UniquePtrNodeCacheTestInt64ConstantHitsTest, allocator, make_unique,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::base::macros::arraysize;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_cache::NodeCache;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ContainsMatcher, contains,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_graph_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher_2,
};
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
pub struct NodeCacheTestInt32ConstantBackToBackTest {
    pub base: GraphTest,
}

impl NodeCacheTestInt32ConstantBackToBackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            cache = NodeCache::<i32>::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        let mut i: i32 = -2000000000;
        while i < 2000000000 {
            let pos = NodeCache::<i32>::find(cache, i);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!pos.is_null()),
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                __size: 52,
                                _of: std::marker::PhantomData,
                            },
                            24,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"pos != nullptr".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            for _ in 0..3i32 {
                let npos = NodeCache::<i32>::find(cache, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<*mut *mut Node, *mut *mut Node>(
                        &raw mut gtest_ar,
                        c"pos".as_ptr(),
                        c"npos".as_ptr(),
                        &raw const pos,
                        &raw const npos,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                27,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 3315177;
        }
    }
}

pub static TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeCacheTestInt32ConstantBackToBackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32Constant_back_to_back".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                19,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                19,
            ),
            UniquePtrNodeCacheTestInt32ConstantBackToBackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeCacheTestInt32ConstantBackToBackTest>>(TestFactoryImplVtable::<NodeCacheTestInt32ConstantBackToBackTest>::new_node_cache_test_int32_constant_back_to_back_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestInt32ConstantBackToBackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NODE_CACHE_TEST_INT32_CONSTANT_BACK_TO_BACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt32ConstantBackToBackTestVtable {
    pub destroy: unsafe fn(*mut NodeCacheTestInt32ConstantBackToBackTest),
    pub delete: unsafe fn(*mut NodeCacheTestInt32ConstantBackToBackTest),
    pub set_up: unsafe fn(*mut NodeCacheTestInt32ConstantBackToBackTest),
    pub tear_down: unsafe fn(*mut NodeCacheTestInt32ConstantBackToBackTest),
    pub test_body: unsafe fn(*mut NodeCacheTestInt32ConstantBackToBackTest),
    pub setup: unsafe fn(*mut NodeCacheTestInt32ConstantBackToBackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_CACHE_TEST_INT32_CONSTANT_BACK_TO_BACK_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTestInt32ConstantBackToBackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTestInt32ConstantBackToBackTestVtable {
        destroy: NodeCacheTestInt32ConstantBackToBackTest::destroy,
        delete: |p0| unsafe {
            NodeCacheTestInt32ConstantBackToBackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeCacheTestInt32ConstantBackToBackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt32ConstantFiveTest {
    pub base: GraphTest,
}

impl NodeCacheTestInt32ConstantFiveTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            cache = NodeCache::<i32>::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        let mut constants: [i32; 5] = [i32::MIN, -77, 0, 1, -1];
        rt::local!(nodes, [*mut Node; size_of::<[i8; 5]>()]);
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *(&raw mut constants as *mut i32).add(i);
            let node = TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), k),
            );
            let p = (nodes as *mut *mut Node).add(i);
            *p = node;
            *NodeCache::<i32>::find(cache, k) = *p;
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *(&raw mut constants as *mut i32).add(i);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                EqHelper::compare::<*mut Node, *mut Node>(
                    &raw mut gtest_ar,
                    c"nodes[i]".as_ptr(),
                    c"*cache.Find(k)".as_ptr(),
                    (nodes as *mut *mut Node).add(i),
                    NodeCache::<i32>::find(cache, k),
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
                            c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                            46,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            i += 1;
        }
    }
}

pub static NODE_CACHE_TEST_INT32_CONSTANT_FIVE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_int32_constant_five_test_test_info() {
    *NODE_CACHE_TEST_INT32_CONSTANT_FIVE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeCacheTestInt32ConstantFiveTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32Constant_five".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrNodeCacheTestInt32ConstantFiveTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeCacheTestInt32ConstantFiveTest>>(TestFactoryImplVtable::<NodeCacheTestInt32ConstantFiveTest>::new_node_cache_test_int32_constant_five_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestInt32ConstantFiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NODE_CACHE_TEST_INT32_CONSTANT_FIVE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt32ConstantFiveTestVtable {
    pub destroy: unsafe fn(*mut NodeCacheTestInt32ConstantFiveTest),
    pub delete: unsafe fn(*mut NodeCacheTestInt32ConstantFiveTest),
    pub set_up: unsafe fn(*mut NodeCacheTestInt32ConstantFiveTest),
    pub tear_down: unsafe fn(*mut NodeCacheTestInt32ConstantFiveTest),
    pub test_body: unsafe fn(*mut NodeCacheTestInt32ConstantFiveTest),
    pub setup: unsafe fn(*mut NodeCacheTestInt32ConstantFiveTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_CACHE_TEST_INT32_CONSTANT_FIVE_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTestInt32ConstantFiveTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTestInt32ConstantFiveTestVtable {
        destroy: NodeCacheTestInt32ConstantFiveTest::destroy,
        delete: |p0| unsafe {
            NodeCacheTestInt32ConstantFiveTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeCacheTestInt32ConstantFiveTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt32ConstantHitsTest {
    pub base: GraphTest,
}

impl NodeCacheTestInt32ConstantHitsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            cache = NodeCache::<i32>::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        let size: i32 = 1500;
        let nodes = Zone::allocate_array::<*mut Node>(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            size as usize,
        );
        for i in 0..size {
            let v = i * -55;
            *nodes.offset(i as isize) = TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), v),
            );
            *NodeCache::<i32>::find(cache, v) = *nodes.offset(i as isize);
        }
        let mut hits: i32 = 0;
        for i in 0..size {
            let v = i * -55;
            let pos = NodeCache::<i32>::find(cache, v);
            if !(*pos).is_null() {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<*mut Node, *mut Node>(
                        &raw mut gtest_ar,
                        c"nodes[i]".as_ptr(),
                        c"*pos".as_ptr(),
                        nodes.offset(i as isize),
                        pos,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                67,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                hits = hits.wrapping_add(1);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(&raw mut gtest_ar, c"4".as_ptr(), c"hits".as_ptr(), &4, &raw const hits);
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
                        c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                        71,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_CACHE_TEST_INT32_CONSTANT_HITS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_int32_constant_hits_test_test_info() {
    *NODE_CACHE_TEST_INT32_CONSTANT_HITS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeCacheTestInt32ConstantHitsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int32Constant_hits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                51,
            ),
            UniquePtrNodeCacheTestInt32ConstantHitsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeCacheTestInt32ConstantHitsTest>>(TestFactoryImplVtable::<NodeCacheTestInt32ConstantHitsTest>::new_node_cache_test_int32_constant_hits_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestInt32ConstantHitsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NODE_CACHE_TEST_INT32_CONSTANT_HITS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt32ConstantHitsTestVtable {
    pub destroy: unsafe fn(*mut NodeCacheTestInt32ConstantHitsTest),
    pub delete: unsafe fn(*mut NodeCacheTestInt32ConstantHitsTest),
    pub set_up: unsafe fn(*mut NodeCacheTestInt32ConstantHitsTest),
    pub tear_down: unsafe fn(*mut NodeCacheTestInt32ConstantHitsTest),
    pub test_body: unsafe fn(*mut NodeCacheTestInt32ConstantHitsTest),
    pub setup: unsafe fn(*mut NodeCacheTestInt32ConstantHitsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_CACHE_TEST_INT32_CONSTANT_HITS_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTestInt32ConstantHitsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTestInt32ConstantHitsTestVtable {
        destroy: NodeCacheTestInt32ConstantHitsTest::destroy,
        delete: |p0| unsafe {
            NodeCacheTestInt32ConstantHitsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeCacheTestInt32ConstantHitsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt64ConstantBackToBackTest {
    pub base: GraphTest,
}

impl NodeCacheTestInt64ConstantBackToBackTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            cache = NodeCache::<isize>::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        let mut i: isize = -2000000000;
        while i < 2000000000 {
            let pos = NodeCache::<isize>::find(cache, i);
            {
                rt::scoped!(
                    AssertionResultExpectation,
                    gtest_are_ = AssertionResultExpectation {
                        assertion_result: AssertionResult::from_bool(!pos.is_null()),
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
                            TestPartResultType::FatalFailure,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                __size: 52,
                                _of: std::marker::PhantomData,
                            },
                            80,
                            <basic_string<i8>>::to_string_view({
                                get_bool_assertion_failure_message(
                                    t_2.p(),
                                    &raw const gtest_are_.assertion_result,
                                    c"pos != nullptr".as_ptr(),
                                    c"false".as_ptr(),
                                    c"true".as_ptr(),
                                );
                                t_2.live()
                            }),
                        );
                        AssertHelper::assign(t_3.live(), a);
                    }
                    return;
                }
            }
            for _ in 0..3i32 {
                let npos = NodeCache::<isize>::find(cache, i);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<*mut *mut Node, *mut *mut Node>(
                        &raw mut gtest_ar,
                        c"pos".as_ptr(),
                        c"npos".as_ptr(),
                        &raw const pos,
                        &raw const npos,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                83,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 3315177;
        }
    }
}

pub static NODE_CACHE_TEST_INT64_CONSTANT_BACK_TO_BACK_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_int64_constant_back_to_back_test_test_info() {
    *NODE_CACHE_TEST_INT64_CONSTANT_BACK_TO_BACK_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeCacheTestInt64ConstantBackToBackTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int64Constant_back_to_back".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                75,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                75,
            ),
            UniquePtrNodeCacheTestInt64ConstantBackToBackTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeCacheTestInt64ConstantBackToBackTest>>(TestFactoryImplVtable::<NodeCacheTestInt64ConstantBackToBackTest>::new_node_cache_test_int64_constant_back_to_back_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestInt64ConstantBackToBackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NODE_CACHE_TEST_INT64_CONSTANT_BACK_TO_BACK_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt64ConstantBackToBackTestVtable {
    pub destroy: unsafe fn(*mut NodeCacheTestInt64ConstantBackToBackTest),
    pub delete: unsafe fn(*mut NodeCacheTestInt64ConstantBackToBackTest),
    pub set_up: unsafe fn(*mut NodeCacheTestInt64ConstantBackToBackTest),
    pub tear_down: unsafe fn(*mut NodeCacheTestInt64ConstantBackToBackTest),
    pub test_body: unsafe fn(*mut NodeCacheTestInt64ConstantBackToBackTest),
    pub setup: unsafe fn(*mut NodeCacheTestInt64ConstantBackToBackTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_CACHE_TEST_INT64_CONSTANT_BACK_TO_BACK_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTestInt64ConstantBackToBackTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTestInt64ConstantBackToBackTestVtable {
        destroy: NodeCacheTestInt64ConstantBackToBackTest::destroy,
        delete: |p0| unsafe {
            NodeCacheTestInt64ConstantBackToBackTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeCacheTestInt64ConstantBackToBackTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt64ConstantHitsTest {
    pub base: GraphTest,
}

impl NodeCacheTestInt64ConstantHitsTest {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            cache = NodeCache::<isize>::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        let size: i32 = 1500;
        let nodes = Zone::allocate_array::<*mut Node>(
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            size as usize,
        );
        for i in 0..size {
            let v = i as isize * 5003001;
            *nodes.offset(i as isize) = TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), i),
            );
            *NodeCache::<isize>::find(cache, v) = *nodes.offset(i as isize);
        }
        let mut hits: i32 = 0;
        for i in 0..size {
            let v = i as isize * 5003001;
            let pos = NodeCache::<isize>::find(cache, v);
            if !(*pos).is_null() {
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    EqHelper::compare::<*mut Node, *mut Node>(
                        &raw mut gtest_ar,
                        c"nodes[i]".as_ptr(),
                        c"*pos".as_ptr(),
                        nodes.offset(i as isize),
                        pos,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                105,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
                hits = hits.wrapping_add(1);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_lt_i32(&raw mut gtest_ar, c"4".as_ptr(), c"hits".as_ptr(), &4, &raw const hits);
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
                        c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                        109,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static NODE_CACHE_TEST_INT64_CONSTANT_HITS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_int64_constant_hits_test_test_info() {
    *NODE_CACHE_TEST_INT64_CONSTANT_HITS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeCacheTestInt64ConstantHitsTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"Int64Constant_hits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrNodeCacheTestInt64ConstantHitsTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeCacheTestInt64ConstantHitsTest>>(TestFactoryImplVtable::<NodeCacheTestInt64ConstantHitsTest>::new_node_cache_test_int64_constant_hits_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestInt64ConstantHitsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NODE_CACHE_TEST_INT64_CONSTANT_HITS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestInt64ConstantHitsTestVtable {
    pub destroy: unsafe fn(*mut NodeCacheTestInt64ConstantHitsTest),
    pub delete: unsafe fn(*mut NodeCacheTestInt64ConstantHitsTest),
    pub set_up: unsafe fn(*mut NodeCacheTestInt64ConstantHitsTest),
    pub tear_down: unsafe fn(*mut NodeCacheTestInt64ConstantHitsTest),
    pub test_body: unsafe fn(*mut NodeCacheTestInt64ConstantHitsTest),
    pub setup: unsafe fn(*mut NodeCacheTestInt64ConstantHitsTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_CACHE_TEST_INT64_CONSTANT_HITS_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTestInt64ConstantHitsTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTestInt64ConstantHitsTestVtable {
        destroy: NodeCacheTestInt64ConstantHitsTest::destroy,
        delete: |p0| unsafe {
            NodeCacheTestInt64ConstantHitsTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeCacheTestInt64ConstantHitsTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestGetCachedNodesInt32Test {
    pub base: GraphTest,
}

impl NodeCacheTestGetCachedNodesInt32Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            cache = NodeCache::<i32>::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        let mut constants: [i32; 22] =
            [0, 311, 12, 13, 14, 555, -555, -44, -33, -22, -11, 0, 311, 311, 412, 412, 11, 11, -33, -33, -22, -11];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *(&raw mut constants as *mut i32).add(i);
            let pos = NodeCache::<i32>::find(cache, k);
            if !(*pos).is_null() {
                let mut nodes =
                    ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ));
                NodeCache::<i32>::get_cached_nodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<ZoneVector<*mut Node>, false>(
                        &raw mut gtest_ar,
                        &make_predicate_formatter_from_matcher_2::<ContainsMatcher>(contains(*pos)),
                        c"nodes".as_ptr(),
                        &raw const nodes,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                124,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                let mut nodes =
                    ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ));
                let n = TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), k),
                );
                *pos = n;
                NodeCache::<i32>::get_cached_nodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<ZoneVector<*mut Node>, false>(
                        &raw mut gtest_ar,
                        &make_predicate_formatter_from_matcher_2::<ContainsMatcher>(contains(n)),
                        c"nodes".as_ptr(),
                        &raw const nodes,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                130,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 1;
        }
    }
}

pub static NODE_CACHE_TEST_GET_CACHED_NODES_INT32_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_get_cached_nodes_int32_test_test_info() {
    *NODE_CACHE_TEST_GET_CACHED_NODES_INT32_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeCacheTestGetCachedNodesInt32Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetCachedNodes_int32".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                113,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                113,
            ),
            UniquePtrNodeCacheTestGetCachedNodesInt32Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeCacheTestGetCachedNodesInt32Test>>(TestFactoryImplVtable::<NodeCacheTestGetCachedNodesInt32Test>::new_node_cache_test_get_cached_nodes_int32_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestGetCachedNodesInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NODE_CACHE_TEST_GET_CACHED_NODES_INT32_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestGetCachedNodesInt32TestVtable {
    pub destroy: unsafe fn(*mut NodeCacheTestGetCachedNodesInt32Test),
    pub delete: unsafe fn(*mut NodeCacheTestGetCachedNodesInt32Test),
    pub set_up: unsafe fn(*mut NodeCacheTestGetCachedNodesInt32Test),
    pub tear_down: unsafe fn(*mut NodeCacheTestGetCachedNodesInt32Test),
    pub test_body: unsafe fn(*mut NodeCacheTestGetCachedNodesInt32Test),
    pub setup: unsafe fn(*mut NodeCacheTestGetCachedNodesInt32Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_CACHE_TEST_GET_CACHED_NODES_INT32_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTestGetCachedNodesInt32TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTestGetCachedNodesInt32TestVtable {
        destroy: NodeCacheTestGetCachedNodesInt32Test::destroy,
        delete: |p0| unsafe {
            NodeCacheTestGetCachedNodesInt32Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeCacheTestGetCachedNodesInt32Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestGetCachedNodesInt64Test {
    pub base: GraphTest,
}

impl NodeCacheTestGetCachedNodesInt64Test {
    pub unsafe fn test_body(this: *mut Self) {
        rt::object!(
            cache = NodeCache::<isize>::construct(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>
            ))
        );
        let mut constants: [isize; 22] =
            [0, 311, 12, 13, 14, 555, -555, -44, -33, -22, -11, 0, 311, 311, 412, 412, 11, 11, -33, -33, -22, -11];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *(&raw mut constants as *mut isize).add(i);
            let pos = NodeCache::<isize>::find(cache, k);
            if !(*pos).is_null() {
                let mut nodes =
                    ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ));
                NodeCache::<isize>::get_cached_nodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<ZoneVector<*mut Node>, false>(
                        &raw mut gtest_ar,
                        &make_predicate_formatter_from_matcher_2::<ContainsMatcher>(contains(*pos)),
                        c"nodes".as_ptr(),
                        &raw const nodes,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                147,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            } else {
                let mut nodes =
                    ZoneVector::<*mut Node>::new(WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                        this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
                    ));
                let n = TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), k),
                );
                *pos = n;
                NodeCache::<isize>::get_cached_nodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<ZoneVector<*mut Node>, false>(
                        &raw mut gtest_ar,
                        &make_predicate_formatter_from_matcher_2::<ContainsMatcher>(contains(n)),
                        c"nodes".as_ptr(),
                        &raw const nodes,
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
                                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                                153,
                                AssertionResult::failure_message(&raw const gtest_ar),
                            );
                            AssertHelper::assign(t_2.live(), a);
                        }
                    }
                }
            }
            i += 1;
        }
    }
}

pub static NODE_CACHE_TEST_GET_CACHED_NODES_INT64_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_get_cached_nodes_int64_test_test_info() {
    *NODE_CACHE_TEST_GET_CACHED_NODES_INT64_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrNodeCacheTestGetCachedNodesInt64Test);
        <basic_string<i8>>::construct_with_s(t.p(), c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"GetCachedNodes_int64".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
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
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                136,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                136,
            ),
            UniquePtrNodeCacheTestGetCachedNodesInt64Test::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<NodeCacheTestGetCachedNodesInt64Test>>(TestFactoryImplVtable::<NodeCacheTestGetCachedNodesInt64Test>::new_node_cache_test_get_cached_nodes_int64_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestGetCachedNodesInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) =
            &raw const NODE_CACHE_TEST_GET_CACHED_NODES_INT64_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeCacheTestGetCachedNodesInt64TestVtable {
    pub destroy: unsafe fn(*mut NodeCacheTestGetCachedNodesInt64Test),
    pub delete: unsafe fn(*mut NodeCacheTestGetCachedNodesInt64Test),
    pub set_up: unsafe fn(*mut NodeCacheTestGetCachedNodesInt64Test),
    pub tear_down: unsafe fn(*mut NodeCacheTestGetCachedNodesInt64Test),
    pub test_body: unsafe fn(*mut NodeCacheTestGetCachedNodesInt64Test),
    pub setup: unsafe fn(*mut NodeCacheTestGetCachedNodesInt64Test) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static NODE_CACHE_TEST_GET_CACHED_NODES_INT64_TEST_VTABLE: rt::Const<(
    rt::VTable<NodeCacheTestGetCachedNodesInt64TestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: NodeCacheTestGetCachedNodesInt64TestVtable {
        destroy: NodeCacheTestGetCachedNodesInt64Test::destroy,
        delete: |p0| unsafe {
            NodeCacheTestGetCachedNodesInt64Test::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: NodeCacheTestGetCachedNodesInt64Test::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
