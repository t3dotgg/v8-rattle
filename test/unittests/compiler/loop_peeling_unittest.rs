// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/loop-peeling-unittest.cc

use std::ptr;
use crate::lib::memory::{
    UniquePtrLoopPeelingTestSimpleInnerCounterPeelInnerTest, UniquePtrLoopPeelingTestSimpleLoopTest,
    UniquePtrLoopPeelingTestSimpleLoopWithCounterTest, UniquePtrLoopPeelingTestSimpleLoopWithUnmarkedExitTest,
    UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest,
    UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest, UniquePtrLoopPeelingTestTwoBackedgeLoopTest,
    UniquePtrLoopPeelingTestTwoBackedgeLoopWithCounterTest, UniquePtrLoopPeelingTestTwoBackedgeLoopWithPhiTest,
    UniquePtrLoopPeelingTestTwoExitLoopTest, allocator, make_unique,
};
use crate::lib::ostream::shl_3;
use crate::lib::string::string;
use crate::src::codegen::machine_type::{MachineRepresentation, MachineType};
use crate::src::common::globals::BranchHint;
use crate::src::compiler::common_operator::BranchSemantics;
use crate::src::compiler::feedback_source::FeedbackSource;
use crate::src::compiler::loop_analysis::{LoopFinder, LoopTree, LoopTreeLoop};
use crate::src::compiler::loop_peeling::{LoopPeeler, PeeledIteration};
use crate::src::compiler::machine_operator::{AlignmentRequirements, MachineOperatorBuilder};
use crate::src::compiler::node::Node;
use crate::src::compiler::turbofan_graph_visualizer::AsRPO;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::utils::ostreams::StdoutStream;
use crate::src::zone::zone::Zone;
use crate::test_::unittests::compiler::graph_unittest::GraphTest;
use crate::test_::unittests::compiler::node_test_utils::{
    is_branch, is_if_false, is_if_true, is_int32_add, is_int32_constant, is_loop, is_loop_with_control2_matcher,
    is_merge, is_phi, is_phi_with_merge_matcher, is_return,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AllOfMatcherImpl, all_of, make_predicate_formatter_from_matcher,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::get_type_id_loop_peeling_test;
use crate::test_::unittests::test_utils::TestWithNativeContext;
use crate::testing::gmock_support::{Capture, capture_eq};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    PredicateFormatterFromMatcher, VariadicMatcherAllOfMatcherImpl, expect_that_4,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest::{
    AssertHelper, Test, TestInfo, TestSetupShouldBeSpelledSetUp, expect_eq_3, expect_eq_5, expect_false_2, expect_ne,
    expect_ne_2, expect_true,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::{
    CodeLocation, SuiteApiResolver, TestFactoryImpl,
};
use crate::third_party::googletest::src::googletest::src::gtest::make_and_register_test_info;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct While {
    pub loop_: Ptr<Node>,
    pub branch: Ptr<Node>,
    pub if_true: Ptr<Node>,
    pub if_false: Ptr<Node>,
    pub exit: Ptr<Node>,
}

/// A helper for building branches.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Branch {
    pub branch: Ptr<Node>,
    pub if_true: Ptr<Node>,
    pub if_false: Ptr<Node>,
}

/// A helper for building counters attached to loops.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Counter {
    pub base: Ptr<Node>,
    pub inc: Ptr<Node>,
    pub phi: Ptr<Node>,
    pub add: Ptr<Node>,
    pub exit_marker: Ptr<Node>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTest {
    pub base: GraphTest,
    pub machine: MachineOperatorBuilder,
}

rt::derives!(LoopPeelingTest, base: GraphTest);

impl LoopPeelingTest {
    #[inline]
    pub unsafe fn construct(&self) {
        GraphTest::construct(self, 1);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_PEELING_TEST_VTABLE));
        self.machine.construct(
            self.zone(),
            MachineType::PointerRepresentation(),
            MachineOperatorBuilder::NO_FLAGS,
            AlignmentRequirements::full_unaligned_access_support(),
        );
    }

    #[inline]
    pub unsafe fn destroy(&self) { GraphTest::destroy(self); }

    #[inline]
    pub unsafe fn machine(&self) -> Ptr<MachineOperatorBuilder> { self.machine.p() }

    #[inline]
    pub unsafe fn get_loop_tree(&self) -> Ptr<LoopTree> {
        if V8_FLAGS.trace_turbo_graph.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3::<_, Ptr<AsRPO>>(t, Ptr::to(&mut AsRPO::new(self.graph())));
        }
        rt::object!(zone = Zone::construct(TestWithNativeContext::isolate(self).allocator(), c"GetLoopTree".p()));
        LoopFinder::build_loop_tree(self.graph(), self.tick_counter(), zone)
    }

    #[inline]
    pub unsafe fn peel_one(&self) -> Ptr<PeeledIteration> {
        let loop_tree = self.get_loop_tree();
        let loop_ = *loop_tree.outer_loops().index(0);
        let peeler = LoopPeeler::new(
            self.graph(),
            self.common(),
            loop_tree,
            self.zone(),
            self.source_positions(),
            self.node_origins(),
        );
        expect_true!(
            peeler.can_peel(loop_),
            c"../../test/unittests/compiler/loop-peeling-unittest.cc",
            c"peeler.CanPeel(loop)",
            75
        );
        self.peel(peeler, loop_)
    }

    #[inline]
    pub unsafe fn peel(&self, peeler: LoopPeeler, loop_: Ptr<LoopTreeLoop>) -> Ptr<PeeledIteration> {
        expect_true!(
            peeler.can_peel(loop_),
            c"../../test/unittests/compiler/loop-peeling-unittest.cc",
            c"peeler.CanPeel(loop)",
            80
        );
        let peeled = peeler.peel(loop_);
        if V8_FLAGS.trace_turbo_graph.to_value() {
            rt::object!(t = StdoutStream::construct());
            shl_3::<_, Ptr<AsRPO>>(t, Ptr::to(&mut AsRPO::new(self.graph())));
        }
        peeled
    }

    #[inline]
    pub unsafe fn insert_return(&self, val: Ptr<Node>, effect: Ptr<Node>, control: Ptr<Node>) -> Ptr<Node> {
        let zero = self.graph().new_node_2(self.common().int32_constant(0));
        let r = self.graph().new_node_with_4_nodes(self.common().return_(1), zero, val, effect, control);
        self.graph().set_end(r);
        r
    }

    #[inline]
    pub unsafe fn expect_peeled(&self, node: Ptr<Node>, iter: Ptr<PeeledIteration>) -> Ptr<Node> {
        let p = iter.map(node);
        expect_ne!(node.p(), p.p(), Node, c"node", c"p", c"../../test/unittests/compiler/loop-peeling-unittest.cc", 97);
        p
    }

    #[inline]
    pub unsafe fn expect_not_peeled(&self, node: Ptr<Node>, iter: Ptr<PeeledIteration>) {
        expect_eq_5!(
            node.p(),
            Ptr::to(&mut iter.map(node)),
            c"node",
            c"iter->map(node)",
            c"../../test/unittests/compiler/loop-peeling-unittest.cc",
            102
        );
    }

    #[inline]
    pub unsafe fn new_while(&self, cond: Ptr<Node>, mut control: Ptr<Node>) -> While {
        if control.is_null() {
            control = self.start();
        }
        let mut w = rt::room!(While);
        w.loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            control,
            control,
        );
        w.branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            cond,
            w.loop_,
        );
        w.if_true = self.graph().new_node_with_node(self.common().if_true(), w.branch);
        w.if_false = self.graph().new_node_with_node(self.common().if_false(), w.branch);
        w.exit = self.graph().new_node_with_2_nodes(self.common().loop_exit(), w.if_false, w.loop_);
        w.loop_.replace_input(1, w.if_true);
        w
    }

    #[inline]
    pub unsafe fn nest(&self, a: Ptr<While>, b: Ptr<While>) {
        b.loop_.replace_input(1, a.exit);
        a.loop_.replace_input(0, b.if_true);
    }

    #[inline]
    pub unsafe fn new_phi(&self, w: Ptr<While>, a: Ptr<Node>, b: Ptr<Node>) -> Ptr<Node> {
        self.graph().new_node_with_3_nodes(self.common().phi(MachineRepresentation::Tagged, 2), a, b, w.loop_)
    }

    #[inline]
    pub unsafe fn new_branch(&self, cond: Ptr<Node>, mut control: Ptr<Node>) -> Branch {
        let mut b = rt::room!(Branch);
        if control.is_null() {
            control = self.start();
        }
        b.branch = self.graph().new_node_with_2_nodes(
            self.common().branch(BranchHint::None, BranchSemantics::Unspecified),
            cond,
            control,
        );
        b.if_true = self.graph().new_node_with_node(self.common().if_true(), b.branch);
        b.if_false = self.graph().new_node_with_node(self.common().if_false(), b.branch);
        b
    }

    #[inline]
    pub unsafe fn new_counter(&self, w: Ptr<While>, b: i32, k: i32) -> Counter {
        let mut c = rt::room!(Counter);
        c.base = self.int32_constant(b);
        c.inc = self.int32_constant(k);
        c.phi = self.graph().new_node_with_3_nodes(
            self.common().phi(MachineRepresentation::Tagged, 2),
            c.base,
            c.base,
            w.loop_,
        );
        c.add = self.graph().new_node_with_2_nodes(self.machine().int32_add(), c.phi, c.inc);
        c.phi.replace_input(1, c.add);
        c.exit_marker = self.graph().new_node_with_2_nodes(
            self.common().loop_exit_value(MachineRepresentation::Tagged),
            c.phi,
            w.exit,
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
    type_info: ptr::null(),
    slots: LoopPeelingTestVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        set_up: |p0| unsafe { Ptr::new(p0 as *mut Test).set_up() },
        tear_down: |p0| unsafe { Ptr::new(p0 as *mut Test).tear_down() },
        test_body: |p0| rt::pure_virtual(),
        setup: |p0| unsafe {
            let p_ = Ptr::new(p0 as *mut Test).setup();
            p_.raw()
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LoopPeelingTestSimpleLoopTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestSimpleLoopTest, base: LoopPeelingTest);

impl LoopPeelingTestSimpleLoopTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let w = self.new_while(p0, Ptr::null());
        let r = self.insert_return(p0, self.start(), w.exit);
        let peeled = self.peel_one();
        let br1 = self.expect_peeled(w.branch, peeled);
        let if_true1 = self.expect_peeled(w.if_true, peeled);
        let if_false1 = self.expect_peeled(w.if_false, peeled);
        expect_that_4!(self, br1.p(), p0, c"br1", 163);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(br1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_true1".p(), if_true1.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        164,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(br1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_false1".p(), if_false1.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        165,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(if_true1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(w.if_true));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_loop(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"w.loop".p(), w.loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        167,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(w.if_false));
            rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(if_false1));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_merge(t_3, t_4));
            rt::object!(Matcher<Ptr<Node>>, t_6 = is_return(t, t_2, t_5));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_7 = make_predicate_formatter_from_matcher(t_6)
            );
            t_7.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    168,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_test_info() {
    *TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"SimpleLoop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    152,
                ))
                .0,
            ),
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                152,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                152,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestSimpleLoopTest>(
                    TestFactoryImpl::<LoopPeelingTestSimpleLoopTest>::new_loop_peeling_test_simple_loop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopPeelingTestSimpleLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_PEELING_TEST_SIMPLE_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoopPeelingTestSimpleLoopTestVtable {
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
pub struct LoopPeelingTestSimpleLoopWithCounterTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestSimpleLoopWithCounterTest, base: LoopPeelingTest);

impl LoopPeelingTestSimpleLoopWithCounterTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let mut w = self.new_while(p0, Ptr::null());
        let c = self.new_counter(w.p(), 0, 1);
        let r = self.insert_return(c.exit_marker, self.start(), w.exit);
        let peeled = self.peel_one();
        let br1 = self.expect_peeled(w.branch, peeled);
        let if_true1 = self.expect_peeled(w.if_true, peeled);
        let if_false1 = self.expect_peeled(w.if_false, peeled);
        expect_that_4!(self, br1.p(), p0, c"br1", 184);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(br1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_true1".p(), if_true1.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        185,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(br1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_false1".p(), if_false1.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        186,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(if_true1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(w.if_true));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_loop(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"w.loop".p(), w.loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        187,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(c.base));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(c.inc));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_add(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"peeled->map(c.add)".p(), Ptr::to(&mut peeled.map(c.add)));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        189,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(w.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(if_false1));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"w.exit".p(), w.exit.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        191,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<MachineRepresentation>,
                t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(c.phi));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(c.base));
            rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(w.exit));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_phi(t, t_2, t_3, t_4));
            rt::object!(Matcher<Ptr<Node>>, t_6 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_7 = <Matcher<Ptr<Node>>>::construct_from_value(w.exit));
            rt::object!(Matcher<Ptr<Node>>, t_8 = is_return(t_5, t_6, t_7));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_9 = make_predicate_formatter_from_matcher(t_8)
            );
            t_9.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    194,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_COUNTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_loop_with_counter_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_COUNTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleLoopWithCounter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 172)).0), get_type_id_loop_peeling_test(), SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 172), SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 172), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestSimpleLoopWithCounterTest>(TestFactoryImpl::<LoopPeelingTestSimpleLoopWithCounterTest>::new_loop_peeling_test_simple_loop_with_counter_test())).0).release().cast())
    };
}

