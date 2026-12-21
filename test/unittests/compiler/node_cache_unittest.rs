// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/node-cache-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrNodeCacheTestGetCachedNodesInt32Test, UniquePtrNodeCacheTestGetCachedNodesInt64Test,
    UniquePtrNodeCacheTestInt32ConstantBackToBackTest, UniquePtrNodeCacheTestInt32ConstantFiveTest,
    UniquePtrNodeCacheTestInt32ConstantHitsTest, UniquePtrNodeCacheTestInt64ConstantBackToBackTest,
    UniquePtrNodeCacheTestInt64ConstantHitsTest, allocator, make_unique,
};
use crate::lib::string::string;
use crate::src::base::macros::arraysize;
use crate::src::compiler::node::Node;
use crate::src::compiler::node_cache::{Int32NodeCache, Int64NodeCache};
use crate::src::zone::zone_containers::NodeVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::contains;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_graph_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::expect_that_4;
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, assert_true, expect_eq_4, expect_eq_5,
    expect_lt_3,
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
pub struct NodeCacheTestInt32ConstantBackToBackTest {
    pub base: GraphTest,
}

rt::derives!(NodeCacheTestInt32ConstantBackToBackTest, base: GraphTest);

impl NodeCacheTestInt32ConstantBackToBackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(cache = Int32NodeCache::construct(self.zone()));
        let mut i: i32 = -2000000000;
        while i < 2000000000 {
            let pos = cache.find(i);
            assert_true!(
                !pos.is_null(),
                c"../../test/unittests/compiler/node-cache-unittest.cc",
                c"pos != nullptr",
                24
            );
            for _ in 0..3i32 {
                let npos = cache.find(i);
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Ptr<Node>>, Ptr<Ptr<Node>>, ()>(c"pos".p(), c"npos".p(), pos.p(), npos.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                            27,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i += 3315177;
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int32Constant_back_to_back".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 19)).0), get_type_id_graph_test(), SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), 19), SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), 19), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeCacheTestInt32ConstantBackToBackTest>(TestFactoryImpl::<NodeCacheTestInt32ConstantBackToBackTest>::new_node_cache_test_int32_constant_back_to_back_test())).0).release().cast())
    };
}

impl NodeCacheTestInt32ConstantBackToBackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_CACHE_TEST_INT32_CONSTANT_BACK_TO_BACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeCacheTestInt32ConstantBackToBackTestVtable {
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
pub struct NodeCacheTestInt32ConstantFiveTest {
    pub base: GraphTest,
}

rt::derives!(NodeCacheTestInt32ConstantFiveTest, base: GraphTest);

impl NodeCacheTestInt32ConstantFiveTest {
    pub unsafe fn test_body(&self) {
        rt::object!(cache = Int32NodeCache::construct(self.zone()));
        let mut constants: [i32; 5] = [i32::MIN, -77, 0, 1, -1];
        rt::local!(nodes, [Ptr<Node>; size_of::<[i8; 5]>()]);
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *constants.p().cast::<i32>().add(i);
            let node = self.graph().new_node_2(self.common().int32_constant(k));
            let p = nodes.cast::<Ptr<Node>>().add(i);
            *p.m() = node;
            *cache.find(k).m() = *p;
            i += 1;
        }
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            {
                let k = *constants.p().cast::<i32>().add(i);
                expect_eq_5!(
                    nodes.cast::<Ptr<Node>>().add(i),
                    cache.find(k),
                    c"nodes[i]",
                    c"*cache.Find(k)",
                    c"../../test/unittests/compiler/node-cache-unittest.cc",
                    46
                );
            }
            i += 1;
        }
    }
}

pub static NODE_CACHE_TEST_INT32_CONSTANT_FIVE_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_int32_constant_five_test_test_info() {
    *NODE_CACHE_TEST_INT32_CONSTANT_FIVE_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeCacheTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Int32Constant_five".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    33,
                ))
                .0,
            ),
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                33,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                33,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeCacheTestInt32ConstantFiveTest>(
                    TestFactoryImpl::<NodeCacheTestInt32ConstantFiveTest>::new_node_cache_test_int32_constant_five_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeCacheTestInt32ConstantFiveTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_CACHE_TEST_INT32_CONSTANT_FIVE_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeCacheTestInt32ConstantFiveTestVtable {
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
pub struct NodeCacheTestInt32ConstantHitsTest {
    pub base: GraphTest,
}

rt::derives!(NodeCacheTestInt32ConstantHitsTest, base: GraphTest);

impl NodeCacheTestInt32ConstantHitsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(cache = Int32NodeCache::construct(self.zone()));
        let size: i32 = 1500;
        let nodes = self.zone().allocate_array::<Ptr<Node>>(size as usize);
        for i in 0..size {
            let v = i * -55;
            *nodes.offset(i as isize).m() = self.graph().new_node_2(self.common().int32_constant(v));
            *cache.find(v).m() = *nodes.offset(i as isize);
        }
        let mut hits: i32 = 0;
        for i in 0..size {
            let v = i * -55;
            let pos = cache.find(v);
            if !(*pos).is_null() {
                expect_eq_4!(
                    nodes.offset(i as isize),
                    pos,
                    c"nodes[i]",
                    c"*pos",
                    c"../../test/unittests/compiler/node-cache-unittest.cc",
                    67
                );
                hits = hits.wrapping_add(1);
            }
        }
        expect_lt_3!(
            Ptr::to(&mut 4),
            hits.p(),
            c"4",
            c"hits",
            c"../../test/unittests/compiler/node-cache-unittest.cc",
            71
        );
    }
}

