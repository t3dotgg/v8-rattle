// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/diamond-unittest.cc

use crate::lib::memory::{
    UniquePtrDiamondTestBranchHintTest, UniquePtrDiamondTestDiamondChainDiamondTest,
    UniquePtrDiamondTestDiamondChainNTest, UniquePtrDiamondTestDiamondChainNodeTest,
    UniquePtrDiamondTestDiamondNestedFalseTest, UniquePtrDiamondTestDiamondNestedTrueTest,
    UniquePtrDiamondTestDiamondPhisTest, UniquePtrDiamondTestSimpleDiamondTest, allocator, make_unique,
};
use crate::lib::string::basic_string;
use crate::src::base::logging::v8_fatal;
use crate::src::base::macros::arraysize;
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder, branch_hint_of};
use crate::src::compiler::diamond::Diamond;
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{is_branch, is_if_false, is_if_true, is_merge, is_phi};
use crate::test_::unittests::copies::src::base::logging::cmp_eq_impl_branch_hint;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_diamond_test;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryBase, TestFactoryImplVtable,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTest {
    pub base: GraphTest,
}

impl DiamondTest {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 5);
        *(this as *mut *const rt::Table) = &raw const DIAMOND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestVtable {
    pub destroy: unsafe fn(*mut DiamondTest),
    pub delete: unsafe fn(*mut DiamondTest),
    pub set_up: unsafe fn(*mut DiamondTest),
    pub tear_down: unsafe fn(*mut DiamondTest),
    pub test_body: unsafe fn(*mut DiamondTest),
    pub setup: unsafe fn(*mut DiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTestVtable {
        destroy: DiamondTest::destroy,
        delete: |p0| unsafe {
            DiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestSimpleDiamondTest {
    pub base: DiamondTest,
}

impl DiamondTestSimpleDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p = GraphTest::parameter(this as *mut GraphTest, 0);
        let d = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_branch(
                        t_2.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_3.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                            );
                            t_3.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d.branch".as_ptr(), &raw const d.branch);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        28,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_true(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d.if_true".as_ptr(), &raw const d.if_true);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        29,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_false(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d.if_false".as_ptr(), &raw const d.if_false);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        30,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_merge(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), d.if_true);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), d.if_false);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d.merge".as_ptr(), &raw const d.merge);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        31,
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
        rt::temp!(t_4, UniquePtrDiamondTestSimpleDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    25,
                );
                t_2.live()
            },
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                25,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                25,
            ),
            UniquePtrDiamondTestSimpleDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DiamondTestSimpleDiamondTest>>(
                    TestFactoryImplVtable::<DiamondTestSimpleDiamondTest>::new_diamond_test_simple_diamond_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTestSimpleDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DiamondTest::construct(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DIAMOND_TEST_SIMPLE_DIAMOND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiamondTest::destroy(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestSimpleDiamondTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub delete: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub set_up: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub tear_down: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub test_body: unsafe fn(*mut DiamondTestSimpleDiamondTest),
    pub setup: unsafe fn(*mut DiamondTestSimpleDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_SIMPLE_DIAMOND_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestSimpleDiamondTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiamondTestSimpleDiamondTestVtable {
            destroy: DiamondTestSimpleDiamondTest::destroy,
            delete: |p0| unsafe {
                DiamondTestSimpleDiamondTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DiamondTestSimpleDiamondTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainDiamondTest {
    pub base: DiamondTest,
}

impl DiamondTestDiamondChainDiamondTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let d0 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p0,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        let mut d1 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p1,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        Diamond::chain(&raw mut d1, &raw const d0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_branch(
                        t_2.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p1);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), d0.merge);
                            t_3.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d1.branch".as_ptr(), &raw const d1.branch);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        41,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_branch(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_2.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                            );
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d0.branch".as_ptr(), &raw const d0.branch);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        42,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_DIAMOND_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_chain_diamond_test_test_info() {
    *DIAMOND_TEST_DIAMOND_CHAIN_DIAMOND_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDiamondTestDiamondChainDiamondTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondChainDiamond".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    35,
                );
                t_2.live()
            },
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                35,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                35,
            ),
            UniquePtrDiamondTestDiamondChainDiamondTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DiamondTestDiamondChainDiamondTest>>(TestFactoryImplVtable::<DiamondTestDiamondChainDiamondTest>::new_diamond_test_diamond_chain_diamond_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTestDiamondChainDiamondTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DiamondTest::construct(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DIAMOND_TEST_DIAMOND_CHAIN_DIAMOND_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiamondTest::destroy(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainDiamondTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondChainDiamondTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondChainDiamondTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_DIAMOND_TEST_VTABLE: rt::Const<(
    rt::VTable<DiamondTestDiamondChainDiamondTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTestDiamondChainDiamondTestVtable {
        destroy: DiamondTestDiamondChainDiamondTest::destroy,
        delete: |p0| unsafe {
            DiamondTestDiamondChainDiamondTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DiamondTestDiamondChainDiamondTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainNodeTest {
    pub base: DiamondTest,
}

impl DiamondTestDiamondChainNodeTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let mut d1 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p1,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        let other = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 0),
        );
        Diamond::chain_node(&raw mut d1, other);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_branch(
                        t_2.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p1);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), other);
                            t_3.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d1.branch".as_ptr(), &raw const d1.branch);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        51,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_NODE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_chain_node_test_test_info() {
    *DIAMOND_TEST_DIAMOND_CHAIN_NODE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDiamondTestDiamondChainNodeTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondChainNode".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    46,
                );
                t_2.live()
            },
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                46,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                46,
            ),
            UniquePtrDiamondTestDiamondChainNodeTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DiamondTestDiamondChainNodeTest>>(
                    TestFactoryImplVtable::<DiamondTestDiamondChainNodeTest>::new_diamond_test_diamond_chain_node_test(
                    ),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTestDiamondChainNodeTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DiamondTest::construct(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DIAMOND_TEST_DIAMOND_CHAIN_NODE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiamondTest::destroy(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainNodeTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondChainNodeTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondChainNodeTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_NODE_TEST_VTABLE: rt::Const<
    (rt::VTable<DiamondTestDiamondChainNodeTestVtable>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTestDiamondChainNodeTestVtable {
        destroy: DiamondTestDiamondChainNodeTest::destroy,
        delete: |p0| unsafe {
            DiamondTestDiamondChainNodeTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DiamondTestDiamondChainNodeTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainNTest {
    pub base: DiamondTest,
}

impl DiamondTestDiamondChainNTest {
    pub unsafe fn test_body(this: *mut Self) {
        let mut params: [*mut Node; 5] = [
            GraphTest::parameter(this as *mut GraphTest, 0),
            GraphTest::parameter(this as *mut GraphTest, 1),
            GraphTest::parameter(this as *mut GraphTest, 2),
            GraphTest::parameter(this as *mut GraphTest, 3),
            GraphTest::parameter(this as *mut GraphTest, 4),
        ];
        let mut d: [Diamond; 5] = [
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[0],
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[1],
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[2],
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[3],
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            Diamond::new(
                GraphTest::graph(this as *mut GraphTest),
                GraphTest::common(this as *mut GraphTest),
                params[4],
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
        ];
        for i in 1..5i32 {
            Diamond::chain(
                (&raw mut d as *mut Diamond).offset(i as isize),
                (&raw mut d as *mut Diamond).offset((i - 1) as isize),
            );
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<*mut Node>);
                    rt::temp!(t_3, Matcher<*mut Node>);
                    rt::temp!(t_2, Matcher<*mut Node>);
                    rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                        is_branch(
                            t_2.p(),
                            {
                                <Matcher<*mut Node>>::construct_from_value(
                                    t.p(),
                                    *(&raw mut params as *mut *mut Node).offset(i as isize),
                                );
                                t.live()
                            },
                            {
                                <Matcher<*mut Node>>::construct_from_value(
                                    t_3.p(),
                                    (*(&raw mut d as *mut Diamond).offset((i - 1) as isize)).merge,
                                );
                                t_3.live()
                            },
                        );
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                        *mut Node,
                        *mut Node,
                        0,
                        MatcherCastImplNodePtrMatcherNode,
                    >(
                        &raw mut gtest_ar,
                        t_4.live(),
                        c"d[i].branch".as_ptr(),
                        &raw const (*(&raw mut d as *mut Diamond).offset(i as isize)).branch,
                    );
                }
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
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            66,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_N_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_chain_n_test_test_info() {
    *DIAMOND_TEST_DIAMOND_CHAIN_N_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDiamondTestDiamondChainNTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondChainN".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    55,
                );
                t_2.live()
            },
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                55,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                55,
            ),
            UniquePtrDiamondTestDiamondChainNTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DiamondTestDiamondChainNTest>>(
                    TestFactoryImplVtable::<DiamondTestDiamondChainNTest>::new_diamond_test_diamond_chain_n_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTestDiamondChainNTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DiamondTest::construct(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DIAMOND_TEST_DIAMOND_CHAIN_N_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiamondTest::destroy(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondChainNTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondChainNTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondChainNTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_CHAIN_N_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestDiamondChainNTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiamondTestDiamondChainNTestVtable {
            destroy: DiamondTestDiamondChainNTest::destroy,
            delete: |p0| unsafe {
                DiamondTestDiamondChainNTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DiamondTestDiamondChainNTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondNestedTrueTest {
    pub base: DiamondTest,
}

impl DiamondTestDiamondNestedTrueTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let d0 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p0,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        let mut d1 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p1,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        Diamond::nest(&raw mut d1, &raw const d0, true);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_branch(
                        t_2.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_3.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                            );
                            t_3.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d0.branch".as_ptr(), &raw const d0.branch);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        79,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_true(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d0.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d0.if_true".as_ptr(), &raw const d0.if_true);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        80,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_false(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d0.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d0.if_false".as_ptr(), &raw const d0.if_false);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        81,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_merge(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), d1.merge);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), d0.if_false);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d0.merge".as_ptr(), &raw const d0.merge);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        82,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_branch(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p1);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), d0.if_true);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d1.branch".as_ptr(), &raw const d1.branch);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        84,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_true(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d1.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d1.if_true".as_ptr(), &raw const d1.if_true);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        85,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_false(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d1.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d1.if_false".as_ptr(), &raw const d1.if_false);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        86,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_merge(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), d1.if_true);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), d1.if_false);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d1.merge".as_ptr(), &raw const d1.merge);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        87,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_NESTED_TRUE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_nested_true_test_test_info() {
    *DIAMOND_TEST_DIAMOND_NESTED_TRUE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDiamondTestDiamondNestedTrueTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondNested_true".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    71,
                );
                t_2.live()
            },
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                71,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                71,
            ),
            UniquePtrDiamondTestDiamondNestedTrueTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DiamondTestDiamondNestedTrueTest>>(TestFactoryImplVtable::<DiamondTestDiamondNestedTrueTest>::new_diamond_test_diamond_nested_true_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTestDiamondNestedTrueTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DiamondTest::construct(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DIAMOND_TEST_DIAMOND_NESTED_TRUE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiamondTest::destroy(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondNestedTrueTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondNestedTrueTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondNestedTrueTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_NESTED_TRUE_TEST_VTABLE: rt::Const<(
    rt::VTable<DiamondTestDiamondNestedTrueTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTestDiamondNestedTrueTestVtable {
        destroy: DiamondTestDiamondNestedTrueTest::destroy,
        delete: |p0| unsafe {
            DiamondTestDiamondNestedTrueTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DiamondTestDiamondNestedTrueTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondNestedFalseTest {
    pub base: DiamondTest,
}

impl DiamondTestDiamondNestedFalseTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let d0 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p0,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        let mut d1 = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p1,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        Diamond::nest(&raw mut d1, &raw const d0, false);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_branch(
                        t_2.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_3.p(),
                                TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                            );
                            t_3.live()
                        },
                    );
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d0.branch".as_ptr(), &raw const d0.branch);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        99,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_true(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d0.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d0.if_true".as_ptr(), &raw const d0.if_true);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        100,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_false(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d0.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d0.if_false".as_ptr(), &raw const d0.if_false);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        101,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_merge(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), d0.if_true);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), d1.merge);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d0.merge".as_ptr(), &raw const d0.merge);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_branch(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p1);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), d0.if_false);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d1.branch".as_ptr(), &raw const d1.branch);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        104,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_true(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d1.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d1.if_true".as_ptr(), &raw const d1.if_true);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        105,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                    is_if_false(t_2.p(), {
                        <Matcher<*mut Node>>::construct_from_value(t.p(), d1.branch);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"d1.if_false".as_ptr(), &raw const d1.if_false);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        106,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                    is_merge(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), d1.if_true);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), d1.if_false);
                            t_2.live()
                        },
                    );
                    t_3.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_4.live(), c"d1.merge".as_ptr(), &raw const d1.merge);
            }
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
                        c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                        107,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static DIAMOND_TEST_DIAMOND_NESTED_FALSE_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_nested_false_test_test_info() {
    *DIAMOND_TEST_DIAMOND_NESTED_FALSE_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDiamondTestDiamondNestedFalseTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondNested_false".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    91,
                );
                t_2.live()
            },
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                91,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                91,
            ),
            UniquePtrDiamondTestDiamondNestedFalseTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DiamondTestDiamondNestedFalseTest>>(TestFactoryImplVtable::<DiamondTestDiamondNestedFalseTest>::new_diamond_test_diamond_nested_false_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTestDiamondNestedFalseTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DiamondTest::construct(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DIAMOND_TEST_DIAMOND_NESTED_FALSE_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiamondTest::destroy(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondNestedFalseTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondNestedFalseTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondNestedFalseTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_NESTED_FALSE_TEST_VTABLE: rt::Const<(
    rt::VTable<DiamondTestDiamondNestedFalseTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DiamondTestDiamondNestedFalseTestVtable {
        destroy: DiamondTestDiamondNestedFalseTest::destroy,
        delete: |p0| unsafe {
            DiamondTestDiamondNestedFalseTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: DiamondTestDiamondNestedFalseTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondPhisTest {
    pub base: DiamondTest,
}

impl DiamondTestDiamondPhisTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let p1 = GraphTest::parameter(this as *mut GraphTest, 1);
        let p2 = GraphTest::parameter(this as *mut GraphTest, 2);
        let mut d = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            p0,
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        let mut types: [MachineRepresentation; 2] = [MachineRepresentation::Tagged, MachineRepresentation::Word32];
        let mut i: usize = 0;
        while i < arraysize!(types) {
            let phi = Diamond::phi(&raw mut d, *(&raw mut types as *mut MachineRepresentation).add(i), p1, p2);
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<*mut Node>);
                    rt::temp!(t_3, Matcher<*mut Node>);
                    rt::temp!(t_2, Matcher<*mut Node>);
                    rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                        is_branch(
                            t_2.p(),
                            {
                                <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                                t.live()
                            },
                            {
                                <Matcher<*mut Node>>::construct_from_value(
                                    t_3.p(),
                                    TFGraph::start(GraphTest::graph(this as *mut GraphTest)),
                                );
                                t_3.live()
                            },
                        );
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                        *mut Node,
                        *mut Node,
                        0,
                        MatcherCastImplNodePtrMatcherNode,
                    >(&raw mut gtest_ar, t_4.live(), c"d.branch".as_ptr(), &raw const d.branch);
                }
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
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            123,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<*mut Node>);
                    rt::temp!(t_2, Matcher<*mut Node>);
                    rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                        is_if_true(t_2.p(), {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), d.branch);
                            t.live()
                        });
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                        *mut Node,
                        *mut Node,
                        0,
                        MatcherCastImplNodePtrMatcherNode,
                    >(&raw mut gtest_ar, t_3.live(), c"d.if_true".as_ptr(), &raw const d.if_true);
                }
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
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            124,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<*mut Node>);
                    rt::temp!(t_2, Matcher<*mut Node>);
                    rt::temp!(t_3, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_3.p(), {
                        is_if_false(t_2.p(), {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), d.branch);
                            t.live()
                        });
                        t_2.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                        *mut Node,
                        *mut Node,
                        0,
                        MatcherCastImplNodePtrMatcherNode,
                    >(&raw mut gtest_ar, t_3.live(), c"d.if_false".as_ptr(), &raw const d.if_false);
                }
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
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            125,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<*mut Node>);
                    rt::temp!(t_2, Matcher<*mut Node>);
                    rt::temp!(t_3, Matcher<*mut Node>);
                    rt::temp!(t_4, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_4.p(), {
                        is_merge(
                            t_3.p(),
                            {
                                <Matcher<*mut Node>>::construct_from_value(t.p(), d.if_true);
                                t.live()
                            },
                            {
                                <Matcher<*mut Node>>::construct_from_value(t_2.p(), d.if_false);
                                t_2.live()
                            },
                        );
                        t_3.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                        *mut Node,
                        *mut Node,
                        0,
                        MatcherCastImplNodePtrMatcherNode,
                    >(&raw mut gtest_ar, t_4.live(), c"d.merge".as_ptr(), &raw const d.merge);
                }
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
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            126,
                            AssertionResult::failure_message(&raw const gtest_ar),
                        );
                        AssertHelper::assign(t_2.live(), a);
                    }
                }
            }
            {
                let mut gtest_ar = rt::room!(AssertionResult);
                {
                    rt::temp!(t, Matcher<MachineRepresentation>);
                    rt::temp!(t_2, Matcher<*mut Node>);
                    rt::temp!(t_3, Matcher<*mut Node>);
                    rt::temp!(t_4, Matcher<*mut Node>);
                    rt::temp!(t_5, Matcher<*mut Node>);
                    rt::temp!(t_6, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                    make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_6.p(), {
                        is_phi(
                            t_5.p(),
                            {
                                <Matcher<MachineRepresentation>>::construct_from_value(
                                    t.p(),
                                    *(&raw mut types as *mut MachineRepresentation).add(i),
                                );
                                t.live()
                            },
                            {
                                <Matcher<*mut Node>>::construct_from_value(t_2.p(), p1);
                                t_2.live()
                            },
                            {
                                <Matcher<*mut Node>>::construct_from_value(t_3.p(), p2);
                                t_3.live()
                            },
                            {
                                <Matcher<*mut Node>>::construct_from_value(t_4.p(), d.merge);
                                t_4.live()
                            },
                        );
                        t_5.live()
                    });
                    PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                        *mut Node,
                        *mut Node,
                        0,
                        MatcherCastImplNodePtrMatcherNode,
                    >(&raw mut gtest_ar, t_6.live(), c"phi".as_ptr(), &raw const phi);
                }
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
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            127,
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

pub static DIAMOND_TEST_DIAMOND_PHIS_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_diamond_phis_test_test_info() {
    *DIAMOND_TEST_DIAMOND_PHIS_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrDiamondTestDiamondPhisTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"DiamondPhis".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    111,
                );
                t_2.live()
            },
            get_type_id_diamond_test(),
            SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                111,
            ),
            SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                111,
            ),
            UniquePtrDiamondTestDiamondPhisTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<DiamondTestDiamondPhisTest>>(
                    TestFactoryImplVtable::<DiamondTestDiamondPhisTest>::new_diamond_test_diamond_phis_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl DiamondTestDiamondPhisTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DiamondTest::construct(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DIAMOND_TEST_DIAMOND_PHIS_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiamondTest::destroy(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestDiamondPhisTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub delete: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub set_up: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub tear_down: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub test_body: unsafe fn(*mut DiamondTestDiamondPhisTest),
    pub setup: unsafe fn(*mut DiamondTestDiamondPhisTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_DIAMOND_PHIS_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestDiamondPhisTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiamondTestDiamondPhisTestVtable {
            destroy: DiamondTestDiamondPhisTest::destroy,
            delete: |p0| unsafe {
                DiamondTestDiamondPhisTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DiamondTestDiamondPhisTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestBranchHintTest {
    pub base: DiamondTest,
}

impl DiamondTestBranchHintTest {
    pub unsafe fn test_body(this: *mut Self) {
        let dn = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            GraphTest::parameter(this as *mut GraphTest, 0),
            BranchHint::None,
            BranchSemantics::Unspecified,
        );
        let _cmp = cmp_eq_impl_branch_hint(BranchHint::None, branch_hint_of(Node::op(dn.branch)));
        rt::check!(_cmp, v8_fatal, c"BranchHint::kNone == BranchHintOf(dn.branch->op())");
        let dt = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            GraphTest::parameter(this as *mut GraphTest, 0),
            BranchHint::True,
            BranchSemantics::Unspecified,
        );
        let _cmp = cmp_eq_impl_branch_hint(BranchHint::True, branch_hint_of(Node::op(dt.branch)));
        rt::check!(_cmp, v8_fatal, c"BranchHint::kTrue == BranchHintOf(dt.branch->op())");
        let df = Diamond::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            GraphTest::parameter(this as *mut GraphTest, 0),
            BranchHint::False,
            BranchSemantics::Unspecified,
        );
        let _cmp = cmp_eq_impl_branch_hint(BranchHint::False, branch_hint_of(Node::op(df.branch)));
        rt::check!(_cmp, v8_fatal, c"BranchHint::kFalse == BranchHintOf(df.branch->op())");
    }
}

pub static DIAMOND_TEST_BRANCH_HINT_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_diamond_test_branch_hint_test_test_info() {
    *DIAMOND_TEST_BRANCH_HINT_TEST_TEST_INFO.start() =
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_2, CodeLocation);
            rt::temp!(t_4, UniquePtrDiamondTestBranchHintTest);
            <basic_string<i8>>::construct_with_s(t.p(), c"DiamondTest".as_ptr(), rt::zeroed!(allocator<i8>));
            make_and_register_test_info(
                t.live(),
                c"BranchHint".as_ptr(),
                std::ptr::null::<i8>(),
                std::ptr::null::<i8>(),
                {
                    CodeLocation::construct(
                        t_2.p(),
                        {
                            <basic_string<i8>>::construct_with_s(
                                t_3.p(),
                                c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        },
                        132,
                    );
                    t_2.live()
                },
                get_type_id_diamond_test(),
                SuiteApiResolver::<DiamondTest>::get_set_up_case_or_suite(
                    c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                    132,
                ),
                SuiteApiResolver::<DiamondTest>::get_tear_down_case_or_suite(
                    c"../../test/unittests/compiler/diamond-unittest.cc".as_ptr(),
                    132,
                ),
                UniquePtrDiamondTestBranchHintTest::release({
                    *t_4.p() = make_unique::<TestFactoryImplVtable<DiamondTestBranchHintTest>>(
                        TestFactoryImplVtable::<DiamondTestBranchHintTest>::new_diamond_test_branch_hint_test(),
                    );
                    t_4.live()
                }) as *mut TestFactoryBase,
            )
        };
}

impl DiamondTestBranchHintTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        DiamondTest::construct(this as *mut DiamondTest);
        *(this as *mut *const rt::Table) =
            &raw const DIAMOND_TEST_BRANCH_HINT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { DiamondTest::destroy(this as *mut DiamondTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiamondTestBranchHintTestVtable {
    pub destroy: unsafe fn(*mut DiamondTestBranchHintTest),
    pub delete: unsafe fn(*mut DiamondTestBranchHintTest),
    pub set_up: unsafe fn(*mut DiamondTestBranchHintTest),
    pub tear_down: unsafe fn(*mut DiamondTestBranchHintTest),
    pub test_body: unsafe fn(*mut DiamondTestBranchHintTest),
    pub setup: unsafe fn(*mut DiamondTestBranchHintTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static DIAMOND_TEST_BRANCH_HINT_TEST_VTABLE: rt::Const<(rt::VTable<DiamondTestBranchHintTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: DiamondTestBranchHintTestVtable {
            destroy: DiamondTestBranchHintTest::destroy,
            delete: |p0| unsafe {
                DiamondTestBranchHintTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: DiamondTestBranchHintTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));