impl LoopPeelingTestSimpleLoopWithCounterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_COUNTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoopPeelingTestSimpleLoopWithCounterTestVtable {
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
pub struct LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest, base: LoopPeelingTest);

impl LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let mut outer = self.new_while(p0, Ptr::null());
        let mut inner = self.new_while(p0, Ptr::null());
        self.nest(inner.p(), outer.p());
        let c = self.new_counter(outer.p(), 0, 1);
        let r = self.insert_return(c.exit_marker, self.start(), outer.exit);
        let peeled = self.peel_one();
        let bro = self.expect_peeled(outer.branch, peeled);
        let if_trueo = self.expect_peeled(outer.if_true, peeled);
        let if_falseo = self.expect_peeled(outer.if_false, peeled);
        expect_that_4!(self, bro.p(), p0, c"bro", 213);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(bro));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_trueo".p(), if_trueo.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        214,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(bro));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_falseo".p(), if_falseo.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        215,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let bri = self.expect_peeled(inner.branch, peeled);
        let if_truei = self.expect_peeled(inner.if_true, peeled);
        let if_falsei = self.expect_peeled(inner.if_false, peeled);
        let exiti = self.expect_peeled(inner.exit, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(
                    Matcher<Ptr<Node>>,
                    t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.expect_peeled(inner.loop_, peeled))
                );
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"bri".p(), bri.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        222,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(bri));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_truei".p(), if_truei.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        223,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(bri));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_falsei".p(), if_falsei.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        224,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(exiti));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(inner.exit));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_loop(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"outer.loop".p(), outer.loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        226,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(c.base));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(c.inc));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_add(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"peeled->map(c.add)".p(), Ptr::to(&mut peeled.map(c.add)));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        227,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(outer.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(if_falseo));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"outer.exit".p(), outer.exit.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        230,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(
                Matcher<MachineRepresentation>,
                t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
            );
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(c.phi));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(c.base));
            rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(outer.exit));
            rt::object!(Matcher<Ptr<Node>>, t_5 = is_phi(t, t_2, t_3, t_4));
            rt::object!(Matcher<Ptr<Node>>, t_6 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_7 = <Matcher<Ptr<Node>>>::construct_from_value(outer.exit));
            rt::object!(Matcher<Ptr<Node>>, t_8 = is_return(t_5, t_6, t_7));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_9 = make_predicate_formatter_from_matcher(t_8)
            );
            t_9.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    233,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_OUTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_nested_loop_with_counter_peel_outer_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_OUTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleNestedLoopWithCounter_peel_outer".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 198)).0), get_type_id_loop_peeling_test(), SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 198), SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 198), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest>(TestFactoryImpl::<LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest>::new_loop_peeling_test_simple_nested_loop_with_counter_peel_outer_test())).0).release().cast())
    };
}

