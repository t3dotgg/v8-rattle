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
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::base::macros::arraysize;
use crate::src::compiler::common_operator::CommonOperatorBuilder;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_cache::{Int32NodeCache, Int64NodeCache};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::NodeVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ContainsMatcher, contains,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest::cmp_helper_lt_i32;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_graph_test;
use crate::test_::unittests::test_utils::TestWithNativeContextAndZone;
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
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImpl,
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
            cache = Int32NodeCache::construct(TestWithNativeContextAndZone::zone(
                this as *mut TestWithNativeContextAndZone
            ))
        );
        let mut i: i32 = -2000000000;
        while i < 2000000000 {
            let pos = Int32NodeCache::find(cache, i);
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-cache-unittest.cc"),
                            24,
                            string::to_string_view({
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
                let npos = Int32NodeCache::find(cache, i);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int32Constant_back_to_back".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 19)).0, get_type_id_graph_test(), SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), 19), SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), 19), UniquePtrNodeCacheTestInt32ConstantBackToBackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeCacheTestInt32ConstantBackToBackTest>, UniquePtrNodeCacheTestInt32ConstantBackToBackTest>(TestFactoryImpl::<NodeCacheTestInt32ConstantBackToBackTest>::new_node_cache_test_int32_constant_back_to_back_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeCacheTestInt32ConstantBackToBackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(NODE_CACHE_TEST_INT32_CONSTANT_BACK_TO_BACK_TEST_VTABLE);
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
            cache = Int32NodeCache::construct(TestWithNativeContextAndZone::zone(
                this as *mut TestWithNativeContextAndZone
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
            *Int32NodeCache::find(cache, k) = *p;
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
                    Int32NodeCache::find(cache, k),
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Int32Constant_five".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                33,
            ))
            .0,
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                33,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                33,
            ),
            UniquePtrNodeCacheTestInt32ConstantFiveTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<NodeCacheTestInt32ConstantFiveTest>,
                    UniquePtrNodeCacheTestInt32ConstantFiveTest,
                >(
                    TestFactoryImpl::<NodeCacheTestInt32ConstantFiveTest>::new_node_cache_test_int32_constant_five_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestInt32ConstantFiveTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(NODE_CACHE_TEST_INT32_CONSTANT_FIVE_TEST_VTABLE);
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
            cache = Int32NodeCache::construct(TestWithNativeContextAndZone::zone(
                this as *mut TestWithNativeContextAndZone
            ))
        );
        let size: i32 = 1500;
        let nodes = Zone::allocate_array::<*mut Node>(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            size as usize,
        );
        for i in 0..size {
            let v = i * -55;
            *nodes.offset(i as isize) = TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), v),
            );
            *Int32NodeCache::find(cache, v) = *nodes.offset(i as isize);
        }
        let mut hits: i32 = 0;
        for i in 0..size {
            let v = i * -55;
            let pos = Int32NodeCache::find(cache, v);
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Int32Constant_hits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                51,
            ))
            .0,
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                51,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                51,
            ),
            UniquePtrNodeCacheTestInt32ConstantHitsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<NodeCacheTestInt32ConstantHitsTest>,
                    UniquePtrNodeCacheTestInt32ConstantHitsTest,
                >(
                    TestFactoryImpl::<NodeCacheTestInt32ConstantHitsTest>::new_node_cache_test_int32_constant_hits_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestInt32ConstantHitsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(NODE_CACHE_TEST_INT32_CONSTANT_HITS_TEST_VTABLE);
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
            cache = Int64NodeCache::construct(TestWithNativeContextAndZone::zone(
                this as *mut TestWithNativeContextAndZone
            ))
        );
        let mut i: isize = -2000000000;
        while i < 2000000000 {
            let pos = Int64NodeCache::find(cache, i);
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
                        rt::temp!(t_2, string);
                        rt::temp!(t_3, AssertHelper);
                        Message::construct(t.p());
                        let a = t.live() as *const Message;
                        AssertHelper::construct_string_view(
                            t_3.p(),
                            TestPartResultType::FatalFailure,
                            string_view::of(c"../../test/unittests/compiler/node-cache-unittest.cc"),
                            80,
                            string::to_string_view({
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
                let npos = Int64NodeCache::find(cache, i);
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"Int64Constant_back_to_back".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 75)).0, get_type_id_graph_test(), SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), 75), SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), 75), UniquePtrNodeCacheTestInt64ConstantBackToBackTest::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeCacheTestInt64ConstantBackToBackTest>, UniquePtrNodeCacheTestInt64ConstantBackToBackTest>(TestFactoryImpl::<NodeCacheTestInt64ConstantBackToBackTest>::new_node_cache_test_int64_constant_back_to_back_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeCacheTestInt64ConstantBackToBackTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(NODE_CACHE_TEST_INT64_CONSTANT_BACK_TO_BACK_TEST_VTABLE);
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
            cache = Int64NodeCache::construct(TestWithNativeContextAndZone::zone(
                this as *mut TestWithNativeContextAndZone
            ))
        );
        let size: i32 = 1500;
        let nodes = Zone::allocate_array::<*mut Node>(
            TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone),
            size as usize,
        );
        for i in 0..size {
            let v = i as isize * 5003001;
            *nodes.offset(i as isize) = TFGraph::new_node_2(
                GraphTest::graph(this as *mut GraphTest),
                CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), i),
            );
            *Int64NodeCache::find(cache, v) = *nodes.offset(i as isize);
        }
        let mut hits: i32 = 0;
        for i in 0..size {
            let v = i as isize * 5003001;
            let pos = Int64NodeCache::find(cache, v);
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
        make_and_register_test_info(
            &mut rt::scoped(string::with_s(c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            c"Int64Constant_hits".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            &mut rt::scoped(CodeLocation::new(
                &mut rt::scoped(string::with_s(
                    c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
                89,
            ))
            .0,
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                89,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(),
                89,
            ),
            UniquePtrNodeCacheTestInt64ConstantHitsTest::release(
                &mut rt::scoped(make_unique::<
                    TestFactoryImpl<NodeCacheTestInt64ConstantHitsTest>,
                    UniquePtrNodeCacheTestInt64ConstantHitsTest,
                >(
                    TestFactoryImpl::<NodeCacheTestInt64ConstantHitsTest>::new_node_cache_test_int64_constant_hits_test(
                    ),
                ))
                .0,
            ) as *mut TestFactoryBase,
        )
    };
}

impl NodeCacheTestInt64ConstantHitsTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(NODE_CACHE_TEST_INT64_CONSTANT_HITS_TEST_VTABLE);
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
            cache = Int32NodeCache::construct(TestWithNativeContextAndZone::zone(
                this as *mut TestWithNativeContextAndZone
            ))
        );
        let mut constants: [i32; 22] =
            [0, 311, 12, 13, 14, 555, -555, -44, -33, -22, -11, 0, 311, 311, 412, 412, 11, 11, -33, -33, -22, -11];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *(&raw mut constants as *mut i32).add(i);
            let pos = Int32NodeCache::find(cache, k);
            if !(*pos).is_null() {
                let mut nodes =
                    NodeVector::new(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
                Int32NodeCache::get_cached_nodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<NodeVector, false>(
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
                    NodeVector::new(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
                let n = TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), k),
                );
                *pos = n;
                Int32NodeCache::get_cached_nodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<NodeVector, false>(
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GetCachedNodes_int32".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 113)).0, get_type_id_graph_test(), SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), 113), SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), 113), UniquePtrNodeCacheTestGetCachedNodesInt32Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeCacheTestGetCachedNodesInt32Test>, UniquePtrNodeCacheTestGetCachedNodesInt32Test>(TestFactoryImpl::<NodeCacheTestGetCachedNodesInt32Test>::new_node_cache_test_get_cached_nodes_int32_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeCacheTestGetCachedNodesInt32Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(NODE_CACHE_TEST_GET_CACHED_NODES_INT32_TEST_VTABLE);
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
            cache = Int64NodeCache::construct(TestWithNativeContextAndZone::zone(
                this as *mut TestWithNativeContextAndZone
            ))
        );
        let mut constants: [isize; 22] =
            [0, 311, 12, 13, 14, 555, -555, -44, -33, -22, -11, 0, 311, 311, 412, 412, 11, 11, -33, -33, -22, -11];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *(&raw mut constants as *mut isize).add(i);
            let pos = Int64NodeCache::find(cache, k);
            if !(*pos).is_null() {
                let mut nodes =
                    NodeVector::new(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
                Int64NodeCache::get_cached_nodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<NodeVector, false>(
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
                    NodeVector::new(TestWithNativeContextAndZone::zone(this as *mut TestWithNativeContextAndZone));
                let n = TFGraph::new_node_2(
                    GraphTest::graph(this as *mut GraphTest),
                    CommonOperatorBuilder::int64_constant(GraphTest::common(this as *mut GraphTest), k),
                );
                *pos = n;
                Int64NodeCache::get_cached_nodes(cache, &raw mut nodes);
                {
                    let mut gtest_ar = rt::room!(AssertionResult);
                    PredicateFormatterFromMatcher::<ContainsMatcher>::call_2::<NodeVector, false>(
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
        make_and_register_test_info(&mut rt::scoped(string::with_s(c"NodeCacheTest".as_ptr(), rt::zeroed!(allocator<i8>))).0, c"GetCachedNodes_int64".as_ptr(), std::ptr::null::<i8>(), std::ptr::null::<i8>(), &mut rt::scoped(CodeLocation::new(&mut rt::scoped(string::with_s(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), rt::zeroed!(allocator<i8>))).0, 136)).0, get_type_id_graph_test(), SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), 136), SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".as_ptr(), 136), UniquePtrNodeCacheTestGetCachedNodesInt64Test::release(&mut rt::scoped(make_unique::<TestFactoryImpl<NodeCacheTestGetCachedNodesInt64Test>, UniquePtrNodeCacheTestGetCachedNodesInt64Test>(TestFactoryImpl::<NodeCacheTestGetCachedNodesInt64Test>::new_node_cache_test_get_cached_nodes_int64_test())).0) as *mut TestFactoryBase)
    };
}

impl NodeCacheTestGetCachedNodesInt64Test {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = rt::table!(NODE_CACHE_TEST_GET_CACHED_NODES_INT64_TEST_VTABLE);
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
