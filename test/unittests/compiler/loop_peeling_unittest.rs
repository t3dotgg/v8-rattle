// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/loop-peeling-unittest.cc

use crate::lib::memory::{
    UniquePtrLoopPeelingTestSimpleInnerCounterPeelInnerTest, UniquePtrLoopPeelingTestSimpleLoopTest,
    UniquePtrLoopPeelingTestSimpleLoopWithCounterTest, UniquePtrLoopPeelingTestSimpleLoopWithUnmarkedExitTest,
    UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest,
    UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest, UniquePtrLoopPeelingTestTwoBackedgeLoopTest,
    UniquePtrLoopPeelingTestTwoBackedgeLoopWithCounterTest, UniquePtrLoopPeelingTestTwoBackedgeLoopWithPhiTest,
    UniquePtrLoopPeelingTestTwoExitLoopTest, allocator, make_unique,
};
use crate::lib::ostream::shl_4;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::{BranchSemantics, CommonOperatorBuilder};
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::loop_analysis::{LoopFinder, LoopTree, LoopTreeLoop};
use crate::src::compiler::loop_peeling::{LoopPeeler, PeeledIteration};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_graph_visualizer::AsRPO;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_branch, is_if_false, is_if_true, is_int32_add, is_int32_constant, is_loop, is_loop_with_control2_matcher,
    is_merge, is_phi, is_phi_with_merge_matcher, is_return,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::all_of;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_loop_peeling_test;
use crate::test_::unittests::test_utils::{WithInternalIsolateMixinTestWithContext, WithZoneMixin};
use crate::testing::gmock_support::{Capture, capture_eq};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    MatcherCastImplNodePtrMatcherNode, PredicateFormatterFromMatcher, VariadicMatcher,
    make_predicate_formatter_from_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, EqHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, cmp_helper_ne_mutrtcvoid,
    cmp_helper_ne_ptr_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::{
    AssertionResult, AssertionResultExpectation,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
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
pub struct While {
    pub loop_: *mut Node,
    pub branch: *mut Node,
    pub if_true: *mut Node,
    pub if_false: *mut Node,
    pub exit: *mut Node,
}

/// A helper for building branches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Branch {
    pub branch: *mut Node,
    pub if_true: *mut Node,
    pub if_false: *mut Node,
}

/// A helper for building counters attached to loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counter {
    pub base: *mut Node,
    pub inc: *mut Node,
    pub phi: *mut Node,
    pub add: *mut Node,
    pub exit_marker: *mut Node,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest {
    pub base: GraphTest,
    pub machine: MachineOperatorBuilder,
}