impl LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_OUTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoopPeelingTestSimpleNestedLoopWithCounterPeelOuterTestVtable {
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
pub struct LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest, base: LoopPeelingTest);

impl LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let mut outer = self.new_while(p0, Ptr::null());
        let mut inner = self.new_while(p0, Ptr::null());
        self.nest(inner.p(), outer.p());
        let c = self.new_counter(outer.p(), 0, 1);
        let r = self.insert_return(c.exit_marker, self.start(), outer.exit);
        let loop_tree = self.get_loop_tree();
        let loop_ = loop_tree.containing_loop(inner.loop_);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            loop_.p(),
            LoopTreeLoop,
            c"loop",
            c"../../test/unittests/compiler/loop-peeling-unittest.cc",
            248
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut loop_.depth()),
            c"1u",
            c"loop->depth()",
            c"../../test/unittests/compiler/loop-peeling-unittest.cc",
            249
        );
        let peeler = LoopPeeler::new(
            self.graph(),
            self.common(),
            loop_tree,
            self.zone(),
            self.source_positions(),
            self.node_origins(),
        );
        let peeled = self.peel(peeler, loop_);
        self.expect_not_peeled(outer.loop_, peeled);
        self.expect_not_peeled(outer.branch, peeled);
        self.expect_not_peeled(outer.if_true, peeled);
        self.expect_not_peeled(outer.if_false, peeled);
        self.expect_not_peeled(outer.exit, peeled);
        let bri = self.expect_peeled(inner.branch, peeled);
        let if_truei = self.expect_peeled(inner.if_true, peeled);
        let if_falsei = self.expect_peeled(inner.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(
                    Matcher<Ptr<Node>>,
                    t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.expect_peeled(inner.loop_, peeled))
                );
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"bri".p(), bri.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        265,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(bri));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_truei".p(), if_truei.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        266,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(bri));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_falsei".p(), if_falsei.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        267,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(inner.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(if_falsei));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"inner.exit".p(), inner.exit.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        269,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(inner.exit));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_loop(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"outer.loop".p(), outer.loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        270,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        self.expect_not_peeled(c.add, peeled);
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(c.exit_marker));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(outer.exit));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_return(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    273,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_INNER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_nested_loop_with_counter_peel_inner_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_INNER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleNestedLoopWithCounter_peel_inner".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 237)).0), get_type_id_loop_peeling_test(), SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 237), SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 237), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest>(TestFactoryImpl::<LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest>::new_loop_peeling_test_simple_nested_loop_with_counter_peel_inner_test())).0).release().cast())
    };
}