pub static NODE_CACHE_TEST_INT32_CONSTANT_HITS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_int32_constant_hits_test_test_info() {
    *NODE_CACHE_TEST_INT32_CONSTANT_HITS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeCacheTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Int32Constant_hits".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    51,
                ))
                .0,
            ),
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                51,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                51,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeCacheTestInt32ConstantHitsTest>(
                    TestFactoryImpl::<NodeCacheTestInt32ConstantHitsTest>::new_node_cache_test_int32_constant_hits_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeCacheTestInt32ConstantHitsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_CACHE_TEST_INT32_CONSTANT_HITS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeCacheTestInt32ConstantHitsTestVtable {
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
pub struct NodeCacheTestInt64ConstantBackToBackTest {
    pub base: GraphTest,
}

rt::derives!(NodeCacheTestInt64ConstantBackToBackTest, base: GraphTest);

impl NodeCacheTestInt64ConstantBackToBackTest {
    pub unsafe fn test_body(&self) {
        rt::object!(cache = Int64NodeCache::construct(self.zone()));
        let mut i: isize = -2000000000;
        while i < 2000000000 {
            let pos = cache.find(i);
            assert_true!(
                !pos.is_null(),
                c"../../test/unittests/compiler/node-cache-unittest.cc",
                c"pos != nullptr",
                80
            );
            for _ in 0..3i32 {
                let npos = cache.find(i);
                rt::object!(AssertionResult, mut gtest_ar = EqHelper::compare::<Ptr<Ptr<Node>>, Ptr<Ptr<Node>>, ()>(c"pos".p(), c"npos".p(), pos.p(), npos.p()));
                if !gtest_ar.to_bool() {
                    rt::object!(t = Message::construct());
                    rt::object!(
                        t_2 = AssertHelper::construct(
                            TestPartResultType::NonFatalFailure,
                            c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                            83,
                            gtest_ar.failure_message()
                        )
                    );
                    t_2.assign(t);
                }
            }
            i += 3315177;
        }
    }
}

pub static NODE_CACHE_TEST_INT64_CONSTANT_BACK_TO_BACK_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_int64_constant_back_to_back_test_test_info() {
    *NODE_CACHE_TEST_INT64_CONSTANT_BACK_TO_BACK_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"Int64Constant_back_to_back".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 75)).0), get_type_id_graph_test(), SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), 75), SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), 75), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeCacheTestInt64ConstantBackToBackTest>(TestFactoryImpl::<NodeCacheTestInt64ConstantBackToBackTest>::new_node_cache_test_int64_constant_back_to_back_test())).0).release().cast())
    };
}