impl LoopPeelingTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        GraphTest::construct(this as *mut GraphTest, 1);
        *(this as *mut *const rt::Table) = &raw const LOOP_PEELING_TEST_VTABLE.0.0.slots as *const rt::Table;
        MachineOperatorBuilder::construct(
            &raw mut (*this).machine,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { GraphTest::destroy(this as *mut GraphTest); }

    #[inline]
    pub unsafe fn machine(this: *mut Self) -> *mut MachineOperatorBuilder { &raw mut (*this).machine }

    #[inline]
    pub unsafe fn get_loop_tree(this: *mut Self) -> *mut LoopTree {
        if (*V8_FLAGS.p()).trace_turbo_graph.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_4::<StdoutStream, *const AsRPO>(t.live(), &AsRPO::new(GraphTest::graph(this as *mut GraphTest)));
            }
        }
        rt::object!(
            zone = Zone::construct(
                Isolate::allocator(WithInternalIsolateMixinTestWithContext::isolate(
                    this as *const WithInternalIsolateMixinTestWithContext
                )),
                c"GetLoopTree".as_ptr()
            )
        );
        LoopFinder::build_loop_tree(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::tick_counter(this as *mut GraphTest),
            zone,
        )
    }

    #[inline]
    pub unsafe fn peel_one(this: *mut Self) -> *mut PeeledIteration {
        let loop_tree = Self::get_loop_tree(this);
        let loop_ = *ZoneVector::<*mut LoopTreeLoop>::index_const(LoopTree::outer_loops(loop_tree), 0);
        let mut peeler = LoopPeeler::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            loop_tree,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LoopPeeler::can_peel(&raw mut peeler, loop_)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        75,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"peeler.CanPeel(loop)".as_ptr(),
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
        Self::peel(this, peeler, loop_)
    }

    #[inline]
    pub unsafe fn peel(this: *mut Self, mut peeler: LoopPeeler, loop_: *mut LoopTreeLoop) -> *mut PeeledIteration {
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LoopPeeler::can_peel(&raw mut peeler, loop_)),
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
                        TestPartResultType::NonFatalFailure,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        80,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"peeler.CanPeel(loop)".as_ptr(),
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
        let peeled = LoopPeeler::peel(&raw mut peeler, loop_);
        if (*V8_FLAGS.p()).trace_turbo_graph.to_bool() {
            {
                rt::temp!(t, StdoutStream);
                StdoutStream::construct(t.p());
                shl_4::<StdoutStream, *const AsRPO>(t.live(), &AsRPO::new(GraphTest::graph(this as *mut GraphTest)));
            }
        }
        peeled
    }

    #[inline]
    pub unsafe fn insert_return(this: *mut Self, val: *mut Node, effect: *mut Node, control: *mut Node) -> *mut Node {
        let zero = TFGraph::new_node_2(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::int32_constant(GraphTest::common(this as *mut GraphTest), 0),
        );
        let r = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::return_(GraphTest::common(this as *mut GraphTest), 1),
            zero,
            val,
            effect,
            control,
        );
        TFGraph::set_end(GraphTest::graph(this as *mut GraphTest), r);
        r
    }

    #[inline]
    pub unsafe fn expect_peeled(this: *mut Self, node: *mut Node, iter: *mut PeeledIteration) -> *mut Node {
        let p = PeeledIteration::map(iter, node);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_ptr_ptr::<Node>(
                &raw mut gtest_ar,
                c"node".as_ptr(),
                c"p".as_ptr(),
                &raw const node,
                &raw const p,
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        97,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        p
    }

    #[inline]
    pub unsafe fn expect_not_peeled(this: *mut Self, node: *mut Node, iter: *mut PeeledIteration) {
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare::<*mut Node, *mut Node>(
                &raw mut gtest_ar,
                c"node".as_ptr(),
                c"iter->map(node)".as_ptr(),
                &raw const node,
                &PeeledIteration::map(iter, node),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        102,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn new_while(this: *mut Self, cond: *mut Node, mut control: *mut Node) -> While {
        if control.is_null() {
            control = GraphTest::start(this as *mut GraphTest);
        }
        let mut w = rt::room!(While);
        w.loop_ = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            control,
            control,
        );
        w.branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            cond,
            w.loop_,
        );
        w.if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            w.branch,
        );
        w.if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            w.branch,
        );
        w.exit = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit(GraphTest::common(this as *mut GraphTest)),
            w.if_false,
            w.loop_,
        );
        Node::replace_input(w.loop_, 1, w.if_true);
        w
    }

    #[inline]
    pub unsafe fn nest(this: *mut Self, a: *mut While, b: *mut While) {
        Node::replace_input((*b).loop_, 1, (*a).exit);
        Node::replace_input((*a).loop_, 0, (*b).if_true);
    }

    #[inline]
    pub unsafe fn new_phi(this: *mut Self, w: *mut While, a: *mut Node, b: *mut Node) -> *mut Node {
        TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 2),
            a,
            b,
            (*w).loop_,
        )
    }

    #[inline]
    pub unsafe fn new_branch(this: *mut Self, cond: *mut Node, mut control: *mut Node) -> Branch {
        let mut b = rt::room!(Branch);
        if control.is_null() {
            control = GraphTest::start(this as *mut GraphTest);
        }
        b.branch = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::branch(
                GraphTest::common(this as *mut GraphTest),
                BranchHint::None,
                BranchSemantics::Unspecified,
            ),
            cond,
            control,
        );
        b.if_true = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_true(GraphTest::common(this as *mut GraphTest)),
            b.branch,
        );
        b.if_false = TFGraph::new_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::if_false(GraphTest::common(this as *mut GraphTest)),
            b.branch,
        );
        b
    }

    #[inline]
    pub unsafe fn new_counter(this: *mut Self, w: *mut While, b: i32, k: i32) -> Counter {
        let mut c = rt::room!(Counter);
        c.base = GraphTest::int32_constant(this as *mut GraphTest, b);
        c.inc = GraphTest::int32_constant(this as *mut GraphTest, k);
        c.phi = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 2),
            c.base,
            c.base,
            (*w).loop_,
        );
        c.add = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            MachineOperatorBuilder::int32_add(Self::machine(this)),
            c.phi,
            c.inc,
        );
        Node::replace_input(c.phi, 1, c.add);
        c.exit_marker = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit_value(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Tagged,
            ),
            c.phi,
            (*w).exit,
        );
        c
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTest),
    pub delete: unsafe fn(*mut LoopPeelingTest),
    pub set_up: unsafe fn(*mut LoopPeelingTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTest),
    pub test_body: unsafe fn(*mut LoopPeelingTest),
    pub setup: unsafe fn(*mut LoopPeelingTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_VTABLE: rt::Const<(rt::VTable<LoopPeelingTestVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestVtable {
        destroy: LoopPeelingTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTest::destroy(p0);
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
pub struct LoopPeelingTestSimpleLoopTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestSimpleLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let w = LoopPeelingTest::new_while(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            p0,
            GraphTest::start(this as *mut GraphTest),
            w.exit,
        );
        let peeled = LoopPeelingTest::peel_one(this as *mut LoopPeelingTest);
        let br1 = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, w.branch, peeled);
        let if_true1 = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, w.if_true, peeled);
        let if_false1 = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, w.if_false, peeled);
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
                                GraphTest::start(this as *mut GraphTest),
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
                >(&raw mut gtest_ar, t_4.live(), c"br1".as_ptr(), &raw const br1);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        163,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), br1);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_true1".as_ptr(), &raw const if_true1);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        164,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), br1);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_false1".as_ptr(), &raw const if_false1);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        165,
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
                    is_loop(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), if_true1);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), w.if_true);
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
                >(&raw mut gtest_ar, t_4.live(), c"w.loop".as_ptr(), &raw const w.loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        167,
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
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                    is_return(
                        t_6.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_2.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_2.live()
                        },
                        {
                            is_merge(
                                t_5.p(),
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), w.if_false);
                                    t_3.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_4.p(), if_false1);
                                    t_4.live()
                                },
                            );
                            t_5.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_7.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        168,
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
        rt::temp!(t_4, UniquePtrLoopPeelingTestSimpleLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    152,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                152,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                152,
            ),
            UniquePtrLoopPeelingTestSimpleLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestSimpleLoopTest>>(
                    TestFactoryImplVtable::<LoopPeelingTestSimpleLoopTest>::new_loop_peeling_test_simple_loop_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestSimpleLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_SIMPLE_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleLoopTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestSimpleLoopTest),
    pub delete: unsafe fn(*mut LoopPeelingTestSimpleLoopTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestSimpleLoopTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestSimpleLoopTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestSimpleLoopTest),
    pub setup: unsafe fn(*mut LoopPeelingTestSimpleLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_SIMPLE_LOOP_TEST_VTABLE: rt::Const<(rt::VTable<LoopPeelingTestSimpleLoopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopPeelingTestSimpleLoopTestVtable {
            destroy: LoopPeelingTestSimpleLoopTest::destroy,
            delete: |p0| unsafe {
                LoopPeelingTestSimpleLoopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopPeelingTestSimpleLoopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleLoopWithCounterTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestSimpleLoopWithCounterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut w = LoopPeelingTest::new_while(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let c = LoopPeelingTest::new_counter(this as *mut LoopPeelingTest, &raw mut w, 0, 1);
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            c.exit_marker,
            GraphTest::start(this as *mut GraphTest),
            w.exit,
        );
        let peeled = LoopPeelingTest::peel_one(this as *mut LoopPeelingTest);
        let br1 = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, w.branch, peeled);
        let if_true1 = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, w.if_true, peeled);
        let if_false1 = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, w.if_false, peeled);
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
                                GraphTest::start(this as *mut GraphTest),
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
                >(&raw mut gtest_ar, t_4.live(), c"br1".as_ptr(), &raw const br1);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        184,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), br1);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_true1".as_ptr(), &raw const if_true1);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        185,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), br1);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_false1".as_ptr(), &raw const if_false1);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        186,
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
                    is_loop(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), if_true1);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), w.if_true);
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
                >(&raw mut gtest_ar, t_4.live(), c"w.loop".as_ptr(), &raw const w.loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        187,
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
                    is_int32_add(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), c.base);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), c.inc);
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
                >(
                    &raw mut gtest_ar, t_4.live(), c"peeled->map(c.add)".as_ptr(), &PeeledIteration::map(peeled, c.add)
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        189,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), w.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), if_false1);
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
                >(&raw mut gtest_ar, t_4.live(), c"w.exit".as_ptr(), &raw const w.exit);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        191,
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
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_9.p(), {
                    is_return(
                        t_8.p(),
                        {
                            is_phi(
                                t_5.p(),
                                {
                                    <Matcher<MachineRepresentation>>::construct_from_value(
                                        t.p(),
                                        MachineRepresentation::Tagged,
                                    );
                                    t.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), c.phi);
                                    t_2.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), c.base);
                                    t_3.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_4.p(), w.exit);
                                    t_4.live()
                                },
                            );
                            t_5.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_6.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_6.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_7.p(), w.exit);
                            t_7.live()
                        },
                    );
                    t_8.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_9.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        194,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_COUNTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_loop_with_counter_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_COUNTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestSimpleLoopWithCounterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleLoopWithCounter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    172,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                172,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                172,
            ),
            UniquePtrLoopPeelingTestSimpleLoopWithCounterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestSimpleLoopWithCounterTest>>(TestFactoryImplVtable::<LoopPeelingTestSimpleLoopWithCounterTest>::new_loop_peeling_test_simple_loop_with_counter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestSimpleLoopWithCounterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_COUNTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleLoopWithCounterTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestSimpleLoopWithCounterTest),
    pub delete: unsafe fn(*mut LoopPeelingTestSimpleLoopWithCounterTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestSimpleLoopWithCounterTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestSimpleLoopWithCounterTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestSimpleLoopWithCounterTest),
    pub setup: unsafe fn(*mut LoopPeelingTestSimpleLoopWithCounterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_COUNTER_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTestSimpleLoopWithCounterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestSimpleLoopWithCounterTestVtable {
        destroy: LoopPeelingTestSimpleLoopWithCounterTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTestSimpleLoopWithCounterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopPeelingTestSimpleLoopWithCounterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut outer = LoopPeelingTest::new_while(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let mut inner = LoopPeelingTest::new_while(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        LoopPeelingTest::nest(this as *mut LoopPeelingTest, &raw mut inner, &raw mut outer);
        let c = LoopPeelingTest::new_counter(this as *mut LoopPeelingTest, &raw mut outer, 0, 1);
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            c.exit_marker,
            GraphTest::start(this as *mut GraphTest),
            outer.exit,
        );
        let peeled = LoopPeelingTest::peel_one(this as *mut LoopPeelingTest);
        let bro = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, outer.branch, peeled);
        let if_trueo = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, outer.if_true, peeled);
        let if_falseo = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, outer.if_false, peeled);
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
                                GraphTest::start(this as *mut GraphTest),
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
                >(&raw mut gtest_ar, t_4.live(), c"bro".as_ptr(), &raw const bro);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        213,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), bro);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_trueo".as_ptr(), &raw const if_trueo);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        214,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), bro);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_falseo".as_ptr(), &raw const if_falseo);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        215,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let bri = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.branch, peeled);
        let if_truei = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.if_true, peeled);
        let if_falsei = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.if_false, peeled);
        let exiti = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.exit, peeled);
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
                                LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.loop_, peeled),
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
                >(&raw mut gtest_ar, t_4.live(), c"bri".as_ptr(), &raw const bri);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        222,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), bri);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_truei".as_ptr(), &raw const if_truei);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        223,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), bri);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_falsei".as_ptr(), &raw const if_falsei);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        224,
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
                    is_loop(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), exiti);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), inner.exit);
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
                >(&raw mut gtest_ar, t_4.live(), c"outer.loop".as_ptr(), &raw const outer.loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        226,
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
                    is_int32_add(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), c.base);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), c.inc);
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
                >(
                    &raw mut gtest_ar, t_4.live(), c"peeled->map(c.add)".as_ptr(), &PeeledIteration::map(peeled, c.add)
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        227,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), outer.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), if_falseo);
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
                >(&raw mut gtest_ar, t_4.live(), c"outer.exit".as_ptr(), &raw const outer.exit);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        230,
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
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_9.p(), {
                    is_return(
                        t_8.p(),
                        {
                            is_phi(
                                t_5.p(),
                                {
                                    <Matcher<MachineRepresentation>>::construct_from_value(
                                        t.p(),
                                        MachineRepresentation::Tagged,
                                    );
                                    t.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), c.phi);
                                    t_2.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), c.base);
                                    t_3.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_4.p(), outer.exit);
                                    t_4.live()
                                },
                            );
                            t_5.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_6.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_6.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_7.p(), outer.exit);
                            t_7.live()
                        },
                    );
                    t_8.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_9.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        233,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_OUTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_nested_loop_with_counter_peel_outer_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_OUTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleNestedLoopWithCounter_peel_outer".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    198,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                198,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                198,
            ),
            UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest>>(TestFactoryImplVtable::<LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest>::new_loop_peeling_test_simple_nested_loop_with_counter_peel_outer_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_OUTER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest),
    pub delete: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest),
    pub setup:
        unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_OUTER_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTestVtable {
        destroy: LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut outer = LoopPeelingTest::new_while(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let mut inner = LoopPeelingTest::new_while(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        LoopPeelingTest::nest(this as *mut LoopPeelingTest, &raw mut inner, &raw mut outer);
        let c = LoopPeelingTest::new_counter(this as *mut LoopPeelingTest, &raw mut outer, 0, 1);
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            c.exit_marker,
            GraphTest::start(this as *mut GraphTest),
            outer.exit,
        );
        let loop_tree = LoopPeelingTest::get_loop_tree(this as *mut LoopPeelingTest);
        let loop_ = LoopTree::containing_loop(loop_tree, inner.loop_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LoopTreeLoop>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_,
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        248,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"loop->depth()".as_ptr(),
                &1,
                &LoopTreeLoop::depth(loop_),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        249,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let peeler = LoopPeeler::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            loop_tree,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
        );
        let peeled = LoopPeelingTest::peel(this as *mut LoopPeelingTest, peeler, loop_);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.loop_, peeled);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.branch, peeled);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.if_true, peeled);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.if_false, peeled);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.exit, peeled);
        let bri = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.branch, peeled);
        let if_truei = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.if_true, peeled);
        let if_falsei = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.if_false, peeled);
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
                                LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.loop_, peeled),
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
                >(&raw mut gtest_ar, t_4.live(), c"bri".as_ptr(), &raw const bri);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        265,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), bri);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_truei".as_ptr(), &raw const if_truei);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        266,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), bri);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_falsei".as_ptr(), &raw const if_falsei);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        267,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), inner.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), if_falsei);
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
                >(&raw mut gtest_ar, t_4.live(), c"inner.exit".as_ptr(), &raw const inner.exit);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        269,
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
                    is_loop(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), GraphTest::start(this as *mut GraphTest));
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), inner.exit);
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
                >(&raw mut gtest_ar, t_4.live(), c"outer.loop".as_ptr(), &raw const outer.loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        270,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, c.add, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_return(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), c.exit_marker);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_2.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), outer.exit);
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        273,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_INNER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_nested_loop_with_counter_peel_inner_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_INNER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleNestedLoopWithCounter_peel_inner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    237,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                237,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                237,
            ),
            UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest>>(TestFactoryImplVtable::<LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest>::new_loop_peeling_test_simple_nested_loop_with_counter_peel_inner_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_INNER_TEST_VTABLE.0.0.slots
                as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest),
    pub delete: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest),
    pub setup:
        unsafe fn(*mut LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_INNER_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTestVtable {
        destroy: LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleInnerCounterPeelInnerTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestSimpleInnerCounterPeelInnerTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let mut outer = LoopPeelingTest::new_while(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        let mut inner = LoopPeelingTest::new_while(this as *mut LoopPeelingTest, p0, std::ptr::null_mut::<Node>());
        LoopPeelingTest::nest(this as *mut LoopPeelingTest, &raw mut inner, &raw mut outer);
        let c = LoopPeelingTest::new_counter(this as *mut LoopPeelingTest, &raw mut inner, 0, 1);
        let phi = LoopPeelingTest::new_phi(
            this as *mut LoopPeelingTest,
            &raw mut outer,
            GraphTest::int32_constant(this as *mut GraphTest, 11),
            c.exit_marker,
        );
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            phi,
            GraphTest::start(this as *mut GraphTest),
            outer.exit,
        );
        let loop_tree = LoopPeelingTest::get_loop_tree(this as *mut LoopPeelingTest);
        let loop_ = LoopTree::containing_loop(loop_tree, inner.loop_);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            cmp_helper_ne_mutrtcvoid::<LoopTreeLoop>(
                &raw mut gtest_ar,
                c"nullptr".as_ptr(),
                c"loop".as_ptr(),
                &std::ptr::null_mut::<rt::c_void>(),
                &raw const loop_,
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        289,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            EqHelper::compare_u32(
                &raw mut gtest_ar,
                c"1u".as_ptr(),
                c"loop->depth()".as_ptr(),
                &1,
                &LoopTreeLoop::depth(loop_),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        290,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let peeler = LoopPeeler::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            loop_tree,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
        );
        let peeled = LoopPeelingTest::peel(this as *mut LoopPeelingTest, peeler, loop_);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.loop_, peeled);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.branch, peeled);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.if_true, peeled);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.if_false, peeled);
        LoopPeelingTest::expect_not_peeled(this as *mut LoopPeelingTest, outer.exit, peeled);
        let bri = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.branch, peeled);
        let if_truei = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.if_true, peeled);
        let if_falsei = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.if_false, peeled);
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
                                LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, inner.loop_, peeled),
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
                >(&raw mut gtest_ar, t_4.live(), c"bri".as_ptr(), &raw const bri);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        306,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), bri);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_truei".as_ptr(), &raw const if_truei);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        307,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), bri);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_falsei".as_ptr(), &raw const if_falsei);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        308,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), inner.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), if_falsei);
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
                >(&raw mut gtest_ar, t_4.live(), c"inner.exit".as_ptr(), &raw const inner.exit);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        310,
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
                    is_loop(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), GraphTest::start(this as *mut GraphTest));
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), inner.exit);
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
                >(&raw mut gtest_ar, t_4.live(), c"outer.loop".as_ptr(), &raw const outer.loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        311,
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
                    is_int32_add(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), c.base);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), c.inc);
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
                >(
                    &raw mut gtest_ar, t_4.live(), c"peeled->map(c.add)".as_ptr(), &PeeledIteration::map(peeled, c.add)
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        312,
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
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), c.phi);
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), c.base);
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), inner.exit);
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
                >(&raw mut gtest_ar, t_6.live(), c"c.exit_marker".as_ptr(), &raw const c.exit_marker);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        315,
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
                rt::temp!(t_2, Matcher<i32>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                    is_phi(
                        t_6.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            is_int32_constant(t_3.p(), {
                                <Matcher<i32>>::construct_from_value(t_2.p(), 11);
                                t_2.live()
                            });
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), c.exit_marker);
                            t_4.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_5.p(), outer.loop_);
                            t_5.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_7.live(), c"phi".as_ptr(), &raw const phi);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        318,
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
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_return(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), phi);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_2.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), outer.exit);
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        320,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_INNER_COUNTER_PEEL_INNER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_inner_counter_peel_inner_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_INNER_COUNTER_PEEL_INNER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestSimpleInnerCounterPeelInnerTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleInnerCounter_peel_inner".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    277,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                277,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                277,
            ),
            UniquePtrLoopPeelingTestSimpleInnerCounterPeelInnerTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestSimpleInnerCounterPeelInnerTest>>(TestFactoryImplVtable::<LoopPeelingTestSimpleInnerCounterPeelInnerTest>::new_loop_peeling_test_simple_inner_counter_peel_inner_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestSimpleInnerCounterPeelInnerTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_SIMPLE_INNER_COUNTER_PEEL_INNER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleInnerCounterPeelInnerTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestSimpleInnerCounterPeelInnerTest),
    pub delete: unsafe fn(*mut LoopPeelingTestSimpleInnerCounterPeelInnerTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestSimpleInnerCounterPeelInnerTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestSimpleInnerCounterPeelInnerTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestSimpleInnerCounterPeelInnerTest),
    pub setup: unsafe fn(*mut LoopPeelingTestSimpleInnerCounterPeelInnerTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_SIMPLE_INNER_COUNTER_PEEL_INNER_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTestSimpleInnerCounterPeelInnerTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestSimpleInnerCounterPeelInnerTestVtable {
        destroy: LoopPeelingTestSimpleInnerCounterPeelInnerTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTestSimpleInnerCounterPeelInnerTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopPeelingTestSimpleInnerCounterPeelInnerTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestTwoBackedgeLoopTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestTwoBackedgeLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 3, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b1 = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, loop_);
        let b2 = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, b1.if_true);
        Node::replace_input(loop_, 1, b2.if_true);
        Node::replace_input(loop_, 2, b2.if_false);
        let exit = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit(GraphTest::common(this as *mut GraphTest)),
            b1.if_false,
            loop_,
        );
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            p0,
            GraphTest::start(this as *mut GraphTest),
            exit,
        );
        let peeled = LoopPeelingTest::peel_one(this as *mut LoopPeelingTest);
        let b1b = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.branch, peeled);
        let b1t = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_true, peeled);
        let b1f = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_false, peeled);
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
                                GraphTest::start(this as *mut GraphTest),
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
                >(&raw mut gtest_ar, t_4.live(), c"b1b".as_ptr(), &raw const b1b);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        343,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b1b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar,
                    t_3.live(),
                    c"ExpectPeeled(b1.if_true, peeled)".as_ptr(),
                    &LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_true, peeled),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        344,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b1b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b1f".as_ptr(), &raw const b1f);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        345,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let b2b = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.branch, peeled);
        let b2t = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.if_true, peeled);
        let b2f = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.if_false, peeled);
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
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), b1t);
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
                >(&raw mut gtest_ar, t_4.live(), c"b2b".as_ptr(), &raw const b2b);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        351,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b2b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b2t".as_ptr(), &raw const b2t);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        352,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b2b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b2f".as_ptr(), &raw const b2f);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        353,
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
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                    is_loop_with_control2_matcher(
                        t_6.p(),
                        {
                            is_merge(
                                t_3.p(),
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t.p(), b2t);
                                    t.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), b2f);
                                    t_2.live()
                                },
                            );
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), b2.if_true);
                            t_4.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_5.p(), b2.if_false);
                            t_5.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_7.live(), c"loop".as_ptr(), &raw const loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        355,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), b1.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), b1f);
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
                >(&raw mut gtest_ar, t_4.live(), c"exit".as_ptr(), &raw const exit);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        356,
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
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_return(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_2.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), exit);
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        357,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_two_backedge_loop_test_test_info() {
    *LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestTwoBackedgeLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoBackedgeLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    324,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                324,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                324,
            ),
            UniquePtrLoopPeelingTestTwoBackedgeLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestTwoBackedgeLoopTest>>(TestFactoryImplVtable::<LoopPeelingTestTwoBackedgeLoopTest>::new_loop_peeling_test_two_backedge_loop_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestTwoBackedgeLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestTwoBackedgeLoopTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopTest),
    pub delete: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopTest),
    pub setup: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTestTwoBackedgeLoopTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestTwoBackedgeLoopTestVtable {
        destroy: LoopPeelingTestTwoBackedgeLoopTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTestTwoBackedgeLoopTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopPeelingTestTwoBackedgeLoopTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestTwoBackedgeLoopWithPhiTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestTwoBackedgeLoopWithPhiTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 3, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b1 = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, loop_);
        let b2 = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, b1.if_true);
        let phi = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 3),
            GraphTest::int32_constant(this as *mut GraphTest, 0),
            GraphTest::int32_constant(this as *mut GraphTest, 1),
            GraphTest::int32_constant(this as *mut GraphTest, 2),
            loop_,
        );
        Node::replace_input(loop_, 1, b2.if_true);
        Node::replace_input(loop_, 2, b2.if_false);
        let exit = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit(GraphTest::common(this as *mut GraphTest)),
            b1.if_false,
            loop_,
        );
        let exit_marker = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit_value(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Tagged,
            ),
            phi,
            exit,
        );
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            exit_marker,
            GraphTest::start(this as *mut GraphTest),
            exit,
        );
        let peeled = LoopPeelingTest::peel_one(this as *mut LoopPeelingTest);
        let b1b = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.branch, peeled);
        let b1t = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_true, peeled);
        let b1f = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_false, peeled);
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
                                GraphTest::start(this as *mut GraphTest),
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
                >(&raw mut gtest_ar, t_4.live(), c"b1b".as_ptr(), &raw const b1b);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        384,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b1b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar,
                    t_3.live(),
                    c"ExpectPeeled(b1.if_true, peeled)".as_ptr(),
                    &LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_true, peeled),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        385,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b1b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b1f".as_ptr(), &raw const b1f);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        386,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let b2b = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.branch, peeled);
        let b2t = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.if_true, peeled);
        let b2f = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.if_false, peeled);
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
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), b1t);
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
                >(&raw mut gtest_ar, t_4.live(), c"b2b".as_ptr(), &raw const b2b);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        392,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b2b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b2t".as_ptr(), &raw const b2t);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        393,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b2b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b2f".as_ptr(), &raw const b2f);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        394,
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
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                    is_loop_with_control2_matcher(
                        t_6.p(),
                        {
                            is_merge(
                                t_3.p(),
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t.p(), b2t);
                                    t.live()
                                },
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_2.p(), b2f);
                                    t_2.live()
                                },
                            );
                            t_3.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_4.p(), b2.if_true);
                            t_4.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_5.p(), b2.if_false);
                            t_5.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_7.live(), c"loop".as_ptr(), &raw const loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        396,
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
                rt::temp!(t_2, Matcher<MachineRepresentation>);
                rt::temp!(t_3, Matcher<i32>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<i32>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_11, Matcher<i32>);
                rt::temp!(t_12, Matcher<*mut Node>);
                rt::temp!(t_13, Matcher<i32>);
                rt::temp!(t_14, Matcher<*mut Node>);
                rt::temp!(t_15, Matcher<*mut Node>);
                rt::temp!(t_16, Matcher<*mut Node>);
                rt::temp!(t_17, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_17.p(), {
                    is_phi_with_merge_matcher(
                        t_16.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            is_phi(
                                t_10.p(),
                                {
                                    <Matcher<MachineRepresentation>>::construct_from_value(
                                        t_2.p(),
                                        MachineRepresentation::Tagged,
                                    );
                                    t_2.live()
                                },
                                {
                                    is_int32_constant(t_4.p(), {
                                        <Matcher<i32>>::construct_from_value(t_3.p(), 1);
                                        t_3.live()
                                    });
                                    t_4.live()
                                },
                                {
                                    is_int32_constant(t_6.p(), {
                                        <Matcher<i32>>::construct_from_value(t_5.p(), 2);
                                        t_5.live()
                                    });
                                    t_6.live()
                                },
                                {
                                    is_merge(
                                        t_9.p(),
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t_7.p(), b2t);
                                            t_7.live()
                                        },
                                        {
                                            <Matcher<*mut Node>>::construct_from_value(t_8.p(), b2f);
                                            t_8.live()
                                        },
                                    );
                                    t_9.live()
                                },
                            );
                            t_10.live()
                        },
                        {
                            is_int32_constant(t_12.p(), {
                                <Matcher<i32>>::construct_from_value(t_11.p(), 1);
                                t_11.live()
                            });
                            t_12.live()
                        },
                        {
                            is_int32_constant(t_14.p(), {
                                <Matcher<i32>>::construct_from_value(t_13.p(), 2);
                                t_13.live()
                            });
                            t_14.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_15.p(), loop_);
                            t_15.live()
                        },
                    );
                    t_16.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_17.live(), c"phi".as_ptr(), &raw const phi);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        402,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), b1.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), b1f);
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
                >(&raw mut gtest_ar, t_4.live(), c"exit".as_ptr(), &raw const exit);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        404,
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
                rt::temp!(t_3, Matcher<i32>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                    is_phi(
                        t_6.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), phi);
                            t_2.live()
                        },
                        {
                            is_int32_constant(t_4.p(), {
                                <Matcher<i32>>::construct_from_value(t_3.p(), 0);
                                t_3.live()
                            });
                            t_4.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_5.p(), exit);
                            t_5.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_7.live(), c"exit_marker".as_ptr(), &raw const exit_marker);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        406,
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
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_return(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), exit_marker);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_2.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), exit);
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        407,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_PHI_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_two_backedge_loop_with_phi_test_test_info() {
    *LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_PHI_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestTwoBackedgeLoopWithPhiTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoBackedgeLoopWithPhi".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    361,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                361,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                361,
            ),
            UniquePtrLoopPeelingTestTwoBackedgeLoopWithPhiTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestTwoBackedgeLoopWithPhiTest>>(TestFactoryImplVtable::<LoopPeelingTestTwoBackedgeLoopWithPhiTest>::new_loop_peeling_test_two_backedge_loop_with_phi_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestTwoBackedgeLoopWithPhiTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_PHI_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestTwoBackedgeLoopWithPhiTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithPhiTest),
    pub delete: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithPhiTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithPhiTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithPhiTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithPhiTest),
    pub setup: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithPhiTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_PHI_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTestTwoBackedgeLoopWithPhiTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestTwoBackedgeLoopWithPhiTestVtable {
        destroy: LoopPeelingTestTwoBackedgeLoopWithPhiTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTestTwoBackedgeLoopWithPhiTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopPeelingTestTwoBackedgeLoopWithPhiTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestTwoBackedgeLoopWithCounterTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestTwoBackedgeLoopWithCounterTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::new_node_node_node_operator_3(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 3, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b1 = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, loop_);
        let b2 = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, b1.if_true);
        let phi = TFGraph::new_node_node_node_node_16(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::phi(GraphTest::common(this as *mut GraphTest), MachineRepresentation::Tagged, 3),
            GraphTest::int32_constant(this as *mut GraphTest, 0),
            GraphTest::int32_constant(this as *mut GraphTest, 1),
            GraphTest::int32_constant(this as *mut GraphTest, 2),
            loop_,
        );
        Node::replace_input(
            phi,
            1,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                MachineOperatorBuilder::int32_add(LoopPeelingTest::machine(this as *mut LoopPeelingTest)),
                phi,
                GraphTest::int32_constant(this as *mut GraphTest, 1),
            ),
        );
        Node::replace_input(
            phi,
            2,
            TFGraph::new_node_node_operator_node(
                GraphTest::graph(this as *mut GraphTest),
                MachineOperatorBuilder::int32_add(LoopPeelingTest::machine(this as *mut LoopPeelingTest)),
                phi,
                GraphTest::int32_constant(this as *mut GraphTest, 2),
            ),
        );
        Node::replace_input(loop_, 1, b2.if_true);
        Node::replace_input(loop_, 2, b2.if_false);
        let exit = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit(GraphTest::common(this as *mut GraphTest)),
            b1.if_false,
            loop_,
        );
        let exit_marker = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit_value(
                GraphTest::common(this as *mut GraphTest),
                MachineRepresentation::Tagged,
            ),
            phi,
            exit,
        );
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            exit_marker,
            GraphTest::start(this as *mut GraphTest),
            exit,
        );
        let peeled = LoopPeelingTest::peel_one(this as *mut LoopPeelingTest);
        let b1b = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.branch, peeled);
        let b1t = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_true, peeled);
        let b1f = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_false, peeled);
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
                                GraphTest::start(this as *mut GraphTest),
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
                >(&raw mut gtest_ar, t_4.live(), c"b1b".as_ptr(), &raw const b1b);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        439,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b1b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(
                    &raw mut gtest_ar,
                    t_3.live(),
                    c"ExpectPeeled(b1.if_true, peeled)".as_ptr(),
                    &LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_true, peeled),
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        440,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b1b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b1f".as_ptr(), &raw const b1f);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        441,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let b2b = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.branch, peeled);
        let b2t = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.if_true, peeled);
        let b2f = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.if_false, peeled);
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
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), b1t);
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
                >(&raw mut gtest_ar, t_4.live(), c"b2b".as_ptr(), &raw const b2b);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        447,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b2b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b2t".as_ptr(), &raw const b2t);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        448,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b2b);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"b2f".as_ptr(), &raw const b2f);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        449,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let mut entry = Capture::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<*mut Node>);
                rt::temp!(t_2, Matcher<*mut Node>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, VariadicMatcher<Matcher<*mut Node>>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_10, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_10.p(), {
                    is_loop_with_control2_matcher(
                        t_9.p(),
                        {
                            VariadicMatcher::<Matcher<*mut Node>>::to_node_ptr_matcher(t_6.p(), {
                                all_of(
                                    t_5.p(),
                                    {
                                        capture_eq(t.p(), &raw mut entry);
                                        t.live()
                                    },
                                    {
                                        is_merge(
                                            t_4.p(),
                                            {
                                                <Matcher<*mut Node>>::construct_from_value(t_2.p(), b2t);
                                                t_2.live()
                                            },
                                            {
                                                <Matcher<*mut Node>>::construct_from_value(t_3.p(), b2f);
                                                t_3.live()
                                            },
                                        );
                                        t_4.live()
                                    },
                                );
                                t_5.live()
                            });
                            t_6.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_7.p(), b2.if_true);
                            t_7.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_8.p(), b2.if_false);
                            t_8.live()
                        },
                    );
                    t_9.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_10.live(), c"loop".as_ptr(), &raw const loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        453,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
        let eval = Node::input_at(phi, 0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::temp!(t, Matcher<MachineRepresentation>);
                rt::temp!(t_2, Matcher<i32>);
                rt::temp!(t_3, Matcher<*mut Node>);
                rt::temp!(t_4, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<i32>);
                rt::temp!(t_8, Matcher<*mut Node>);
                rt::temp!(t_9, Matcher<i32>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_11, Matcher<*mut Node>);
                rt::temp!(t_12, Matcher<*mut Node>);
                rt::temp!(t_13, Matcher<*mut Node>);
                rt::temp!(t_14, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_14.p(), {
                    is_phi(
                        t_13.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            is_int32_add(
                                t_6.p(),
                                {
                                    is_int32_constant(t_3.p(), {
                                        <Matcher<i32>>::construct_from_value(t_2.p(), 0);
                                        t_2.live()
                                    });
                                    t_3.live()
                                },
                                {
                                    is_int32_constant(t_5.p(), {
                                        <Matcher<i32>>::construct_from_value(t_4.p(), 1);
                                        t_4.live()
                                    });
                                    t_5.live()
                                },
                            );
                            t_6.live()
                        },
                        {
                            is_int32_add(
                                t_11.p(),
                                {
                                    is_int32_constant(t_8.p(), {
                                        <Matcher<i32>>::construct_from_value(t_7.p(), 0);
                                        t_7.live()
                                    });
                                    t_8.live()
                                },
                                {
                                    is_int32_constant(t_10.p(), {
                                        <Matcher<i32>>::construct_from_value(t_9.p(), 2);
                                        t_9.live()
                                    });
                                    t_10.live()
                                },
                            );
                            t_11.live()
                        },
                        {
                            capture_eq(t_12.p(), &raw mut entry);
                            t_12.live()
                        },
                    );
                    t_13.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_14.live(), c"eval".as_ptr(), &raw const eval);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        460,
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
                rt::temp!(t_4, Matcher<i32>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, Matcher<*mut Node>);
                rt::temp!(t_8, Matcher<i32>);
                rt::temp!(t_9, Matcher<*mut Node>);
                rt::temp!(t_10, Matcher<*mut Node>);
                rt::temp!(t_11, Matcher<*mut Node>);
                rt::temp!(t_12, Matcher<*mut Node>);
                rt::temp!(t_13, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_13.p(), {
                    is_phi_with_merge_matcher(
                        t_12.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), eval);
                            t_2.live()
                        },
                        {
                            is_int32_add(
                                t_6.p(),
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_3.p(), phi);
                                    t_3.live()
                                },
                                {
                                    is_int32_constant(t_5.p(), {
                                        <Matcher<i32>>::construct_from_value(t_4.p(), 1);
                                        t_4.live()
                                    });
                                    t_5.live()
                                },
                            );
                            t_6.live()
                        },
                        {
                            is_int32_add(
                                t_10.p(),
                                {
                                    <Matcher<*mut Node>>::construct_from_value(t_7.p(), phi);
                                    t_7.live()
                                },
                                {
                                    is_int32_constant(t_9.p(), {
                                        <Matcher<i32>>::construct_from_value(t_8.p(), 2);
                                        t_8.live()
                                    });
                                    t_9.live()
                                },
                            );
                            t_10.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_11.p(), loop_);
                            t_11.live()
                        },
                    );
                    t_12.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_13.live(), c"phi".as_ptr(), &raw const phi);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        464,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), b1.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), b1f);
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
                >(&raw mut gtest_ar, t_4.live(), c"exit".as_ptr(), &raw const exit);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        466,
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
                rt::temp!(t_3, Matcher<i32>);
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, Matcher<*mut Node>);
                rt::temp!(t_6, Matcher<*mut Node>);
                rt::temp!(t_7, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_7.p(), {
                    is_phi(
                        t_6.p(),
                        {
                            <Matcher<MachineRepresentation>>::construct_from_value(
                                t.p(),
                                MachineRepresentation::Tagged,
                            );
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), phi);
                            t_2.live()
                        },
                        {
                            is_int32_constant(t_4.p(), {
                                <Matcher<i32>>::construct_from_value(t_3.p(), 0);
                                t_3.live()
                            });
                            t_4.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_5.p(), exit);
                            t_5.live()
                        },
                    );
                    t_6.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_7.live(), c"exit_marker".as_ptr(), &raw const exit_marker);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        468,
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
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_return(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), exit_marker);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_2.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), exit);
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        469,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_COUNTER_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_two_backedge_loop_with_counter_test_test_info() {
    *LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_COUNTER_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestTwoBackedgeLoopWithCounterTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoBackedgeLoopWithCounter".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    411,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                411,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                411,
            ),
            UniquePtrLoopPeelingTestTwoBackedgeLoopWithCounterTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestTwoBackedgeLoopWithCounterTest>>(TestFactoryImplVtable::<LoopPeelingTestTwoBackedgeLoopWithCounterTest>::new_loop_peeling_test_two_backedge_loop_with_counter_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestTwoBackedgeLoopWithCounterTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_COUNTER_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestTwoBackedgeLoopWithCounterTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithCounterTest),
    pub delete: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithCounterTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithCounterTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithCounterTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithCounterTest),
    pub setup: unsafe fn(*mut LoopPeelingTestTwoBackedgeLoopWithCounterTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_COUNTER_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTestTwoBackedgeLoopWithCounterTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestTwoBackedgeLoopWithCounterTestVtable {
        destroy: LoopPeelingTestTwoBackedgeLoopWithCounterTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTestTwoBackedgeLoopWithCounterTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopPeelingTestTwoBackedgeLoopWithCounterTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestTwoExitLoopTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestTwoExitLoopTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b1 = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, loop_);
        let b2 = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, b1.if_true);
        Node::replace_input(loop_, 1, b2.if_true);
        let exit1 = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit(GraphTest::common(this as *mut GraphTest)),
            b1.if_false,
            loop_,
        );
        let exit2 = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_exit(GraphTest::common(this as *mut GraphTest)),
            b2.if_false,
            loop_,
        );
        let merge = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::merge(GraphTest::common(this as *mut GraphTest), 2),
            exit1,
            exit2,
        );
        let r = LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            p0,
            GraphTest::start(this as *mut GraphTest),
            merge,
        );
        let peeled = LoopPeelingTest::peel_one(this as *mut LoopPeelingTest);
        let b1p = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.branch, peeled);
        let if_true1p = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_true, peeled);
        let if_false1p = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b1.if_false, peeled);
        let b2p = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.branch, peeled);
        let if_true2p = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.if_true, peeled);
        let if_false2p = LoopPeelingTest::expect_peeled(this as *mut LoopPeelingTest, b2.if_false, peeled);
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
                                GraphTest::start(this as *mut GraphTest),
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
                >(&raw mut gtest_ar, t_4.live(), c"b1p".as_ptr(), &raw const b1p);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        496,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b1p);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_true1p".as_ptr(), &raw const if_true1p);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        497,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b1p);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_false1p".as_ptr(), &raw const if_false1p);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        498,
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
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), if_true1p);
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
                >(&raw mut gtest_ar, t_4.live(), c"b2p".as_ptr(), &raw const b2p);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        500,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b2p);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_true2p".as_ptr(), &raw const if_true2p);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        501,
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
                        <Matcher<*mut Node>>::construct_from_value(t.p(), b2p);
                        t.live()
                    });
                    t_2.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_3.live(), c"if_false2p".as_ptr(), &raw const if_false2p);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        502,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), b1.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), if_false1p);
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
                >(&raw mut gtest_ar, t_4.live(), c"exit1".as_ptr(), &raw const exit1);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        504,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), b2.if_false);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), if_false2p);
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
                >(&raw mut gtest_ar, t_4.live(), c"exit2".as_ptr(), &raw const exit2);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        505,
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
                    is_loop(
                        t_3.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), if_true2p);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), b2.if_true);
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
                >(&raw mut gtest_ar, t_4.live(), c"loop".as_ptr(), &raw const loop_);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        507,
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
                            <Matcher<*mut Node>>::construct_from_value(t.p(), exit1);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_2.p(), exit2);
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
                >(&raw mut gtest_ar, t_4.live(), c"merge".as_ptr(), &raw const merge);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        509,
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
                rt::temp!(t_4, Matcher<*mut Node>);
                rt::temp!(t_5, PredicateFormatterFromMatcher<Matcher<*mut Node>>);
                make_predicate_formatter_from_matcher::<Matcher<*mut Node>>(t_5.p(), {
                    is_return(
                        t_4.p(),
                        {
                            <Matcher<*mut Node>>::construct_from_value(t.p(), p0);
                            t.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(
                                t_2.p(),
                                GraphTest::start(this as *mut GraphTest),
                            );
                            t_2.live()
                        },
                        {
                            <Matcher<*mut Node>>::construct_from_value(t_3.p(), merge);
                            t_3.live()
                        },
                    );
                    t_4.live()
                });
                PredicateFormatterFromMatcher::<Matcher<*mut Node>>::call::<
                    *mut Node,
                    *mut Node,
                    0,
                    MatcherCastImplNodePtrMatcherNode,
                >(&raw mut gtest_ar, t_5.live(), c"r".as_ptr(), &raw const r);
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
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                        510,
                        AssertionResult::failure_message(&raw const gtest_ar),
                    );
                    AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    }
}