impl LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_PEELING_TEST_SIMPLE_NESTED_LOOP_WITH_COUNTER_PEEL_INNER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoopPeelingTestSimpleNestedLoopWithCounterPeelInnerTestVtable {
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
pub struct LoopPeelingTestSimpleInnerCounterPeelInnerTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestSimpleInnerCounterPeelInnerTest, base: LoopPeelingTest);

impl LoopPeelingTestSimpleInnerCounterPeelInnerTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let mut outer = self.new_while(p0, Ptr::null());
        let mut inner = self.new_while(p0, Ptr::null());
        self.nest(inner.p(), outer.p());
        let c = self.new_counter(inner.p(), 0, 1);
        let phi = self.new_phi(outer.p(), self.int32_constant(11), c.exit_marker);
        let r = self.insert_return(phi, self.start(), outer.exit);
        let loop_tree = self.get_loop_tree();
        let loop_ = loop_tree.containing_loop(inner.loop_);
        expect_ne_2!(
            Ptr::to(&mut Ptr::null()),
            loop_.p(),
            LoopTreeLoop,
            c"loop",
            c"../../test/unittests/compiler/loop-peeling-unittest.cc",
            289
        );
        expect_eq_3!(
            Ptr::to(&mut 1),
            Ptr::to(&mut loop_.depth()),
            c"1u",
            c"loop->depth()",
            c"../../test/unittests/compiler/loop-peeling-unittest.cc",
            290
        );
        let peeler = LoopPeeler::new(
            self.graph(),
            self.common(),
            loop_tree,
            self.zone(),
            self.source_positions(),
            self.node_origins(),
        );
        let peeled = self.peel(peeler, loop_);
        self.expect_not_peeled(outer.loop_, peeled);
        self.expect_not_peeled(outer.branch, peeled);
        self.expect_not_peeled(outer.if_true, peeled);
        self.expect_not_peeled(outer.if_false, peeled);
        self.expect_not_peeled(outer.exit, peeled);
        let bri = self.expect_peeled(inner.branch, peeled);
        let if_truei = self.expect_peeled(inner.if_true, peeled);
        let if_falsei = self.expect_peeled(inner.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(
                    Matcher<Ptr<Node>>,
                    t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.expect_peeled(inner.loop_, peeled))
                );
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"bri".p(), bri.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        306,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(bri));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_truei".p(), if_truei.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        307,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(bri));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_falsei".p(), if_falsei.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        308,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(inner.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(if_falsei));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"inner.exit".p(), inner.exit.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        310,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(inner.exit));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_loop(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"outer.loop".p(), outer.loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        311,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(c.base));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(c.inc));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_add(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"peeled->map(c.add)".p(), Ptr::to(&mut peeled.map(c.add)));
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        312,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(c.phi));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(c.base));
                rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(inner.exit));
                rt::object!(Matcher<Ptr<Node>>, t_5 = is_phi(t, t_2, t_3, t_4));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_6 = make_predicate_formatter_from_matcher(t_5)
                );
                t_6.call(gtest_ar.p(), c"c.exit_marker".p(), c.exit_marker.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        315,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<i32>, t_2 = <Matcher<i32>>::construct_from_value(11));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_constant(t_2));
                rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(c.exit_marker));
                rt::object!(Matcher<Ptr<Node>>, t_5 = <Matcher<Ptr<Node>>>::construct_from_value(outer.loop_));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_phi(t, t_3, t_4, t_5));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_7 = make_predicate_formatter_from_matcher(t_6)
                );
                t_7.call(gtest_ar.p(), c"phi".p(), phi.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        318,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(phi));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(outer.exit));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_return(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    320,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_INNER_COUNTER_PEEL_INNER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_inner_counter_peel_inner_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_INNER_COUNTER_PEEL_INNER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleInnerCounter_peel_inner".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 277)).0), get_type_id_loop_peeling_test(), SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 277), SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 277), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestSimpleInnerCounterPeelInnerTest>(TestFactoryImpl::<LoopPeelingTestSimpleInnerCounterPeelInnerTest>::new_loop_peeling_test_simple_inner_counter_peel_inner_test())).0).release().cast())
    };
}

impl LoopPeelingTestSimpleInnerCounterPeelInnerTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_PEELING_TEST_SIMPLE_INNER_COUNTER_PEEL_INNER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoopPeelingTestSimpleInnerCounterPeelInnerTestVtable {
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
pub struct LoopPeelingTestTwoBackedgeLoopTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestTwoBackedgeLoopTest, base: LoopPeelingTest);