impl NodeCacheTestInt64ConstantBackToBackTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_CACHE_TEST_INT64_CONSTANT_BACK_TO_BACK_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeCacheTestInt64ConstantBackToBackTestVtable {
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
pub struct NodeCacheTestInt64ConstantHitsTest {
    pub base: GraphTest,
}

rt::derives!(NodeCacheTestInt64ConstantHitsTest, base: GraphTest);

impl NodeCacheTestInt64ConstantHitsTest {
    pub unsafe fn test_body(&self) {
        rt::object!(cache = Int64NodeCache::construct(self.zone()));
        let size: i32 = 1500;
        let nodes = self.zone().allocate_array::<Ptr<Node>>(size as usize);
        for i in 0..size {
            let v = i as isize * 5003001;
            *nodes.offset(i as isize).m() = self.graph().new_node_2(self.common().int32_constant(i));
            *cache.find(v).m() = *nodes.offset(i as isize);
        }
        let mut hits: i32 = 0;
        for i in 0..size {
            let v = i as isize * 5003001;
            let pos = cache.find(v);
            if !(*pos).is_null() {
                expect_eq_4!(
                    nodes.offset(i as isize),
                    pos,
                    c"nodes[i]",
                    c"*pos",
                    c"../../test/unittests/compiler/node-cache-unittest.cc",
                    105
                );
                hits = hits.wrapping_add(1);
            }
        }
        expect_lt_3!(
            Ptr::to(&mut 4),
            hits.p(),
            c"4",
            c"hits",
            c"../../test/unittests/compiler/node-cache-unittest.cc",
            109
        );
    }
}

pub static NODE_CACHE_TEST_INT64_CONSTANT_HITS_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_int64_constant_hits_test_test_info() {
    *NODE_CACHE_TEST_INT64_CONSTANT_HITS_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"NodeCacheTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"Int64Constant_hits".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    89,
                ))
                .0,
            ),
            get_type_id_graph_test(),
            SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                89,
            ),
            SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/node-cache-unittest.cc".p(),
                89,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrNodeCacheTestInt64ConstantHitsTest>(
                    TestFactoryImpl::<NodeCacheTestInt64ConstantHitsTest>::new_node_cache_test_int64_constant_hits_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl NodeCacheTestInt64ConstantHitsTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(NODE_CACHE_TEST_INT64_CONSTANT_HITS_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeCacheTestInt64ConstantHitsTestVtable {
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
pub struct NodeCacheTestGetCachedNodesInt32Test {
    pub base: GraphTest,
}

rt::derives!(NodeCacheTestGetCachedNodesInt32Test, base: GraphTest);

impl NodeCacheTestGetCachedNodesInt32Test {
    pub unsafe fn test_body(&self) {
        rt::object!(cache = Int32NodeCache::construct(self.zone()));
        let mut constants: [i32; 22] =
            [0, 311, 12, 13, 14, 555, -555, -44, -33, -22, -11, 0, 311, 311, 412, 412, 11, 11, -33, -33, -22, -11];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *constants.p().cast::<i32>().add(i);
            let pos = cache.find(k);
            if !(*pos).is_null() {
                let mut nodes = NodeVector::new(self.zone());
                cache.get_cached_nodes(nodes.p());
                expect_that_4!(nodes.p(), contains(*pos), 124);
            } else {
                let mut nodes = NodeVector::new(self.zone());
                let n = self.graph().new_node_2(self.common().int32_constant(k));
                *pos.m() = n;
                cache.get_cached_nodes(nodes.p());
                expect_that_4!(nodes.p(), contains(n), 130);
            }
            i += 1;
        }
    }
}

pub static NODE_CACHE_TEST_GET_CACHED_NODES_INT32_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_get_cached_nodes_int32_test_test_info() {
    *NODE_CACHE_TEST_GET_CACHED_NODES_INT32_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetCachedNodes_int32".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 113)).0), get_type_id_graph_test(), SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), 113), SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), 113), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeCacheTestGetCachedNodesInt32Test>(TestFactoryImpl::<NodeCacheTestGetCachedNodesInt32Test>::new_node_cache_test_get_cached_nodes_int32_test())).0).release().cast())
    };
}

impl NodeCacheTestGetCachedNodesInt32Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_CACHE_TEST_GET_CACHED_NODES_INT32_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeCacheTestGetCachedNodesInt32TestVtable {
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
pub struct NodeCacheTestGetCachedNodesInt64Test {
    pub base: GraphTest,
}

rt::derives!(NodeCacheTestGetCachedNodesInt64Test, base: GraphTest);

impl NodeCacheTestGetCachedNodesInt64Test {
    pub unsafe fn test_body(&self) {
        rt::object!(cache = Int64NodeCache::construct(self.zone()));
        let mut constants: [isize; 22] =
            [0, 311, 12, 13, 14, 555, -555, -44, -33, -22, -11, 0, 311, 311, 412, 412, 11, 11, -33, -33, -22, -11];
        let mut i: usize = 0;
        while i < arraysize!(constants) {
            let k = *constants.p().cast::<isize>().add(i);
            let pos = cache.find(k);
            if !(*pos).is_null() {
                let mut nodes = NodeVector::new(self.zone());
                cache.get_cached_nodes(nodes.p());
                expect_that_4!(nodes.p(), contains(*pos), 147);
            } else {
                let mut nodes = NodeVector::new(self.zone());
                let n = self.graph().new_node_2(self.common().int64_constant(k));
                *pos.m() = n;
                cache.get_cached_nodes(nodes.p());
                expect_that_4!(nodes.p(), contains(n), 153);
            }
            i += 1;
        }
    }
}

pub static NODE_CACHE_TEST_GET_CACHED_NODES_INT64_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_node_cache_test_get_cached_nodes_int64_test_test_info() {
    *NODE_CACHE_TEST_GET_CACHED_NODES_INT64_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"NodeCacheTest".p(), rt::zeroed!(allocator<i8>))).0), c"GetCachedNodes_int64".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 136)).0), get_type_id_graph_test(), SuiteApiResolver::<GraphTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), 136), SuiteApiResolver::<GraphTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/node-cache-unittest.cc".p(), 136), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrNodeCacheTestGetCachedNodesInt64Test>(TestFactoryImpl::<NodeCacheTestGetCachedNodesInt64Test>::new_node_cache_test_get_cached_nodes_int64_test())).0).release().cast())
    };
}

impl NodeCacheTestGetCachedNodesInt64Test {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(NODE_CACHE_TEST_GET_CACHED_NODES_INT64_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: NodeCacheTestGetCachedNodesInt64TestVtable {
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