pub static LOOP_PEELING_TEST_TWO_EXIT_LOOP_TEST_TEST_INFO: rt::Late<*mut TestInfo> = rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_two_exit_loop_test_test_info() {
    *LOOP_PEELING_TEST_TWO_EXIT_LOOP_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestTwoExitLoopTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"TwoExitLoop".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    472,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                472,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                472,
            ),
            UniquePtrLoopPeelingTestTwoExitLoopTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestTwoExitLoopTest>>(
                    TestFactoryImplVtable::<LoopPeelingTestTwoExitLoopTest>::new_loop_peeling_test_two_exit_loop_test(),
                );
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestTwoExitLoopTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_TWO_EXIT_LOOP_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestTwoExitLoopTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestTwoExitLoopTest),
    pub delete: unsafe fn(*mut LoopPeelingTestTwoExitLoopTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestTwoExitLoopTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestTwoExitLoopTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestTwoExitLoopTest),
    pub setup: unsafe fn(*mut LoopPeelingTestTwoExitLoopTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_TWO_EXIT_LOOP_TEST_VTABLE: rt::Const<(rt::VTable<LoopPeelingTestTwoExitLoopTestVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: LoopPeelingTestTwoExitLoopTestVtable {
            destroy: LoopPeelingTestTwoExitLoopTest::destroy,
            delete: |p0| unsafe {
                LoopPeelingTestTwoExitLoopTest::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
            tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
            test_body: LoopPeelingTestTwoExitLoopTest::test_body,
            setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
        },
    },));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleLoopWithUnmarkedExitTest {
    pub base: LoopPeelingTest,
}