impl LoopPeelingTestTwoBackedgeLoopTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let loop_ = self.graph().new_node_with_3_nodes(
            self.common().loop_(3, Ptr::to(&mut FeedbackSource::new())),
            self.start(),
            self.start(),
            self.start(),
        );
        let b1 = self.new_branch(p0, loop_);
        let b2 = self.new_branch(p0, b1.if_true);
        loop_.replace_input(1, b2.if_true);
        loop_.replace_input(2, b2.if_false);
        let exit = self.graph().new_node_with_2_nodes(self.common().loop_exit(), b1.if_false, loop_);
        let r = self.insert_return(p0, self.start(), exit);
        let peeled = self.peel_one();
        let b1b = self.expect_peeled(b1.branch, peeled);
        let b1t = self.expect_peeled(b1.if_true, peeled);
        let b1f = self.expect_peeled(b1.if_false, peeled);
        expect_that_4!(self, b1b.p(), p0, c"b1b", 343);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(
                    gtest_ar.p(),
                    c"ExpectPeeled(b1.if_true, peeled)".p(),
                    Ptr::to(&mut self.expect_peeled(b1.if_true, peeled)),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        344,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b1f".p(), b1f.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        345,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let b2b = self.expect_peeled(b2.branch, peeled);
        let b2t = self.expect_peeled(b2.if_true, peeled);
        let b2f = self.expect_peeled(b2.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b1t));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"b2b".p(), b2b.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        351,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b2t".p(), b2t.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        352,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b2f".p(), b2f.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        353,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2t));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b2f));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(b2.if_true));
                rt::object!(Matcher<Ptr<Node>>, t_5 = <Matcher<Ptr<Node>>>::construct_from_value(b2.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_loop_with_control2_matcher(t_3, t_4, t_5));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_7 = make_predicate_formatter_from_matcher(t_6)
                );
                t_7.call(gtest_ar.p(), c"loop".p(), loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        355,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b1f));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"exit".p(), exit.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        356,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(exit));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_return(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    357,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_two_backedge_loop_test_test_info() {
    *LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TwoBackedgeLoop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    324,
                ))
                .0,
            ),
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                324,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                324,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestTwoBackedgeLoopTest>(
                    TestFactoryImpl::<LoopPeelingTestTwoBackedgeLoopTest>::new_loop_peeling_test_two_backedge_loop_test(
                    ),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopPeelingTestTwoBackedgeLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoopPeelingTestTwoBackedgeLoopTestVtable {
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
pub struct LoopPeelingTestTwoBackedgeLoopWithPhiTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestTwoBackedgeLoopWithPhiTest, base: LoopPeelingTest);

impl LoopPeelingTestTwoBackedgeLoopWithPhiTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let loop_ = self.graph().new_node_with_3_nodes(
            self.common().loop_(3, Ptr::to(&mut FeedbackSource::new())),
            self.start(),
            self.start(),
            self.start(),
        );
        let b1 = self.new_branch(p0, loop_);
        let b2 = self.new_branch(p0, b1.if_true);
        let phi = self.graph().new_node_with_4_nodes(
            self.common().phi(MachineRepresentation::Tagged, 3),
            self.int32_constant(0),
            self.int32_constant(1),
            self.int32_constant(2),
            loop_,
        );
        loop_.replace_input(1, b2.if_true);
        loop_.replace_input(2, b2.if_false);
        let exit = self.graph().new_node_with_2_nodes(self.common().loop_exit(), b1.if_false, loop_);
        let exit_marker =
            self.graph().new_node_with_2_nodes(self.common().loop_exit_value(MachineRepresentation::Tagged), phi, exit);
        let r = self.insert_return(exit_marker, self.start(), exit);
        let peeled = self.peel_one();
        let b1b = self.expect_peeled(b1.branch, peeled);
        let b1t = self.expect_peeled(b1.if_true, peeled);
        let b1f = self.expect_peeled(b1.if_false, peeled);
        expect_that_4!(self, b1b.p(), p0, c"b1b", 384);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(
                    gtest_ar.p(),
                    c"ExpectPeeled(b1.if_true, peeled)".p(),
                    Ptr::to(&mut self.expect_peeled(b1.if_true, peeled)),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        385,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b1f".p(), b1f.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        386,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let b2b = self.expect_peeled(b2.branch, peeled);
        let b2t = self.expect_peeled(b2.if_true, peeled);
        let b2f = self.expect_peeled(b2.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b1t));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"b2b".p(), b2b.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        392,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b2t".p(), b2t.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        393,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b2f".p(), b2f.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        394,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2t));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b2f));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(Matcher<Ptr<Node>>, t_4 = <Matcher<Ptr<Node>>>::construct_from_value(b2.if_true));
                rt::object!(Matcher<Ptr<Node>>, t_5 = <Matcher<Ptr<Node>>>::construct_from_value(b2.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_loop_with_control2_matcher(t_3, t_4, t_5));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_7 = make_predicate_formatter_from_matcher(t_6)
                );
                t_7.call(gtest_ar.p(), c"loop".p(), loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        396,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t_2 = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<i32>, t_3 = <Matcher<i32>>::construct_from_value(1));
                rt::object!(Matcher<Ptr<Node>>, t_4 = is_int32_constant(t_3));
                rt::object!(Matcher<i32>, t_5 = <Matcher<i32>>::construct_from_value(2));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_int32_constant(t_5));
                rt::object!(Matcher<Ptr<Node>>, t_7 = <Matcher<Ptr<Node>>>::construct_from_value(b2t));
                rt::object!(Matcher<Ptr<Node>>, t_8 = <Matcher<Ptr<Node>>>::construct_from_value(b2f));
                rt::object!(Matcher<Ptr<Node>>, t_9 = is_merge(t_7, t_8));
                rt::object!(Matcher<Ptr<Node>>, t_10 = is_phi(t_2, t_4, t_6, t_9));
                rt::object!(Matcher<i32>, t_11 = <Matcher<i32>>::construct_from_value(1));
                rt::object!(Matcher<Ptr<Node>>, t_12 = is_int32_constant(t_11));
                rt::object!(Matcher<i32>, t_13 = <Matcher<i32>>::construct_from_value(2));
                rt::object!(Matcher<Ptr<Node>>, t_14 = is_int32_constant(t_13));
                rt::object!(Matcher<Ptr<Node>>, t_15 = <Matcher<Ptr<Node>>>::construct_from_value(loop_));
                rt::object!(Matcher<Ptr<Node>>, t_16 = is_phi_with_merge_matcher(t, t_10, t_12, t_14, t_15));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_17 = make_predicate_formatter_from_matcher(t_16)
                );
                t_17.call(gtest_ar.p(), c"phi".p(), phi.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        402,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b1f));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"exit".p(), exit.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        404,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(phi));
                rt::object!(Matcher<i32>, t_3 = <Matcher<i32>>::construct_from_value(0));
                rt::object!(Matcher<Ptr<Node>>, t_4 = is_int32_constant(t_3));
                rt::object!(Matcher<Ptr<Node>>, t_5 = <Matcher<Ptr<Node>>>::construct_from_value(exit));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_phi(t, t_2, t_4, t_5));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_7 = make_predicate_formatter_from_matcher(t_6)
                );
                t_7.call(gtest_ar.p(), c"exit_marker".p(), exit_marker.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        406,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(exit_marker));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(exit));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_return(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    407,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_PHI_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_two_backedge_loop_with_phi_test_test_info() {
    *LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_PHI_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoBackedgeLoopWithPhi".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 361)).0), get_type_id_loop_peeling_test(), SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 361), SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 361), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestTwoBackedgeLoopWithPhiTest>(TestFactoryImpl::<LoopPeelingTestTwoBackedgeLoopWithPhiTest>::new_loop_peeling_test_two_backedge_loop_with_phi_test())).0).release().cast())
    };
}