impl LoopPeelingTestSimpleLoopWithUnmarkedExitTest {
    pub unsafe fn test_body(this: *mut Self) {
        let p0 = GraphTest::parameter(this as *mut GraphTest, 0);
        let loop_ = TFGraph::new_node_node_operator_node(
            GraphTest::graph(this as *mut GraphTest),
            CommonOperatorBuilder::loop_(GraphTest::common(this as *mut GraphTest), 2, &FeedbackSource::new()),
            GraphTest::start(this as *mut GraphTest),
            GraphTest::start(this as *mut GraphTest),
        );
        let b = LoopPeelingTest::new_branch(this as *mut LoopPeelingTest, p0, loop_);
        Node::replace_input(loop_, 1, b.if_true);
        LoopPeelingTest::insert_return(
            this as *mut LoopPeelingTest,
            p0,
            GraphTest::start(this as *mut GraphTest),
            b.if_false,
        );
        let loop_tree = LoopPeelingTest::get_loop_tree(this as *mut LoopPeelingTest);
        let outer_loop = *ZoneVector::<*mut LoopTreeLoop>::index_const(LoopTree::outer_loops(loop_tree), 0);
        let mut peeler = LoopPeeler::new(
            GraphTest::graph(this as *mut GraphTest),
            GraphTest::common(this as *mut GraphTest),
            loop_tree,
            WithZoneMixin::<WithInternalIsolateMixinTestWithContext>::zone(
                this as *mut WithZoneMixin<WithInternalIsolateMixinTestWithContext>,
            ),
            GraphTest::source_positions(this as *mut GraphTest),
            GraphTest::node_origins(this as *mut GraphTest),
        );
        {
            rt::scoped!(
                AssertionResultExpectation,
                gtest_are_ = AssertionResultExpectation {
                    assertion_result: AssertionResult::from_bool(LoopPeeler::can_peel(&raw mut peeler, outer_loop)),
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
                            __data: c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            __size: 54,
                            _of: std::marker::PhantomData,
                        },
                        526,
                        <basic_string<i8>>::to_string_view({
                            get_bool_assertion_failure_message(
                                t_2.p(),
                                &raw const gtest_are_.assertion_result,
                                c"peeler.CanPeel(outer_loop)".as_ptr(),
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
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_UNMARKED_EXIT_TEST_TEST_INFO: rt::Late<*mut TestInfo> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_loop_with_unmarked_exit_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_UNMARKED_EXIT_TEST_TEST_INFO.start() = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_3, basic_string<i8>);
        rt::temp!(t_2, CodeLocation);
        rt::temp!(t_4, UniquePtrLoopPeelingTestSimpleLoopWithUnmarkedExitTest);
        <basic_string<i8>>::construct_with_s(t.p(), c"LoopPeelingTest".as_ptr(), rt::zeroed!(allocator<i8>));
        make_and_register_test_info(
            t.live(),
            c"SimpleLoopWithUnmarkedExit".as_ptr(),
            std::ptr::null::<i8>(),
            std::ptr::null::<i8>(),
            {
                CodeLocation::construct(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_3.p(),
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_3.live()
                    },
                    513,
                );
                t_2.live()
            },
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                513,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".as_ptr(),
                513,
            ),
            UniquePtrLoopPeelingTestSimpleLoopWithUnmarkedExitTest::release({
                *t_4.p() = make_unique::<TestFactoryImplVtable<LoopPeelingTestSimpleLoopWithUnmarkedExitTest>>(TestFactoryImplVtable::<LoopPeelingTestSimpleLoopWithUnmarkedExitTest>::new_loop_peeling_test_simple_loop_with_unmarked_exit_test());
                t_4.live()
            }) as *mut TestFactoryBase,
        )
    };
}

impl LoopPeelingTestSimpleLoopWithUnmarkedExitTest {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        LoopPeelingTest::construct(this as *mut LoopPeelingTest);
        *(this as *mut *const rt::Table) =
            &raw const LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_UNMARKED_EXIT_TEST_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { LoopPeelingTest::destroy(this as *mut LoopPeelingTest); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleLoopWithUnmarkedExitTestVtable {
    pub destroy: unsafe fn(*mut LoopPeelingTestSimpleLoopWithUnmarkedExitTest),
    pub delete: unsafe fn(*mut LoopPeelingTestSimpleLoopWithUnmarkedExitTest),
    pub set_up: unsafe fn(*mut LoopPeelingTestSimpleLoopWithUnmarkedExitTest),
    pub tear_down: unsafe fn(*mut LoopPeelingTestSimpleLoopWithUnmarkedExitTest),
    pub test_body: unsafe fn(*mut LoopPeelingTestSimpleLoopWithUnmarkedExitTest),
    pub setup: unsafe fn(*mut LoopPeelingTestSimpleLoopWithUnmarkedExitTest) -> *mut TestSetupShouldBeSpelledSetUp,
}

pub static LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_UNMARKED_EXIT_TEST_VTABLE: rt::Const<(
    rt::VTable<LoopPeelingTestSimpleLoopWithUnmarkedExitTestVtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: LoopPeelingTestSimpleLoopWithUnmarkedExitTestVtable {
        destroy: LoopPeelingTestSimpleLoopWithUnmarkedExitTest::destroy,
        delete: |p0| unsafe {
            LoopPeelingTestSimpleLoopWithUnmarkedExitTest::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        set_up: |p0| unsafe { Test::set_up(p0 as *mut Test) },
        tear_down: |p0| unsafe { Test::tear_down(p0 as *mut Test) },
        test_body: LoopPeelingTestSimpleLoopWithUnmarkedExitTest::test_body,
        setup: |p0| unsafe { Test::setup(p0 as *mut Test) },
    },
},));