impl LoopPeelingTestTwoBackedgeLoopWithPhiTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_PHI_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoopPeelingTestTwoBackedgeLoopWithPhiTestVtable {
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
pub struct LoopPeelingTestTwoBackedgeLoopWithCounterTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestTwoBackedgeLoopWithCounterTest, base: LoopPeelingTest);

impl LoopPeelingTestTwoBackedgeLoopWithCounterTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let loop_ = self.graph().new_node_with_3_nodes(
            self.common().loop_(3, Ptr::to(&mut FeedbackSource::new())),
            self.start(),
            self.start(),
            self.start(),
        );
        let b1 = self.new_branch(p0, loop_);
        let b2 = self.new_branch(p0, b1.if_true);
        let phi = self.graph().new_node_with_4_nodes(
            self.common().phi(MachineRepresentation::Tagged, 3),
            self.int32_constant(0),
            self.int32_constant(1),
            self.int32_constant(2),
            loop_,
        );
        phi.replace_input(
            1,
            self.graph().new_node_with_2_nodes(self.machine().int32_add(), phi, self.int32_constant(1)),
        );
        phi.replace_input(
            2,
            self.graph().new_node_with_2_nodes(self.machine().int32_add(), phi, self.int32_constant(2)),
        );
        loop_.replace_input(1, b2.if_true);
        loop_.replace_input(2, b2.if_false);
        let exit = self.graph().new_node_with_2_nodes(self.common().loop_exit(), b1.if_false, loop_);
        let exit_marker =
            self.graph().new_node_with_2_nodes(self.common().loop_exit_value(MachineRepresentation::Tagged), phi, exit);
        let r = self.insert_return(exit_marker, self.start(), exit);
        let peeled = self.peel_one();
        let b1b = self.expect_peeled(b1.branch, peeled);
        let b1t = self.expect_peeled(b1.if_true, peeled);
        let b1f = self.expect_peeled(b1.if_false, peeled);
        expect_that_4!(self, b1b.p(), p0, c"b1b", 439);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(
                    gtest_ar.p(),
                    c"ExpectPeeled(b1.if_true, peeled)".p(),
                    Ptr::to(&mut self.expect_peeled(b1.if_true, peeled)),
                );
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        440,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b1f".p(), b1f.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        441,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let b2b = self.expect_peeled(b2.branch, peeled);
        let b2t = self.expect_peeled(b2.if_true, peeled);
        let b2f = self.expect_peeled(b2.if_false, peeled);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b1t));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"b2b".p(), b2b.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        447,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b2t".p(), b2t.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        448,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2b));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"b2f".p(), b2f.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        449,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut entry = Capture::new();
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = capture_eq(entry.p()));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b2t));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(b2f));
                rt::object!(Matcher<Ptr<Node>>, t_4 = is_merge(t_2, t_3));
                rt::object!(VariadicMatcherAllOfMatcherImpl, t_5 = all_of(t, t_4));
                rt::object!(Matcher<Ptr<Node>>, t_6 = t_5.to_matcher::<Node, Ptr<Node>, AllOfMatcherImpl>());
                rt::object!(Matcher<Ptr<Node>>, t_7 = <Matcher<Ptr<Node>>>::construct_from_value(b2.if_true));
                rt::object!(Matcher<Ptr<Node>>, t_8 = <Matcher<Ptr<Node>>>::construct_from_value(b2.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_9 = is_loop_with_control2_matcher(t_6, t_7, t_8));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_10 = make_predicate_formatter_from_matcher(t_9)
                );
                t_10.call(gtest_ar.p(), c"loop".p(), loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        453,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let eval = phi.input_at(0);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<i32>, t_2 = <Matcher<i32>>::construct_from_value(0));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_int32_constant(t_2));
                rt::object!(Matcher<i32>, t_4 = <Matcher<i32>>::construct_from_value(1));
                rt::object!(Matcher<Ptr<Node>>, t_5 = is_int32_constant(t_4));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_int32_add(t_3, t_5));
                rt::object!(Matcher<i32>, t_7 = <Matcher<i32>>::construct_from_value(0));
                rt::object!(Matcher<Ptr<Node>>, t_8 = is_int32_constant(t_7));
                rt::object!(Matcher<i32>, t_9 = <Matcher<i32>>::construct_from_value(2));
                rt::object!(Matcher<Ptr<Node>>, t_10 = is_int32_constant(t_9));
                rt::object!(Matcher<Ptr<Node>>, t_11 = is_int32_add(t_8, t_10));
                rt::object!(Matcher<Ptr<Node>>, t_12 = capture_eq(entry.p()));
                rt::object!(Matcher<Ptr<Node>>, t_13 = is_phi(t, t_6, t_11, t_12));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_14 = make_predicate_formatter_from_matcher(t_13)
                );
                t_14.call(gtest_ar.p(), c"eval".p(), eval.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        460,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(eval));
                rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(phi));
                rt::object!(Matcher<i32>, t_4 = <Matcher<i32>>::construct_from_value(1));
                rt::object!(Matcher<Ptr<Node>>, t_5 = is_int32_constant(t_4));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_int32_add(t_3, t_5));
                rt::object!(Matcher<Ptr<Node>>, t_7 = <Matcher<Ptr<Node>>>::construct_from_value(phi));
                rt::object!(Matcher<i32>, t_8 = <Matcher<i32>>::construct_from_value(2));
                rt::object!(Matcher<Ptr<Node>>, t_9 = is_int32_constant(t_8));
                rt::object!(Matcher<Ptr<Node>>, t_10 = is_int32_add(t_7, t_9));
                rt::object!(Matcher<Ptr<Node>>, t_11 = <Matcher<Ptr<Node>>>::construct_from_value(loop_));
                rt::object!(Matcher<Ptr<Node>>, t_12 = is_phi_with_merge_matcher(t, t_2, t_6, t_10, t_11));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_13 = make_predicate_formatter_from_matcher(t_12)
                );
                t_13.call(gtest_ar.p(), c"phi".p(), phi.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        464,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b1f));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"exit".p(), exit.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        466,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(
                    Matcher<MachineRepresentation>,
                    t = <Matcher<MachineRepresentation>>::construct_from_value(MachineRepresentation::Tagged)
                );
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(phi));
                rt::object!(Matcher<i32>, t_3 = <Matcher<i32>>::construct_from_value(0));
                rt::object!(Matcher<Ptr<Node>>, t_4 = is_int32_constant(t_3));
                rt::object!(Matcher<Ptr<Node>>, t_5 = <Matcher<Ptr<Node>>>::construct_from_value(exit));
                rt::object!(Matcher<Ptr<Node>>, t_6 = is_phi(t, t_2, t_4, t_5));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_7 = make_predicate_formatter_from_matcher(t_6)
                );
                t_7.call(gtest_ar.p(), c"exit_marker".p(), exit_marker.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        468,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(exit_marker));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(exit));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_return(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    469,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_COUNTER_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_two_backedge_loop_with_counter_test_test_info() {
    *LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_COUNTER_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0), c"TwoBackedgeLoopWithCounter".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 411)).0), get_type_id_loop_peeling_test(), SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 411), SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 411), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestTwoBackedgeLoopWithCounterTest>(TestFactoryImpl::<LoopPeelingTestTwoBackedgeLoopWithCounterTest>::new_loop_peeling_test_two_backedge_loop_with_counter_test())).0).release().cast())
    };
}

impl LoopPeelingTestTwoBackedgeLoopWithCounterTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_PEELING_TEST_TWO_BACKEDGE_LOOP_WITH_COUNTER_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoopPeelingTestTwoBackedgeLoopWithCounterTestVtable {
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
pub struct LoopPeelingTestTwoExitLoopTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestTwoExitLoopTest, base: LoopPeelingTest);

impl LoopPeelingTestTwoExitLoopTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            self.start(),
            self.start(),
        );
        let b1 = self.new_branch(p0, loop_);
        let b2 = self.new_branch(p0, b1.if_true);
        loop_.replace_input(1, b2.if_true);
        let exit1 = self.graph().new_node_with_2_nodes(self.common().loop_exit(), b1.if_false, loop_);
        let exit2 = self.graph().new_node_with_2_nodes(self.common().loop_exit(), b2.if_false, loop_);
        let merge = self.graph().new_node_with_2_nodes(self.common().merge(2), exit1, exit2);
        let r = self.insert_return(p0, self.start(), merge);
        let peeled = self.peel_one();
        let b1p = self.expect_peeled(b1.branch, peeled);
        let if_true1p = self.expect_peeled(b1.if_true, peeled);
        let if_false1p = self.expect_peeled(b1.if_false, peeled);
        let b2p = self.expect_peeled(b2.branch, peeled);
        let if_true2p = self.expect_peeled(b2.if_true, peeled);
        let if_false2p = self.expect_peeled(b2.if_false, peeled);
        expect_that_4!(self, b1p.p(), p0, c"b1p", 496);
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1p));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_true1p".p(), if_true1p.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        497,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1p));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_false1p".p(), if_false1p.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        498,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(if_true1p));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_branch(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"b2p".p(), b2p.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        500,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2p));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_true(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_true2p".p(), if_true2p.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        501,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2p));
                rt::object!(Matcher<Ptr<Node>>, t_2 = is_if_false(t));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_3 = make_predicate_formatter_from_matcher(t_2)
                );
                t_3.call(gtest_ar.p(), c"if_false2p".p(), if_false2p.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        502,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b1.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(if_false1p));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"exit1".p(), exit1.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        504,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(b2.if_false));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(if_false2p));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"exit2".p(), exit2.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        505,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(if_true2p));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(b2.if_true));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_loop(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"loop".p(), loop_.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        507,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        {
            let mut gtest_ar = rt::room!(AssertionResult);
            {
                rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(exit1));
                rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(exit2));
                rt::object!(Matcher<Ptr<Node>>, t_3 = is_merge(t, t_2));
                rt::object!(
                    PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                    t_4 = make_predicate_formatter_from_matcher(t_3)
                );
                t_4.call(gtest_ar.p(), c"merge".p(), merge.p());
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(t = Message::construct());
                rt::object!(
                    t_2 = AssertHelper::construct(
                        TestPartResultType::NonFatalFailure,
                        c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                        509,
                        gtest_ar.failure_message()
                    )
                );
                t_2.assign(t);
            }
        }
        let mut gtest_ar = rt::room!(AssertionResult);
        {
            rt::object!(Matcher<Ptr<Node>>, t = <Matcher<Ptr<Node>>>::construct_from_value(p0));
            rt::object!(Matcher<Ptr<Node>>, t_2 = <Matcher<Ptr<Node>>>::construct_from_value(self.start()));
            rt::object!(Matcher<Ptr<Node>>, t_3 = <Matcher<Ptr<Node>>>::construct_from_value(merge));
            rt::object!(Matcher<Ptr<Node>>, t_4 = is_return(t, t_2, t_3));
            rt::object!(
                PredicateFormatterFromMatcher<Matcher<Ptr<Node>>>,
                t_5 = make_predicate_formatter_from_matcher(t_4)
            );
            t_5.call(gtest_ar.p(), c"r".p(), r.p());
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(t = Message::construct());
            rt::object!(
                t_2 = AssertHelper::construct(
                    TestPartResultType::NonFatalFailure,
                    c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                    510,
                    gtest_ar.failure_message()
                )
            );
            t_2.assign(t);
        }
    }
}

pub static LOOP_PEELING_TEST_TWO_EXIT_LOOP_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> = rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_two_exit_loop_test_test_info() {
    *LOOP_PEELING_TEST_TWO_EXIT_LOOP_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(
            Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0),
            c"TwoExitLoop".p(),
            Ptr::null(),
            Ptr::null(),
            Ptr::to(
                &mut rt::scoped(CodeLocation::new(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    472,
                ))
                .0,
            ),
            get_type_id_loop_peeling_test(),
            SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                472,
            ),
            SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(
                c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(),
                472,
            ),
            Ptr::to(
                &mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestTwoExitLoopTest>(
                    TestFactoryImpl::<LoopPeelingTestTwoExitLoopTest>::new_loop_peeling_test_two_exit_loop_test(),
                ))
                .0,
            )
            .release()
            .cast(),
        )
    };
}

impl LoopPeelingTestTwoExitLoopTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(LOOP_PEELING_TEST_TWO_EXIT_LOOP_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
        type_info: ptr::null(),
        slots: LoopPeelingTestTwoExitLoopTestVtable {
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
pub struct LoopPeelingTestSimpleLoopWithUnmarkedExitTest {
    pub base: LoopPeelingTest,
}

rt::derives!(LoopPeelingTestSimpleLoopWithUnmarkedExitTest, base: LoopPeelingTest);

impl LoopPeelingTestSimpleLoopWithUnmarkedExitTest {
    pub unsafe fn test_body(&self) {
        let p0 = self.parameter(0);
        let loop_ = self.graph().new_node_with_2_nodes(
            self.common().loop_(2, Ptr::to(&mut FeedbackSource::new())),
            self.start(),
            self.start(),
        );
        let b = self.new_branch(p0, loop_);
        loop_.replace_input(1, b.if_true);
        self.insert_return(p0, self.start(), b.if_false);
        let loop_tree = self.get_loop_tree();
        let outer_loop = *loop_tree.outer_loops().index(0);
        let peeler = LoopPeeler::new(
            self.graph(),
            self.common(),
            loop_tree,
            self.zone(),
            self.source_positions(),
            self.node_origins(),
        );
        expect_false_2!(
            peeler.can_peel(outer_loop),
            c"../../test/unittests/compiler/loop-peeling-unittest.cc",
            c"peeler.CanPeel(outer_loop)",
            526
        );
    }
}

pub static LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_UNMARKED_EXIT_TEST_TEST_INFO: rt::Late<Ptr<TestInfo>> =
    rt::Late::zeroed();

pub unsafe fn start_loop_peeling_test_simple_loop_with_unmarked_exit_test_test_info() {
    *LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_UNMARKED_EXIT_TEST_TEST_INFO.start().m() = {
        make_and_register_test_info(Ptr::to(&mut rt::scoped(string::with_value(c"LoopPeelingTest".p(), rt::zeroed!(allocator<i8>))).0), c"SimpleLoopWithUnmarkedExit".p(), Ptr::null(), Ptr::null(), Ptr::to(&mut rt::scoped(CodeLocation::new(Ptr::to(&mut rt::scoped(string::with_value(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), rt::zeroed!(allocator<i8>))).0), 513)).0), get_type_id_loop_peeling_test(), SuiteApiResolver::<LoopPeelingTest>::get_set_up_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 513), SuiteApiResolver::<LoopPeelingTest>::get_tear_down_case_or_suite(c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), 513), Ptr::to(&mut rt::scoped(make_unique::<_, UniquePtrLoopPeelingTestSimpleLoopWithUnmarkedExitTest>(TestFactoryImpl::<LoopPeelingTestSimpleLoopWithUnmarkedExitTest>::new_loop_peeling_test_simple_loop_with_unmarked_exit_test())).0).release().cast())
    };
}

impl LoopPeelingTestSimpleLoopWithUnmarkedExitTest {
    #[inline]
    pub unsafe fn construct(&self) {
        LoopPeelingTest::construct(self);
        *self.p().cast::<Ptr<rt::Table>>().m() =
            Ptr::new(rt::table!(LOOP_PEELING_TEST_SIMPLE_LOOP_WITH_UNMARKED_EXIT_TEST_VTABLE));
    }

    #[inline]
    pub unsafe fn destroy(&self) { LoopPeelingTest::destroy(self); }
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
    type_info: ptr::null(),
    slots: LoopPeelingTestSimpleLoopWithUnmarkedExitTestVtable {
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
